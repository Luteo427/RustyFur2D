# Записи 807001–808000

[По модулям](README.md) · [Предыдущий том](symbols-0807.md) · [Следующий том](symbols-0809.md)

<a id="sym-807001"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 251 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 251–297

```
253 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
256 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
257 Объявляет — AActor* PreviewActor = GetPreviewActor();
258 Если (PreviewActor != nullptr)
260   Перебор — for (UActorComponent* Component : PreviewActor->GetComponents())
262     Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
264       Если (!PrimComponent->SelectionOverrideDelegate.IsBound())
266         Вызывает SubobjectEditor->SetSelectionOverride(PrimComponent)
271   Вызывает SyncShowPreview()
273 Иначе
275   Вызывает InvalidatePreview(false)
279 Если (!GIntraFrameDebuggingGameThread)
282   Если (PreviewActor != BlueprintEditorPtr.Pin()->GetBlueprintObj()->SimpleConstructionScript->GetComponentEditorActorInstance())
284     Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->SimpleConstructionScript->SetComponentEditorActorInstance(PreviewActor)
288   Если (bIsSimulateEnabled && GEditor->PlayWorld == nullptr && !GEditor->bIsSimulatingInEditor)
290     Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_All : LEVELTICK_TimeOnly, DeltaSeconds)
292   Иначе
294     Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_ViewportsOnly : LEVELTICK_TimeOnly, DeltaSeconds)
```

<a id="sym-807002"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 299 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 299–337

```
301 Вызывает FEditorViewportClient::Draw(View, PDI)
304 Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
305 Вызывает PreviewScene->GetWorld()->FlushLineBatchers(LineBatchersToFlush)
307 Объявляет — bool bHitTesting = PDI->IsHitTesting();
308 Объявляет — AActor* PreviewActor = GetPreviewActor();
309 Если (PreviewActor)
311   Если (GUnrealEd != nullptr)
313     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
314     Цикл — for (int32 SelectionIndex = 0; SelectionIndex < SelectedNodes.Num(); ++SelectionIndex)
316       Объявляет — FSubobjectEditorTreeNodePtrType SelectedNode = SelectedNodes[SelectionIndex];
318       Если (SelectedNode.IsValid())
320         Если (const FSubobjectData* Data = SelectedNode->GetDataSource())
322           Объявляет — const UActorComponent* Comp = Data->FindComponentInstanceInActor(PreviewActor);
323           Если (Comp != nullptr && Comp->IsRegistered())
326             Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(Comp->GetClass());
327             Если (Visualizer.IsValid())
329               Вызывает Visualizer->DrawVisualization(Comp, View, PDI)
```

<a id="sym-807003"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::DrawCanvas

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 339 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 339–402

```
341 Объявляет — AActor* PreviewActor = GetPreviewActor();
342 Если (PreviewActor)
344   Если (GUnrealEd != nullptr)
346     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
347     Цикл — for (int32 SelectionIndex = 0; SelectionIndex < SelectedNodes.Num(); ++SelectionIndex)
349       Объявляет — FSubobjectEditorTreeNodePtrType SelectedNode = SelectedNodes[SelectionIndex];
350       Объявляет — FSubobjectData* Data = SelectedNode.IsValid() ? SelectedNode->GetDataSource() : nullptr;
351       Объявляет — const UActorComponent* Comp = Data ? Data->FindComponentInstanceInActor(PreviewActor) : nullptr;
352       Если (Comp != nullptr && Comp->IsRegistered())
355         Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(Comp->GetClass());
356         Если (Visualizer.IsValid())
358           Вызывает Visualizer->DrawVisualizationHUD(Comp, &InViewport, &View, &Canvas)
364   Объявляет — TGuardValue<bool> AutoRestore(GAllowActorScriptExecutionInEditor, true);
366   Объявляет — const int32 HalfX = 0.5f * Viewport->GetSizeXY().X;
367   Объявляет — const int32 HalfY = 0.5f * Viewport->GetSizeXY().Y;
369   Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
370   Если (bIsManipulating && SelectedNodes.Num() > 0 && SelectedNodes[0].IsValid())
372     Если (const FSubobjectData* Data = SelectedNodes[0]->GetDataSource())
374       Если (const USceneComponent* SceneComp = Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)))
376         Объявляет — const FVector WidgetLocation = GetWidgetLocation();
377         Объявляет — const FPlane Proj = View.Project(WidgetLocation);
378         Если (Proj.W > 0.0f)
380           Объявляет — const int32 XPos = HalfX + (HalfX * Proj.X);
381           Объявляет — const int32 YPos = HalfY + (HalfY * (Proj.Y * -1));
382           Вызывает DrawAngles( &Canvas, XPos, YPos, GetCurrentWidgetAxis(), GetWidgetMode(), GetWidgetCoordSystem().Rotator(), WidgetLocation, UpdateViewportClientWindowDPIScale())
397 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
398 Если (Settings->bEditorShow3DViewportNames)
400   Вызывает DisplayViewportInformation(View, Canvas)
```

<a id="sym-807004"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InputKey

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 404 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 404–414

```
406 Объявляет — bool bHandled = GUnrealEd->ComponentVisManager.HandleInputKey(this, EventArgs.Viewport, EventArgs.Key, EventArgs.Event);
408 Если (!bHandled)
410   Записывает в bHandled значение FEditorViewportClient::InputKey(EventArgs)
413 Возвращает bHandled
```

<a id="sym-807005"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ProcessClick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 416 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 416–532

```
418 Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
420 Если (HitProxy)
435   Если (HitProxy->IsA(HWidgetAxis::StaticGetType()))
437     Объявляет — const bool bOldModeWidgets1 = EngineShowFlags.ModeWidgets;
438     Объявляет — const bool bOldModeWidgets2 = View.Family->EngineShowFlags.ModeWidgets;
440     Вызывает EngineShowFlags.SetModeWidgets(false)
441     Объявляет — FSceneViewFamily* SceneViewFamily = const_cast<FSceneViewFamily*>(View.Family);
442     Вызывает SceneViewFamily->EngineShowFlags.SetModeWidgets(false)
443     Объявляет — bool bWasWidgetDragging = Widget->IsDragging();
444     Вызывает Widget->SetDragging(false)
448     Вызывает Viewport->InvalidateHitProxy()
451     Объявляет — HHitProxy* HitProxyWithoutAxisWidgets = Viewport->GetHitProxy(HitX, HitY);
452     Если (HitProxyWithoutAxisWidgets != nullptr && !HitProxyWithoutAxisWidgets->IsA(HWidgetAxis::StaticGetType()))
455       Вызывает ProcessClick(View, HitProxyWithoutAxisWidgets, Key, Event, HitX, HitY)
459     Вызывает EngineShowFlags.SetModeWidgets(bOldModeWidgets1)
460     Вызывает SceneViewFamily->EngineShowFlags.SetModeWidgets(bOldModeWidgets2)
462     Вызывает Widget->SetDragging(bWasWidgetDragging)
466     Вызывает Viewport->InvalidateHitProxy()
467     Завершает вызов без значения
469   Иначе
469     Если (HitProxy->IsA(HActor::StaticGetType()))
471       Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
472       Объявляет — AActor* PreviewActor = GetPreviewActor();
473       Если (ActorProxy && ActorProxy->Actor && ActorProxy->PrimComponent)
475         Объявляет — USceneComponent* SelectedCompInstance = nullptr;
477         Если (ActorProxy->Actor == PreviewActor)
479           Объявляет — UPrimitiveComponent* TestComponent = ConstCast(ActorProxy->PrimComponent);
480           Если (ActorProxy->Actor->GetComponents().Contains(TestComponent))
482             Записывает в SelectedCompInstance значение TestComponent
485         Иначе
485           Если (ActorProxy->Actor->IsChildActor())
487             Объявляет — AActor* TestActor = ActorProxy->Actor;
488             Цикл с условием — while (TestActor->GetParentActor()->IsChildActor())
490               Записывает в TestActor значение TestActor->GetParentActor()
493             Если (TestActor->GetParentActor() == PreviewActor)
495               Записывает в SelectedCompInstance значение TestActor->GetParentComponent()
499         Если (SelectedCompInstance)
501           Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditorPtr.Pin()->CustomizeSubobjectEditor(SelectedCompInstance);
502           Если (!(Customization.IsValid() && Customization->HandleViewportClick(AsShared(), View, HitProxy, Key, Event, HitX, HitY)))
504             Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
505             Если (BlueprintEditorPtr.IsValid())
508               Вызывает BlueprintEditorPtr.Pin()->FindAndSelectSubobjectEditorTreeNode(SelectedCompInstance, bIsCtrlKeyDown)
512           Если (Event == IE_DoubleClick)
514             Если (USceneComponent* ParentComponent = SelectedCompInstance->GetAttachParent())
516               Объявляет — const bool bIsCamera = ParentComponent->IsA<UDisplayClusterCameraComponent>() || ParentComponent->IsA<UCameraComponent>();
517               Если (bIsCamera)
519                 Вызывает SetCameraToComponent(ParentComponent)
526       Вызывает Invalidate()
527       Завершает вызов без значения
531 Вызывает GUnrealEd->ComponentVisManager.HandleClick(this, HitProxy, Click)
```

<a id="sym-807006"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InputWidgetDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 534 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 534–677

```
536 Объявляет — bool bHandled = false;
537 Если (bIsManipulating && CurrentAxis != EAxisList::None)
539   Записывает в bHandled значение true
540   Объявляет — AActor* PreviewActor = GetPreviewActor();
541   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
542   Если (PreviewActor && BlueprintEditor.IsValid())
544     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditor->GetSelectedSubobjectEditorTreeNodes();
545     Если (SelectedNodes.Num() > 0)
547       Объявляет — FVector ModifiedScale = Scale;
550       Если (!Scale.IsNearlyZero())
552         Вызывает FSnappingUtils::AdjustPercentageBasedScale(ModifiedScale)
554       Иначе
556         Записывает в ModifiedScale значение FVector::ZeroVector
559       Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNodePtr : SelectedNodes)
561         Объявляет — const FSubobjectData* Data = SelectedNodePtr.IsValid() ? SelectedNodePtr->GetDataSource() : nullptr;
562         Если (Data == nullptr)
564           Переходит к следующей итерации — continue;
567         Объявляет — const bool bCanEdit = GUnrealEd->ComponentVisManager.IsActive() || (!Data->IsRootComponent() && !IsMovableParentNodeSelected(SelectedNodePtr, SelectedNodes));
570         Если (bCanEdit)
572           Если (GUnrealEd->ComponentVisManager.HandleInputDelta(this, InViewport, Drag, Rot, Scale))
574             Вызывает GUnrealEd->RedrawLevelEditingViewports()
575             Вызывает Invalidate()
576             Возвращает true
579           Объявляет — USceneComponent* SceneComp = const_cast<USceneComponent*>(Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)));
580           Объявляет — USceneComponent* SelectedTemplate = const_cast<USceneComponent*>(Data->GetObjectForBlueprint<USceneComponent>(BlueprintEditor->GetBlueprintObj()));
581           Если (SceneComp != nullptr && SelectedTemplate != nullptr)
584             Объявляет — FVector OldRelativeLocation = SelectedTemplate->GetRelativeLocation();
585             Объявляет — FRotator OldRelativeRotation = SelectedTemplate->GetRelativeRotation();
586             Объявляет — FVector OldRelativeScale3D = SelectedTemplate->GetRelativeScale3D();
589             Вызывает FComponentEditorUtils::AdjustComponentDelta(SceneComp, Drag, Rot)
591             Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditor->CustomizeSubobjectEditor(SceneComp);
592             Если (Customization.IsValid() && Customization->HandleViewportDrag(SceneComp, SelectedTemplate, Drag, Rot, ModifiedScale, GetWidgetLocation()))
596             Иначе
600               Вызывает GEditor->ApplyDeltaToComponent( SelectedTemplate, true, &Drag, &Rot, &ModifiedScale, SelectedTemplate->GetRelativeLocation())
609             Объявляет — UBlueprint* PreviewBlueprint = UBlueprint::GetBlueprintFromClass(PreviewActor->GetClass());
610             Если (PreviewBlueprint != nullptr)
613               Если (PreviewBlueprint && PreviewBlueprint->bRunConstructionScriptOnDrag)
615                 Вызывает PreviewActor->RerunConstructionScripts()
618               Вызывает SceneComp->PostEditComponentMove(true)
621               Объявляет — UPhysicsConstraintComponent* ConstraintComp = Cast<UPhysicsConstraintComponent>(SceneComp);
622               Объявляет — UPhysicsConstraintComponent* TemplateComp = Cast<UPhysicsConstraintComponent>(SelectedTemplate);
623               Если (ConstraintComp && TemplateComp)
625                 Вызывает TemplateComp->ConstraintInstance.CopyConstraintGeometryFrom(&ConstraintComp->ConstraintInstance)
629               Объявляет — TArray<UObject*> ArchetypeInstances;
630               Если (SelectedTemplate->HasAnyFlags(RF_ArchetypeObject))
632                 Вызывает SelectedTemplate->GetArchetypeInstances(ArchetypeInstances)
633                 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
635                   Записывает в SceneComp значение Cast<USceneComponent>(ArchetypeInstances[InstanceIndex])
636                   Если (SceneComp != nullptr)
638                     Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeLocation_DirectMutable(), OldRelativeLocation, SelectedTemplate->GetRelativeLocation())
639                     Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeRotation_DirectMutable(), OldRelativeRotation, SelectedTemplate->GetRelativeRotation())
640                     Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeScale3D_DirectMutable(), OldRelativeScale3D, SelectedTemplate->GetRelativeScale3D())
644               Иначе
644                 Если (UObject* Outer = SelectedTemplate->GetOuter())
646                   Вызывает Outer->GetArchetypeInstances(ArchetypeInstances)
647                   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
649                     Записывает в SceneComp значение static_cast<USceneComponent*>(FindObjectWithOuter(ArchetypeInstances[InstanceIndex], SelectedTemplate->GetClass(), SelectedTemplate->GetFName()))
650                     Если (SceneComp)
652                       Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeLocation_DirectMutable(), OldRelativeLocation, SelectedTemplate->GetRelativeLocation())
653                       Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeRotation_DirectMutable(), OldRelativeRotation, SelectedTemplate->GetRelativeRotation())
654                       Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeScale3D_DirectMutable(), OldRelativeScale3D, SelectedTemplate->GetRelativeScale3D())
659               Если (PreviewBlueprint && PreviewBlueprint->bRunConstructionScriptOnDrag)
663                 Вызывает PreviewActor->RerunConstructionScripts()
669       Вызывает GUnrealEd->RedrawLevelEditingViewports()
673   Вызывает Invalidate()
676 Возвращает bHandled
```

<a id="sym-807007"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 679 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 679–690

```
681 Если (!bIsManipulating && bIsDraggingWidget)
684   Вызывает GEditor->DisableDeltaModification(true)
687   Вызывает BeginTransaction(NSLOCTEXT("UnrealEd", "ModifyComponents", "Modify Component(s)"))
688   Записывает в bIsManipulating значение true
```

<a id="sym-807008"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 692 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStopped()
```

AST · строки 692–714

```
694 Если (bIsManipulating)
697   Объявляет — AActor* PreviewActor = GetPreviewActor();
698   Если (PreviewActor != nullptr)
700     Объявляет — UBlueprint* PreviewBlueprint = UBlueprint::GetBlueprintFromClass(PreviewActor->GetClass());
701     Если (PreviewBlueprint != nullptr && !PreviewBlueprint->bRunConstructionScriptOnDrag)
703       Вызывает PreviewActor->RerunConstructionScripts()
708   Записывает в bIsManipulating значение false
709   Вызывает EndTransaction()
712   Вызывает GEditor->DisableDeltaModification(false)
```

<a id="sym-807009"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 716 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

AST · строки 716–725

```
719 Вызывает GEditor->DisableDeltaModification(true)
722 Вызывает BeginTransaction(NSLOCTEXT("UnrealEd", "ModifyComponents", "Modify Component(s)"))
723 Записывает в bIsManipulating значение true
724 Возвращает true
```

<a id="sym-807010"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 727 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransform(const FGizmoState & InState)
```

AST · строки 727–748

```
730 Объявляет — AActor* PreviewActor = GetPreviewActor();
731 Если (PreviewActor != nullptr)
733   Объявляет — UBlueprint* PreviewBlueprint = UBlueprint::GetBlueprintFromClass(PreviewActor->GetClass());
734   Если (PreviewBlueprint != nullptr && !PreviewBlueprint->bRunConstructionScriptOnDrag)
736     Вызывает PreviewActor->RerunConstructionScripts()
741 Записывает в bIsManipulating значение false
742 Вызывает EndTransaction()
745 Вызывает GEditor->DisableDeltaModification(false)
747 Возвращает true
```

<a id="sym-807011"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::OnTransformCanceled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 750 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

Возвращает результат EndTransform с аргументами InState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает EndTransform(InState)
```

<a id="sym-807012"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 755 · function

```
UE::Widget::EWidgetMode FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetMode() const
```

AST · строки 755–803

```
758 Объявляет — UE::Widget::EWidgetMode ReturnWidgetMode = UE::Widget::WM_None;
760 Объявляет — AActor* PreviewActor = GetPreviewActor();
761 Если (!bIsSimulateEnabled && PreviewActor)
763   Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BluePrintEditor = BlueprintEditorPtr.Pin();
764   Если (BluePrintEditor.IsValid())
766     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BluePrintEditor->GetSelectedSubobjectEditorTreeNodes();
767     Если (BluePrintEditor->GetSubobjectEditor()->GetSceneRootNode().IsValid())
769       Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& RootNodes = BluePrintEditor->GetSubobjectEditor()->GetRootNodes();
771       Если (GUnrealEd->ComponentVisManager.IsActive() && GUnrealEd->ComponentVisManager.IsVisualizingArchetype())
775         Записывает в ReturnWidgetMode значение WidgetMode
777       Иначе
781         Цикл — for (int32 CurrentNodeIndex = 0; CurrentNodeIndex < SelectedNodes.Num(); CurrentNodeIndex++)
783           Объявляет — FSubobjectEditorTreeNodePtrType CurrentNodePtr = SelectedNodes[CurrentNodeIndex];
784           Объявляет — FSubobjectData* Data = CurrentNodePtr.IsValid() ? CurrentNodePtr->GetDataSource() : nullptr;
785           Если ((Data && ((!RootNodes.Contains(CurrentNodePtr) && !Data->IsRootComponent()) || (Data->GetObject<UInstancedStaticMeshComponent>() && // show widget if we are editing individual instances even if it is the root component CastChecked<UInstancedStaticMeshComponent>(Data->FindComponentInstanceInActor(GetPreviewActor()))->SelectedInstances.Contains(true))) && Data->CanEdit() && Data->FindComponentInstanceInActor(PreviewActor)))
793             Записывает в ReturnWidgetMode значение WidgetMode
794             Выходит из ближайшего цикла или switch — break;
802 Возвращает ReturnWidgetMode
```

<a id="sym-807013"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 806 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

Выполняет присваивание WidgetMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 806–809

```
808 Записывает в WidgetMode значение NewMode
```

<a id="sym-807014"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 811 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

Выполняет присваивание WidgetCoordSystem из NewCoordSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 811–814

```
813 Записывает в WidgetCoordSystem значение NewCoordSystem
```

<a id="sym-807015"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetLocation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 816 · function

```
FVector FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetLocation() const
```

AST · строки 816–855

```
818 Объявляет — FVector ComponentVisWidgetLocation;
819 Если (GUnrealEd->ComponentVisManager.IsVisualizingArchetype() && GUnrealEd->ComponentVisManager.GetWidgetLocation(this, ComponentVisWidgetLocation))
822   Возвращает ComponentVisWidgetLocation
825 Объявляет — FVector Location = FVector::ZeroVector;
827 Объявляет — AActor* PreviewActor = GetPreviewActor();
828 Если (PreviewActor)
830   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
831   Если (SelectedNodes.Num() > 0 && SelectedNodes.Last().IsValid())
834     Если (const FSubobjectData* NodeData = SelectedNodes.Last()->GetDataSource())
836       Объявляет — const USceneComponent* SceneComp = Cast<USceneComponent>(NodeData->FindComponentInstanceInActor(PreviewActor));
837       Если (SceneComp)
839         Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditorPtr.Pin()->CustomizeSubobjectEditor(SceneComp);
840         Объявляет — FVector CustomLocation;
841         Если (Customization.IsValid() && Customization->HandleGetWidgetLocation(SceneComp, CustomLocation))
843           Записывает в Location значение CustomLocation
845         Иначе
847           Записывает в Location значение SceneComp->GetComponentLocation()
854 Возвращает Location
```

<a id="sym-807016"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 857 · function

```
FMatrix FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystem() const
```

AST · строки 857–902

```
859 Объявляет — FMatrix ComponentVisWidgetCoordSystem;
860 Если (GUnrealEd->ComponentVisManager.IsVisualizingArchetype() && GUnrealEd->ComponentVisManager.GetCustomInputCoordinateSystem(this, ComponentVisWidgetCoordSystem))
863   Возвращает ComponentVisWidgetCoordSystem
866 Объявляет — FMatrix Matrix = FMatrix::Identity;
867 Если (GetWidgetCoordSystemSpace() == COORD_Local)
869   Объявляет — AActor* PreviewActor = GetPreviewActor();
870   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
871   Если (PreviewActor && BlueprintEditor.IsValid())
873     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditor->GetSelectedSubobjectEditorTreeNodes();
874     Если (SelectedNodes.Num() > 0)
876       Объявляет — const FSubobjectEditorTreeNodePtrType SelectedNode = SelectedNodes.Last();
877       Объявляет — FSubobjectData* Data = SelectedNode.IsValid() ? SelectedNode->GetDataSource() : nullptr;
878       Объявляет — const USceneComponent* SceneComp = Data ? Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)) : nullptr;
879       Если (SceneComp)
881         Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditor->CustomizeSubobjectEditor(SceneComp);
882         Объявляет — FMatrix CustomTransform;
883         Если (Customization.IsValid() && Customization->HandleGetWidgetTransform(SceneComp, CustomTransform))
885           Записывает в Matrix значение CustomTransform
887         Иначе
889           Записывает в Matrix значение FQuatRotationMatrix(SceneComp->GetComponentQuat())
896 Если (!Matrix.Equals(FMatrix::Identity))
898   Вызывает Matrix.RemoveScaling()
901 Возвращает Matrix
```

<a id="sym-807017"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetCameraSpeedSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 904 · function

```
const FEditorViewportCameraSpeedSettings & FDisplayClusterConfiguratorSCSEditorViewportClient::GetCameraSpeedSettings() const
```

Границы Ctags · строки 904–907

```
906 Возвращает GetDefault<UEditorPerProjectUserSettings>()->SCSViewportCameraSpeedSettings
```

<a id="sym-807018"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraSpeedSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 909 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

AST · строки 909–912

```
911 Записывает в GetMutableDefault<UEditorPerProjectUserSettings>()->SCSViewportCameraSpeedSettings значение InCameraSpeedSettings
```

<a id="sym-807019"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetHitProxyWithoutGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 914 · function

```
HHitProxy * FDisplayClusterConfiguratorSCSEditorViewportClient::GetHitProxyWithoutGizmos(int32 X,int32 Y)
```

AST · строки 914–949

```
916 Объявляет — HHitProxy* HitProxy = Viewport->GetHitProxy(X, Y);
918 Если (!HitProxy)
920   Возвращает nullptr
923 Если (HitProxy->IsA(HWidgetAxis::StaticGetType()))
925   Объявляет — const bool bOldModeWidgets = EngineShowFlags.ModeWidgets;
927   Вызывает EngineShowFlags.SetModeWidgets(false)
928   Объявляет — bool bWasWidgetDragging = Widget->IsDragging();
929   Вызывает Widget->SetDragging(false)
933   Вызывает Viewport->InvalidateHitProxy()
936   Записывает в HitProxy значение Viewport->GetHitProxy(X, Y)
939   Вызывает EngineShowFlags.SetModeWidgets(bOldModeWidgets)
941   Вызывает Widget->SetDragging(bWasWidgetDragging)
945   Вызывает Viewport->InvalidateHitProxy()
948 Возвращает HitProxy
```

<a id="sym-807020"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InvalidatePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 951 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::InvalidatePreview(bool bResetCamera)
```

AST · строки 951–969

```
954 Если (!BlueprintEditorPtr.IsValid())
956   Завершает вызов без значения
960 Вызывает BlueprintEditorPtr.Pin()->RefreshDisplayClusterPreviewActor()
962 Вызывает Invalidate()
963 Вызывает RefreshPreviewBounds()
965 Если (bResetCamera)
967   Вызывает ResetCamera()
```

<a id="sym-807021"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 971 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncEditorSettings()
```

AST · строки 971–975

```
973 Вызывает SyncShowGrid()
974 Вызывает SyncShowPreview()
```

<a id="sym-807022"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraToComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 977 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraToComponent(USceneComponent * InComponent)
```

AST · строки 977–982

```
979 Вызывает check(InComponent)
980 Вызывает SetViewLocation(InComponent->GetComponentLocation())
981 Вызывает SetViewRotation(InComponent->GetComponentRotation())
```

<a id="sym-807023"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ResetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 984 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ResetCamera()
```

AST · строки 984–995

```
986 Вызывает ToggleOrbitCamera(true)
988 Вызывает SetViewLocationForOrbiting(PreviewActorBounds.Origin)
990 Объявляет — const UDisplayClusterConfiguratorEditorSettings* DisplayClusterSettings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
991 Вызывает SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation + DisplayClusterSettings->EditorDefaultCameraLocation)
992 Вызывает SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation + DisplayClusterSettings->EditorDefaultCameraRotation)
994 Вызывает Invalidate()
```

<a id="sym-807024"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleRealtimePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 997 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleRealtimePreview()
```

AST · строки 997–1002

```
999 Вызывает SetRealtime(!IsRealtime())
1001 Вызывает Invalidate()
```

<a id="sym-807025"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1004 · function

```
AActor * FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewActor() const
```

AST · строки 1004–1007

```
1006 Возвращает BlueprintEditorPtr.Pin()->GetPreviewActor()
```

<a id="sym-807026"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::FocusViewportToSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1009 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::FocusViewportToSelection()
```

AST · строки 1009–1035

```
1011 Объявляет — AActor* PreviewActor = GetPreviewActor();
1012 Если (PreviewActor)
1014   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
1015   Если (SelectedNodes.Num() > 0)
1018     Объявляет — const FSubobjectEditorTreeNodePtrType& LastNode = SelectedNodes.Last();
1019     Если (LastNode.IsValid())
1021       Если (const FSubobjectData* Data = LastNode->GetDataSource())
1023         Если (const USceneComponent* SceneComp = Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)))
1025           Вызывает FocusViewportOnBox(SceneComp->Bounds.GetBox())
1030   Иначе
1032     Вызывает FocusViewportOnBox(PreviewActor->GetComponentsBoundingBox(true))
```

<a id="sym-807027"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowFloor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1037 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowFloor() const
```

AST · строки 1037–1040

```
1039 Возвращает GetDefault<UDisplayClusterConfiguratorEditorSettings>()->bEditorShowFloor
```

<a id="sym-807028"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowFloor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1042 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowFloor()
```

AST · строки 1042–1057

```
1044 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1046 Объявляет — bool bShowFloor = Settings->bEditorShowFloor;
1047 Записывает в bShowFloor значение !bShowFloor
1049 Вызывает EditorFloorComp->SetVisibility(bShowFloor)
1050 Вызывает EditorFloorComp->SetCollisionEnabled(bShowFloor ? ECollisionEnabled::QueryAndPhysics : ECollisionEnabled::NoCollision)
1052 Записывает в Settings->bEditorShowFloor значение bShowFloor
1053 Вызывает Settings->PostEditChange()
1054 Вызывает Settings->SaveConfig()
1056 Вызывает Invalidate()
```

<a id="sym-807029"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1059 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowGrid()
```

AST · строки 1059–1063

```
1061 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1062 Возвращает Settings->bEditorShowGrid
```

<a id="sym-807030"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1065 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowGrid()
```

AST · строки 1065–1077

```
1067 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1068 Записывает в Settings->bEditorShowGrid значение !Settings->bEditorShowGrid
1070 Вызывает Settings->PostEditChange()
1071 Вызывает Settings->SaveConfig()
1073 Если (BlueprintEditorPtr.IsValid())
1075   Вызывает BlueprintEditorPtr.Pin()->SyncViewports()
```

<a id="sym-807031"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1079 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowGrid()
```

AST · строки 1079–1086

```
1081 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1082 Если (Settings->bEditorShowGrid != IsSetShowGridChecked())
1084   Вызывает SetShowGrid()
```

<a id="sym-807032"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1088 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowOrigin()
```

AST · строки 1088–1103

```
1090 Вызывает check(BlueprintEditorPtr.IsValid())
1092 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1093 Объявляет — bool bShowOrigin = Settings->bEditorShowWorldOrigin;
1094 Записывает в bShowOrigin значение !bShowOrigin
1096 Вызывает WorldOriginComponent->SetVisibility(bShowOrigin)
1098 Записывает в Settings->bEditorShowWorldOrigin значение bShowOrigin
1099 Вызывает Settings->PostEditChange()
1100 Вызывает Settings->SaveConfig()
1102 Вызывает Invalidate()
```

<a id="sym-807033"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1105 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowOrigin() const
```

AST · строки 1105–1109

```
1107 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1108 Возвращает Settings->bEditorShowWorldOrigin
```

<a id="sym-807034"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetEnableAA

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1111 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetEnableAA() const
```

AST · строки 1111–1115

```
1113 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1114 Возвращает Settings->bEditorEnableAA
```

<a id="sym-807035"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleEnableAA

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1117 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleEnableAA()
```

AST · строки 1117–1125

```
1119 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1120 Записывает в Settings->bEditorEnableAA значение !Settings->bEditorEnableAA
1121 Записывает в EngineShowFlags.AntiAliasing значение Settings->bEditorEnableAA
1123 Вызывает Settings->PostEditChange()
1124 Вызывает Settings->SaveConfig()
```

<a id="sym-807036"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1127 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowPreview()
```

AST · строки 1127–1141

```
1129 Вызывает check(BlueprintEditorPtr.IsValid())
1131 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1132 Объявляет — bool bShowPreview = Settings->bEditorShowPreview;
1133 Записывает в bShowPreview значение !bShowPreview
1135 Записывает в Settings->bEditorShowPreview значение bShowPreview
1136 Вызывает Settings->PostEditChange()
1137 Вызывает Settings->SaveConfig()
1139 Вызывает SyncShowPreview()
1140 Вызывает Invalidate()
```

<a id="sym-807037"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1143 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowPreview() const
```

AST · строки 1143–1147

```
1145 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1146 Возвращает Settings->bEditorShowPreview
```

<a id="sym-807038"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1149 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowPreview()
```

AST · строки 1149–1165

```
1151 Если (BlueprintEditorPtr.IsValid())
1153   Объявляет — const bool bShouldShowPreview = GetShowPreview();
1154   Если (!bShouldShowPreview)
1156     Если (ADisplayClusterRootActor* Actor = Cast<ADisplayClusterRootActor>(BlueprintEditorPtr.Pin()->GetPreviewActor()))
1158       Если (Actor->PreviewNodeId != DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone)
1160         Записывает в Actor->PreviewNodeId значение DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone
```

<a id="sym-807039"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1167 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowViewportNames() const
```

AST · строки 1167–1171

```
1169 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1170 Возвращает Settings->bEditorShow3DViewportNames
```

<a id="sym-807040"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1173 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowViewportNames()
```

AST · строки 1173–1180

```
1175 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1176 Записывает в Settings->bEditorShow3DViewportNames значение !Settings->bEditorShow3DViewportNames
1178 Вызывает Settings->PostEditChange()
1179 Вызывает Settings->SaveConfig()
```

<a id="sym-807041"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::CanToggleViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1182 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::CanToggleViewportNames() const
```

Возвращает результат GetShowPreview без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает GetShowPreview()
```

<a id="sym-807042"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1187 · function

```
TOptional<float> FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewResolutionScale() const
```

AST · строки 1187–1199

```
1189 Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1190 Если (BlueprintEditor.IsValid())
1192   Если (ADisplayClusterRootActor* CDO = BlueprintEditor->GetDefaultRootActor())
1194     Возвращает CDO->PreviewRenderTargetRatioMult
1198 Возвращает TOptional<float>()
```

<a id="sym-807043"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetPreviewResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1201 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetPreviewResolutionScale(float InScale)
```

AST · строки 1201–1212

```
1203 Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1204 Если (BlueprintEditor.IsValid())
1206   Если (ADisplayClusterRootActor* CDO = BlueprintEditor->GetDefaultRootActor())
1208     Вызывает UE::DisplayClusterConfiguratorPropertyUtils::SetPropertyHandleValue( CDO, GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewRenderTargetRatioMult), InScale)
```

<a id="sym-807044"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetXformGizmoScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1214 · function

```
TOptional<float> FDisplayClusterConfiguratorSCSEditorViewportClient::GetXformGizmoScale() const
```

AST · строки 1214–1218

```
1216 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1217 Возвращает Settings->VisXformScale
```

<a id="sym-807045"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetXformGizmoScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1220 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetXformGizmoScale(float InScale)
```

AST · строки 1220–1234

```
1222 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1223 Записывает в Settings->VisXformScale значение FMath::Max(0.0f, InScale)
1225 Вызывает Settings->PostEditChange()
1226 Вызывает Settings->SaveConfig()
1228 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1229 Если (BlueprintEditor.IsValid())
1231   Вызывает BlueprintEditor->UpdateXformGizmos()
1232   Вызывает Invalidate()
```

<a id="sym-807046"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::IsShowingXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1236 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::IsShowingXformGizmos() const
```

AST · строки 1236–1240

```
1238 Объявляет — const UDisplayClusterConfiguratorEditorSettings* Settings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
1239 Возвращает Settings->bShowVisXforms
```

<a id="sym-807047"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1242 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowXformGizmos()
```

AST · строки 1242–1256

```
1244 Объявляет — UDisplayClusterConfiguratorEditorSettings* Settings = GetMutableDefault<UDisplayClusterConfiguratorEditorSettings>();
1245 Записывает в Settings->bShowVisXforms значение !Settings->bShowVisXforms
1247 Вызывает Settings->PostEditChange()
1248 Вызывает Settings->SaveConfig()
1250 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1251 Если (BlueprintEditor.IsValid())
1253   Вызывает BlueprintEditor->UpdateXformGizmos()
1254   Вызывает Invalidate()
```

<a id="sym-807048"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1258 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransaction(const FText & Description)
```

AST · строки 1258–1307

```
1262 Если (!ScopedTransaction)
1264   Записывает в ScopedTransaction значение new FScopedTransaction(Description)
1266   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1267   Если (BlueprintEditor.IsValid())
1269     Объявляет — UBlueprint* PreviewBlueprint = BlueprintEditor->GetBlueprintObj();
1270     Если (PreviewBlueprint != nullptr)
1272       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(PreviewBlueprint)
1275     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditor->GetSelectedSubobjectEditorTreeNodes();
1276     Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SelectedNodes)
1278       Если (Node.IsValid())
1280         Если (const FSubobjectData* Data = Node->GetDataSource())
1282           Если (USCS_Node* SCS_Node = const_cast<USCS_Node*>(Data->GetObject<USCS_Node>()))
1284             Объявляет — USimpleConstructionScript* SCS = SCS_Node->GetSCS();
1285             Объявляет — UBlueprint* Blueprint = SCS ? SCS->GetBlueprint() : nullptr;
1286             Если (Blueprint == PreviewBlueprint)
1288               Вызывает SCS_Node->Modify()
1293           Объявляет — UActorComponent* ComponentTemplate = const_cast<UActorComponent*>(Data->GetObjectForBlueprint<UActorComponent>(PreviewBlueprint));
1295           Если (ComponentTemplate != nullptr)
1297             Вызывает ComponentTemplate->SetFlags(RF_Transactional)
1298             Вызывает ComponentTemplate->Modify()
```

<a id="sym-807049"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1309 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransaction()
```

AST · строки 1309–1318

```
1313 Если (ScopedTransaction)
1315   Операция — delete ScopedTransaction
1316   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-807050"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::RefreshPreviewBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1320 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::RefreshPreviewBounds()
```

AST · строки 1320–1341

```
1322 Объявляет — AActor* PreviewActor = GetPreviewActor();
1324 Если (PreviewActor)
1327   Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
1328   Перебор — for (UActorComponent* Component : PreviewActor->GetComponents())
1331     Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
1333       Если (PrimComp->IsRegistered() && (!PrimComp->bHiddenInGame || PrimComp->IsCollisionEnabled()) && PrimComp->Bounds.SphereRadius < HALF_WORLD_MAX)
1335         Обновляет BoundsBuilder операцией += с PrimComp->Bounds
1339   Записывает в PreviewActorBounds значение BoundsBuilder
```

<a id="sym-807051"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::DisplayViewportInformation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 1343 · function

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::DisplayViewportInformation(FSceneView & SceneView,FCanvas & Canvas)
```

AST · строки 1343–1401

```
1345 Если (!BlueprintEditorPtr.IsValid())
1347   Завершает вызов без значения
1350 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(BlueprintEditorPtr.Pin()->GetPreviewActor());
1351 Если (IDisplayClusterViewportManager* ViewportManager = RootActor ? RootActor->GetViewportManager() : nullptr)
1353   Перебор — for (TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->GetEntireClusterViewports())
1355     Если (UMeshComponent* PreviewMesh = ViewportIt.IsValid() ? ViewportIt->GetViewportPreview().GetPreviewMeshComponent() : nullptr)
1357       Объявляет — UFont* Font = GEngine->GetSmallFont();
1358       Объявляет — const FLinearColor Color = FLinearColor::Red;
1359       Объявляет — const FString DisplayText = ViewportIt->GetId();
1362       Объявляет — FVector WorldLocation = PreviewMesh->GetComponentLocation();
1363       Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PreviewMesh))
1365         Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
1367           Объявляет — FVector MeshOrigin = StaticMesh->GetBounds().Origin * StaticMeshComponent->GetComponentScale();
1368           Объявляет — FRotator ComponentRotation = StaticMeshComponent->GetComponentRotation();
1369           Обновляет WorldLocation операцией += с ComponentRotation.RotateVector(MeshOrigin)
1372       Иначе
1372         Если (UProceduralMeshComponent* ProceduralMeshComponent = Cast<UProceduralMeshComponent>(PreviewMesh))
1375           Объявляет — const FBoxSphereBounds& Bounds = ProceduralMeshComponent->Bounds;
1376           Объявляет — FVector MeshOrigin = Bounds.Origin * ProceduralMeshComponent->GetComponentScale();
1377           Объявляет — FRotator ComponentRotation = ProceduralMeshComponent->GetComponentRotation();
1378           Обновляет WorldLocation операцией += с ComponentRotation.RotateVector(MeshOrigin)
1381       Объявляет — const FPlane Proj = SceneView.Project(WorldLocation);
1382       Если (Proj.W > 0.0f)
1384         Объявляет — int32 TextWidth, TextHeight;
1385         Вызывает StringSize(Font, TextWidth, TextHeight, *DisplayText)
1387         Объявляет — const int32 HalfX = 0.5f * Viewport->GetSizeXY().X;
1388         Объявляет — const int32 HalfY = 0.5f * Viewport->GetSizeXY().Y;
1389         Объявляет — const int32 XPos = HalfX + (HalfX * Proj.X) - TextWidth / 2;
1390         Объявляет — const int32 YPos = HalfY + (HalfY * (Proj.Y * -1));
1392         Объявляет — const float DPI = UpdateViewportClientWindowDPIScale();
1393         Объявляет — FVector2D AdjustedPosition(XPos / DPI, YPos / DPI);
1395         Объявляет — FCanvasTextItem TextItem(AdjustedPosition, FText::FromString(DisplayText), Font, Color);
1396         Вызывает TextItem.Draw(&Canvas)
```

<a id="sym-807052"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::FDisplayClusterConfiguratorSCSEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 25 · prototype

```
FDisplayClusterConfiguratorSCSEditorViewportClient::FDisplayClusterConfiguratorSCSEditorViewportClient(TWeakPtr<class FBlueprintEditor> & InBlueprintEditorPtr,FPreviewScene * InPreviewScene,const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> & InSCSEditorViewport)
```

[Разбор связанной реализации](symbols-0807.md#sym-806997)

Комментарий исходника

```
Constructor.

@param InBlueprintEditorPtr A weak reference to the Blueprint Editor context.
@param InPreviewScene The preview scene to use.
```

<a id="sym-807053"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::~FDisplayClusterConfiguratorSCSEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 31 · prototype

```
FDisplayClusterConfiguratorSCSEditorViewportClient::~FDisplayClusterConfiguratorSCSEditorViewportClient()
```

[Разбор связанной реализации](symbols-0807.md#sym-806998)

Комментарий исходника

```
Destructor.
```

<a id="sym-807054"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0808.md#sym-807001)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-807055"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 35 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0808.md#sym-807002)

<a id="sym-807056"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::DrawCanvas

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 36 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0808.md#sym-807003)

<a id="sym-807057"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InputKey

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 37 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0808.md#sym-807004)

<a id="sym-807058"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ProcessClick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0808.md#sym-807005)

<a id="sym-807059"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InputWidgetDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 39 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::InputWidgetDelta(FViewport * Viewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-0808.md#sym-807006)

<a id="sym-807060"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 40 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0808.md#sym-807007)

<a id="sym-807061"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 41 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0808.md#sym-807008)

<a id="sym-807062"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 42 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807009)

<a id="sym-807063"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 43 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807010)

<a id="sym-807064"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::OnTransformCanceled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 44 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807011)

<a id="sym-807065"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 45 · prototype

```
UE::Widget::EWidgetMode FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807012)

<a id="sym-807066"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 46 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-0808.md#sym-807013)

<a id="sym-807067"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-0808.md#sym-807014)

<a id="sym-807068"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetLocation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 48 · prototype

```
FVector FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807015)

<a id="sym-807069"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 49 · prototype

```
FMatrix FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807016)

<a id="sym-807070"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 50 · function

```
ECoordSystem FDisplayClusterConfiguratorSCSEditorViewportClient::GetWidgetCoordSystemSpace() const
```

AST · строки 50–50

```
50 Возвращает WidgetCoordSystem
```

<a id="sym-807071"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetCameraSpeedSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 51 · prototype

```
const FEditorViewportCameraSpeedSettings & FDisplayClusterConfiguratorSCSEditorViewportClient::GetCameraSpeedSettings() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807017)

<a id="sym-807072"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraSpeedSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 52 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-0808.md#sym-807018)

<a id="sym-807073"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetHitProxyWithoutGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 58 · prototype

```
HHitProxy * FDisplayClusterConfiguratorSCSEditorViewportClient::GetHitProxyWithoutGizmos(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0808.md#sym-807019)

Комментарий исходника

```
Gets the hit proxy at the specified viewport coordinates when viewport gizmos such as the axis widget are filtered out.
```

<a id="sym-807074"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::InvalidatePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 65 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::InvalidatePreview(bool bResetCamera=true)
```

[Разбор связанной реализации](symbols-0808.md#sym-807020)

Комментарий исходника

```
Recreates the preview scene and invalidates the owning viewport.

@param bResetCamera Whether or not to reset the camera after recreating the preview scene.
```

<a id="sym-807075"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 70 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncEditorSettings()
```

[Разбор связанной реализации](symbols-0808.md#sym-807021)

Комментарий исходника

```
Syncs local properties to editor settings.
```

<a id="sym-807076"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraToComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 77 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetCameraToComponent(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807022)

Комментарий исходника

```
Sets the local scene camera to the exact component location & rotation.

@param InComponent The component with the transform to match the view to.
```

<a id="sym-807077"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ResetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 82 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ResetCamera()
```

[Разбор связанной реализации](symbols-0808.md#sym-807023)

Комментарий исходника

```
Resets the camera position
```

<a id="sym-807078"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetRealtimePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 89 · function

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetRealtimePreview() const
```

Возвращает результат IsRealtime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает IsRealtime()
```

<a id="sym-807079"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleRealtimePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 97 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleRealtimePreview()
```

[Разбор связанной реализации](symbols-0808.md#sym-807024)

Комментарий исходника

```
Toggles realtime preview on/off.
```

<a id="sym-807080"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::FocusViewportToSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 102 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::FocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0808.md#sym-807026)

Комментарий исходника

```
Focuses the viewport on the selected components
```

<a id="sym-807081"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowFloor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 107 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowFloor() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807027)

Комментарий исходника

```
Returns true if the floor is currently visible in the viewport
```

<a id="sym-807082"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowFloor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 112 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowFloor()
```

[Разбор связанной реализации](symbols-0808.md#sym-807028)

Комментарий исходника

```
Will toggle the floor's visibility in the viewport
```

<a id="sym-807083"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 117 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowGrid()
```

[Разбор связанной реализации](symbols-0808.md#sym-807029)

Комментарий исходника

```
Returns true if the grid is currently visible in the viewport
```

<a id="sym-807084"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 122 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowGrid()
```

[Разбор связанной реализации](symbols-0808.md#sym-807030)

Комментарий исходника

```
Will toggle the grid's visibility in the viewport
```

<a id="sym-807085"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 127 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowGrid()
```

[Разбор связанной реализации](symbols-0808.md#sym-807031)

Комментарий исходника

```
Syncs the local grid option with our global grid setting.
```

<a id="sym-807086"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 132 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowOrigin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807032)

Комментарий исходника

```
Shows the world origin location.
```

<a id="sym-807087"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 137 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowOrigin() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807033)

Комментарий исходника

```
Returns true if the world origin is shown.
```

<a id="sym-807088"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetEnableAA

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 142 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetEnableAA() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807034)

Комментарий исходника

```
Returns true if AA enabled.
```

<a id="sym-807089"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleEnableAA

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 147 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleEnableAA()
```

[Разбор связанной реализации](symbols-0808.md#sym-807035)

Комментарий исходника

```
Enables or disables AA.
```

<a id="sym-807090"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 152 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowPreview()
```

[Разбор связанной реализации](symbols-0808.md#sym-807036)

Комментарий исходника

```
Shows the preview components.
```

<a id="sym-807091"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 157 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowPreview() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807037)

Комментарий исходника

```
Returns true if preview components are visible.
```

<a id="sym-807092"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowPreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 162 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SyncShowPreview()
```

[Разбор связанной реализации](symbols-0808.md#sym-807038)

Комментарий исходника

```
Syncs local preview with global preview setting.
```

<a id="sym-807093"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 167 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowViewportNames() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807039)

Комментарий исходника

```
Display viewport names under preview components.
```

<a id="sym-807094"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 172 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowViewportNames()
```

[Разбор связанной реализации](symbols-0808.md#sym-807040)

Комментарий исходника

```
Toggle whether to display viewport names or not.
```

<a id="sym-807095"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::CanToggleViewportNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 177 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::CanToggleViewportNames() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807041)

Комментарий исходника

```
Requires previews enabled.
```

<a id="sym-807096"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 180 · prototype

```
TOptional<float> FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewResolutionScale() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807042)

Комментарий исходника

```
@return The current preview scale.
```

<a id="sym-807097"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetPreviewResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 183 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetPreviewResolutionScale(float InScale)
```

[Разбор связанной реализации](symbols-0808.md#sym-807043)

Комментарий исходника

```
Sets the preview scale.
```

<a id="sym-807098"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetXformGizmoScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 186 · prototype

```
TOptional<float> FDisplayClusterConfiguratorSCSEditorViewportClient::GetXformGizmoScale() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807044)

Комментарий исходника

```
@return The current xform gizmo scale.
```

<a id="sym-807099"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::SetXformGizmoScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 189 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::SetXformGizmoScale(float InScale)
```

[Разбор связанной реализации](symbols-0808.md#sym-807045)

Комментарий исходника

```
Sets the current xform gizmo scale.
```

<a id="sym-807100"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::IsShowingXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 192 · prototype

```
bool FDisplayClusterConfiguratorSCSEditorViewportClient::IsShowingXformGizmos() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807046)

Комментарий исходника

```
@return Whether xform gizmos are being shown
```

<a id="sym-807101"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowXformGizmos

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 195 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowXformGizmos()
```

[Разбор связанной реализации](symbols-0808.md#sym-807047)

Комментарий исходника

```
Toggle whether to display xform gizmos or not.
```

<a id="sym-807102"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 200 · prototype

```
AActor * FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewActor() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807025)

Комментарий исходника

```
Gets the current preview actor instance.
```

<a id="sym-807103"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 206 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::BeginTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-0808.md#sym-807048)

Комментарий исходника

```
Initiates a transaction.
```

<a id="sym-807104"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 211 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0808.md#sym-807049)

Комментарий исходника

```
Ends the current transaction, if one exists.
```

<a id="sym-807105"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::RefreshPreviewBounds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 216 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::RefreshPreviewBounds()
```

[Разбор связанной реализации](symbols-0808.md#sym-807050)

Комментарий исходника

```
Updates preview bounds and floor positioning
```

<a id="sym-807106"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::DisplayViewportInformation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.h, строка 221 · prototype

```
void FDisplayClusterConfiguratorSCSEditorViewportClient::DisplayViewportInformation(FSceneView & SceneView,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0808.md#sym-807051)

Комментарий исходника

```
Displays relevant viewport information.
```

<a id="sym-807107"></a>

## UDisplayClusterWorldOriginComponent::UDisplayClusterWorldOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterWorldOriginComponent.cpp, строка 12 · function

```
UDisplayClusterWorldOriginComponent::UDisplayClusterWorldOriginComponent()
```

AST · строки 12–28

```
13 Инициализирует — : Super()
15 Записывает в PrimaryComponentTick.bCanEverTick значение false
17 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> OriginMesh(TEXT("/Engine/EditorMeshes/Axis_Guide"));
18 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> OriginMaterial(TEXT("/Engine/EngineMaterials/GizmoMaterial"));
19 Вызывает SetMaterial(0, OriginMaterial.Object)
20 Вызывает SetMaterial(1, OriginMaterial.Object)
21 Вызывает SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator, false)
22 Вызывает SetRelativeScale3D(FVector(1.0f, 1.0f, 1.0f))
23 Вызывает SetStaticMesh(OriginMesh.Object)
24 Вызывает SetMobility(EComponentMobility::Static)
25 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
26 Вызывает SetVisibility(true)
27 Вызывает SetCastShadow(false)
```

<a id="sym-807108"></a>

## UDisplayClusterWorldOriginComponent::UDisplayClusterWorldOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterWorldOriginComponent.h, строка 20 · prototype

```
UDisplayClusterWorldOriginComponent::UDisplayClusterWorldOriginComponent()
```

[Разбор связанной реализации](symbols-0808.md#sym-807107)

<a id="sym-807109"></a>

## UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 22 · prototype

```
UDisplayClusterConfigurationClusterNode * UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster(UDisplayClusterConfigurationClusterNode * ClusterNode,UDisplayClusterConfigurationCluster * Cluster,FString NewClusterNodeName="")
```

[Разбор связанной реализации](symbols-0805.md#sym-804164)

Комментарий исходника

```
Adds a cluster node to a cluster, removing it from its current cluster if it belongs to one.
@param ClusterNode - The cluster node to add
@param Cluster - The cluster to add the cluster node to
@param NewClusterNodeName - Optional name to add the new cluster node under in the cluster. If not supplied, the cluster node's current name is used, if possible.
@return An updated pointer to the cluster node added to the cluster.
```

<a id="sym-807110"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 29 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804165)

Комментарий исходника

```
Removes a cluster node from the cluster that owns it. The owning cluster is retrieved using the cluster node's Outer.
@param ClusterNode - The cluster node to remove
@returns true if the cluster node was successfully removed from its owning cluster
```

<a id="sym-807111"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RenameClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 37 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RenameClusterNode(UDisplayClusterConfigurationClusterNode * ClusterNode,FString NewClusterNodeName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804166)

Комментарий исходника

```
Renames a cluster node, which involves changing the key that the cluster node is stored under in its parent cluster.
@param ClusterNode - The cluster node to rename
@param NewClusterNodeName - The desired name to change to. The final name will be a unique-ified version of this name.
@return true if the cluster node was successfully renamed
```

<a id="sym-807112"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SetClusterNodeAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 44 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::SetClusterNodeAsPrimary(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804167)

Комментарий исходника

```
Sets the cluster node as the primary node.
@param ClusterNode - The cluster node to set as the primary node
@return true if the cluster node was successfully set as the primary node
```

<a id="sym-807113"></a>

## UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 51 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804162)

Комментарий исходника

```
Determines if a cluster node is the primary node in its cluster.
@param ClusterNode - The cluster node to check.
@return true if the node is the primary; otherwise, false.
```

<a id="sym-807114"></a>

## UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 60 · prototype

```
UDisplayClusterConfigurationViewport * UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode(UDisplayClusterConfigurationViewport * Viewport,UDisplayClusterConfigurationClusterNode * ClusterNode,FString NewViewportName="")
```

[Разбор связанной реализации](symbols-0805.md#sym-804170)

Комментарий исходника

```
Adds a viewport to a cluster node, removing it from its current cluster node if it belongs to one.
@param Viewport - The viewport to add
@param ClusterNode - The cluster node to add the viewport to
@param NewViewportName - Optional name to add the new viewport under in the cluster node. If not supplied, the viewport's current name is used, if possible.
@return An updated pointer to the viewport added to the cluster.
```

<a id="sym-807115"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 67 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode(UDisplayClusterConfigurationViewport * Viewport)
```

[Разбор связанной реализации](symbols-0805.md#sym-804171)

Комментарий исходника

```
Removes a viewport from the cluster node that owns it. The owning cluster node is retrieved using the viewport's Outer.
@param Viewport - The viewport to remove
@returns true if the viewport was successfully removed from its owning cluster
```

<a id="sym-807116"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RenameViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 75 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RenameViewport(UDisplayClusterConfigurationViewport * Viewport,FString NewViewportName)
```

[Разбор связанной реализации](symbols-0805.md#sym-804172)

Комментарий исходника

```
Renames a viewport, which involves changing the key that the viewport is stored under in its parent cluster node.
@param Viewport - The viewport to rename
@param NewViewportName - The desired name to change to. The final name will be a unique-ified version of this name.
@return true if the viewport was successfully renamed
```

<a id="sym-807117"></a>

## UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 83 · prototype

```
UDisplayClusterConfigurationHostDisplayData * UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData(UDisplayClusterConfigurationCluster * Cluster,FString HostIPAddress)
```

[Разбор связанной реализации](symbols-0805.md#sym-804155)

Комментарий исходника

```
Attempts to find a preexisting display data object for the specified host, and if one can't be found, creates a new one.
@param Cluster - The cluster to find the host display data object in
@param HostIPAddress - The IP address of the host to find the display data for
@return The display data that was found or created
```

<a id="sym-807118"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveUnusedHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 90 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveUnusedHostDisplayData(UDisplayClusterConfigurationCluster * Cluster)
```

[Разбор связанной реализации](symbols-0805.md#sym-804156)

Комментарий исходника

```
Removes all host display data objects from the cluster that aren't being used by any of the cluster nodes.
@param Cluster - The cluster to clean up the host display data for
@return true if any host display data was removed; otherwise, false
```

<a id="sym-807119"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 99 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForHost(FString InitialName,UDisplayClusterConfigurationCluster * ParentCluster,bool bAddZero=false)
```

[Разбор связанной реализации](symbols-0805.md#sym-804157)

Комментарий исходника

```
Gets a unique name for a host owned by the specified cluster.
@param InitialName - The initial name the host wants
@param ParentCluster - The cluster the host belongs to
@param bAddZero - Whether to add an "_0" to the initial name if it is unique
@returns A unique name for the host
```

<a id="sym-807120"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 106 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(UDisplayClusterConfigurationHostDisplayData * HostDisplayData)
```

[Разбор связанной реализации](symbols-0805.md#sym-804158)

Комментарий исходника

```
Gets the address of a host using its host display data.
@param HostDisplayData - The display data of the host to get the address for
@return The address of the host, or an empty string if no host address was found
```

<a id="sym-807121"></a>

## UE::DisplayClusterConfiguratorClusterUtils::RemoveHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 114 · prototype

```
bool UE::DisplayClusterConfiguratorClusterUtils::RemoveHost(UDisplayClusterConfigurationCluster * Cluster,FString Host)
```

[Разбор связанной реализации](symbols-0805.md#sym-804159)

Комментарий исходника

```
Removes all cluster nodes and host display data from the cluster for the specified host.
@param Cluster - The cluster to remove the host from.
@param Host - The host to remove.
@return true if any cluster nodes or host display data was removed; otherwise, false
```

<a id="sym-807122"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetHostDisplayDataForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 121 · prototype

```
UDisplayClusterConfigurationHostDisplayData * UE::DisplayClusterConfiguratorClusterUtils::GetHostDisplayDataForClusterNode(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804160)

Комментарий исходника

```
Attempts to get the host display data for the host of a cluster node.
@param ClusterNode - The cluster node whose host to get the display data for.
@return The display data for the cluster node's host, or null if no display data was found.
```

<a id="sym-807123"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetClusterNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 127 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetClusterNodeName(UDisplayClusterConfigurationClusterNode * ClusterNode)
```

[Разбор связанной реализации](symbols-0805.md#sym-804161)

Комментарий исходника

```
Gets the name that the cluster node is stored under in its parent cluster.
@return The cluster node's storage name
```

<a id="sym-807124"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 136 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForClusterNode(FString InitialName,UDisplayClusterConfigurationCluster * ParentCluster,bool bAddZero=false)
```

[Разбор связанной реализации](symbols-0805.md#sym-804163)

Комментарий исходника

```
Gets a unique name for a cluster node owned by the specified cluster.
@param InitialName - The initial name the cluster node wants
@param ParentCluster - The cluster the cluster node belongs to
@param bAddZero - Whether to add an "_0" to the initial name if it is unique
@returns A unique name for the cluster node
```

<a id="sym-807125"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 142 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetViewportName(UDisplayClusterConfigurationViewport * Viewport)
```

[Разбор связанной реализации](symbols-0805.md#sym-804168)

Комментарий исходника

```
Gets the name that the viewport is stored under in its parent cluster node.
@return The viewport's storage name
```

<a id="sym-807126"></a>

## UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 151 · prototype

```
FString UE::DisplayClusterConfiguratorClusterUtils::GetUniqueNameForViewport(FString InitialName,UDisplayClusterConfigurationClusterNode * ParentClusterNode,bool bAddZero=false)
```

[Разбор связанной реализации](symbols-0805.md#sym-804169)

Комментарий исходника

```
Gets a unique name for a viewport owned by the specified cluster node.
@param InitialName - The initial name the viewport wants
@param ParentClusterNode - The cluster node the viewport belongs to
@param bAddZero - Whether to add an "_0" to the initial name if it is unique
@returns A unique name for the viewport
```

<a id="sym-807127"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 158 · prototype

```
void UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(const TMap<FString,UDisplayClusterConfigurationClusterNode * > & InClusterNodes,TMap<FString,TMap<FString,UDisplayClusterConfigurationClusterNode * >> & OutSortedNodes)
```

[Разбор связанной реализации](symbols-0805.md#sym-804173)

Комментарий исходника

```
Sorts a list of cluster nodes by their host.
@param InClusterNodes - The list of nodes to sort
@param OutSortedNodes - The sorted nodes, indexed by the Host property of the cluster nodes
```

<a id="sym-807128"></a>

## UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/ClusterConfiguration/DisplayClusterConfiguratorClusterUtils.h, строка 165 · prototype

```
void UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(const TMap<FString,TObjectPtr<UDisplayClusterConfigurationClusterNode>> & InClusterNodes,TMap<FString,TMap<FString,UDisplayClusterConfigurationClusterNode * >> & OutSortedNodes)
```

[Разбор связанной реализации](symbols-0805.md#sym-804174)

Комментарий исходника

```
Sorts a list of cluster nodes by their host.
@param InClusterNodes - The list of nodes to sort
@param OutSortedNodes - The sorted nodes, indexed by the Host property of the cluster nodes
```

<a id="sym-807129"></a>

## UDisplayClusterConfiguratorFactory::UDisplayClusterConfiguratorFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 21 · prototype

```
UDisplayClusterConfiguratorFactory::UDisplayClusterConfiguratorFactory()
```

[Разбор связанной реализации](symbols-0805.md#sym-804457)

<a id="sym-807130"></a>

## UDisplayClusterConfiguratorFactory::~UDisplayClusterConfiguratorFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 22 · prototype

```
UDisplayClusterConfiguratorFactory::~UDisplayClusterConfiguratorFactory()
```

[Разбор связанной реализации](symbols-0805.md#sym-804458)

<a id="sym-807131"></a>

## UDisplayClusterConfiguratorFactory::ConfigureProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 25 · prototype

```
bool UDisplayClusterConfiguratorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0805.md#sym-804459)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-807132"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 26 · prototype

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0805.md#sym-804460)

<a id="sym-807133"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 28 · prototype

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0805.md#sym-804461)

<a id="sym-807134"></a>

## UDisplayClusterConfiguratorFactory::DoesSupportClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 30 · prototype

```
bool UDisplayClusterConfiguratorFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0805.md#sym-804462)

<a id="sym-807135"></a>

## UDisplayClusterConfiguratorFactory::ResolveSupportedClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 31 · prototype

```
UClass * UDisplayClusterConfiguratorFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0805.md#sym-804463)

<a id="sym-807136"></a>

## UDisplayClusterConfiguratorFactory::FactoryCreateFile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 32 · prototype

```
UObject * UDisplayClusterConfiguratorFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & InFilename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0805.md#sym-804464)

<a id="sym-807137"></a>

## UDisplayClusterConfiguratorFactory::FactoryCanImport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 33 · function

```
bool UDisplayClusterConfiguratorFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-807138"></a>

## UDisplayClusterConfiguratorFactory::GetDefaultNewAssetName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 34 · prototype

```
FString UDisplayClusterConfiguratorFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804465)

<a id="sym-807139"></a>

## UDisplayClusterConfiguratorFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 35 · prototype

```
uint32 UDisplayClusterConfiguratorFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804466)

<a id="sym-807140"></a>

## UDisplayClusterConfiguratorFactory::SetupNewBlueprint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 39 · prototype

```
void UDisplayClusterConfiguratorFactory::SetupNewBlueprint(UDisplayClusterBlueprint * NewBlueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804467)

Комментарий исходника

```
Create initial config data and components.
```

<a id="sym-807141"></a>

## UDisplayClusterConfiguratorFactory::SetupInitialBlueprintDocuments

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 42 · prototype

```
void UDisplayClusterConfiguratorFactory::SetupInitialBlueprintDocuments(UDisplayClusterBlueprint * NewBlueprint)
```

[Разбор связанной реализации](symbols-0805.md#sym-804468)

Комментарий исходника

```
Perform one time setup of open documents.
```

<a id="sym-807142"></a>

## UDisplayClusterConfiguratorFactory::OnConfigureNewAssetRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 44 · prototype

```
void UDisplayClusterConfiguratorFactory::OnConfigureNewAssetRequest(UFactory * InFactory)
```

[Разбор связанной реализации](symbols-0805.md#sym-804469)

<a id="sym-807143"></a>

## UDisplayClusterConfiguratorReimportFactory::UDisplayClusterConfiguratorReimportFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 65 · prototype

```
UDisplayClusterConfiguratorReimportFactory::UDisplayClusterConfiguratorReimportFactory()
```

[Разбор связанной реализации](symbols-0805.md#sym-804470)

<a id="sym-807144"></a>

## UDisplayClusterConfiguratorReimportFactory::CanReimport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 68 · prototype

```
bool UDisplayClusterConfiguratorReimportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0805.md#sym-804471)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-807145"></a>

## UDisplayClusterConfiguratorReimportFactory::SetReimportPaths

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 69 · prototype

```
void UDisplayClusterConfiguratorReimportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0805.md#sym-804472)

<a id="sym-807146"></a>

## UDisplayClusterConfiguratorReimportFactory::Reimport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 70 · prototype

```
EReimportResult::Type UDisplayClusterConfiguratorReimportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0805.md#sym-804473)

<a id="sym-807147"></a>

## UDisplayClusterConfiguratorReimportFactory::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/DisplayClusterConfiguratorFactory.h, строка 71 · prototype

```
int32 UDisplayClusterConfiguratorReimportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0805.md#sym-804474)

<a id="sym-807148"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisplayClusterConfiguratorReadOnlyChanged,bool)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisplayClusterConfiguratorReadOnlyChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-807149"></a>

## IDisplayClusterConfigurator::~IDisplayClusterConfigurator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 24 · prototype

```
IDisplayClusterConfigurator::~IDisplayClusterConfigurator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807150"></a>

## IDisplayClusterConfigurator::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 33 · function

```
IDisplayClusterConfigurator & IDisplayClusterConfigurator::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterConfigurator>(IDisplayClusterConfigurator::ModuleName)
```

<a id="sym-807151"></a>

## IDisplayClusterConfigurator::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 43 · function

```
bool IDisplayClusterConfigurator::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayClusterConfigurator::ModuleName)
```

<a id="sym-807152"></a>

## IDisplayClusterConfigurator::GetCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 49 · prototype

```
const FDisplayClusterConfiguratorCommands & IDisplayClusterConfigurator::GetCommands() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807153"></a>

## IDisplayClusterConfigurator::GetMenuExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 50 · prototype

```
TSharedPtr<class FExtensibilityManager> IDisplayClusterConfigurator::GetMenuExtensibilityManager() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807154"></a>

## IDisplayClusterConfigurator::GetToolBarExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfigurator.h, строка 51 · prototype

```
TSharedPtr<class FExtensibilityManager> IDisplayClusterConfigurator::GetToolBarExtensibilityManager() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807155"></a>

## IDisplayClusterConfiguratorBlueprintEditor::~IDisplayClusterConfiguratorBlueprintEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 15 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::~IDisplayClusterConfiguratorBlueprintEditor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807156"></a>

## IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 18 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE(FOnConfigReloaded)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConfigReloaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807157"></a>

## IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 19 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE(FOnObjectSelected)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectSelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807158"></a>

## IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 20 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE(FOnInvalidateViews)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInvalidateViews). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807159"></a>

## IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 21 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE(FOnClearViewportSelection)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClearViewportSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807160"></a>

## IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 22 · prototype

```
IDisplayClusterConfiguratorBlueprintEditor::DECLARE_MULTICAST_DELEGATE(FOnClusterChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807161"></a>

## IDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 31 · prototype

```
TArray<UObject * > IDisplayClusterConfiguratorBlueprintEditor::GetSelectedObjects() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807162"></a>

## IDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/IDisplayClusterConfiguratorBlueprintEditor.h, строка 33 · prototype

```
bool IDisplayClusterConfiguratorBlueprintEditor::IsObjectSelected(UObject * Obj) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807163"></a>

## IDisplayClusterConfiguratorViewDetails::~IDisplayClusterConfiguratorViewDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Details/IDisplayClusterConfiguratorViewDetails.h, строка 12 · prototype

```
IDisplayClusterConfiguratorViewDetails::~IDisplayClusterConfiguratorViewDetails()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807164"></a>

## IDisplayClusterConfiguratorBuilder::~IDisplayClusterConfiguratorBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorBuilder.h, строка 11 · prototype

```
IDisplayClusterConfiguratorBuilder::~IDisplayClusterConfiguratorBuilder()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807165"></a>

## IDisplayClusterConfiguratorItem::~IDisplayClusterConfiguratorItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorItem.h, строка 12 · prototype

```
IDisplayClusterConfiguratorItem::~IDisplayClusterConfiguratorItem()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807166"></a>

## IDisplayClusterConfiguratorItem::GetObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorItem.h, строка 16 · prototype

```
UObject * IDisplayClusterConfiguratorItem::GetObject() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807167"></a>

## IDisplayClusterConfiguratorItem::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorItem.h, строка 18 · prototype

```
void IDisplayClusterConfiguratorItem::OnSelection()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807168"></a>

## IDisplayClusterConfiguratorItem::IsSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorItem.h, строка 20 · prototype

```
bool IDisplayClusterConfiguratorItem::IsSelected()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807169"></a>

## IDisplayClusterConfiguratorView::~IDisplayClusterConfiguratorView

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorView.h, строка 14 · prototype

```
IDisplayClusterConfiguratorView::~IDisplayClusterConfiguratorView()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807170"></a>

## IDisplayClusterConfiguratorView::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorView.h, строка 17 · prototype

```
TSharedRef<SWidget> IDisplayClusterConfiguratorView::CreateWidget()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807171"></a>

## IDisplayClusterConfiguratorView::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorView.h, строка 18 · prototype

```
TSharedRef<SWidget> IDisplayClusterConfiguratorView::GetWidget()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807172"></a>

## IDisplayClusterConfiguratorView::SetEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorView.h, строка 20 · function

```
void IDisplayClusterConfiguratorView::SetEnabled(bool bInEnabled)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-807173"></a>

## IDisplayClusterConfiguratorView::GetIsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/IDisplayClusterConfiguratorView.h, строка 21 · function

```
bool IDisplayClusterConfiguratorView::GetIsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-807174"></a>

## IDisplayClusterConfiguratorViewLog::~IDisplayClusterConfiguratorViewLog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Log/IDisplayClusterConfiguratorViewLog.h, строка 13 · prototype

```
IDisplayClusterConfiguratorViewLog::~IDisplayClusterConfiguratorViewLog()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807175"></a>

## IDisplayClusterConfiguratorViewLog::GetMessageLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Log/IDisplayClusterConfiguratorViewLog.h, строка 24 · prototype

```
TSharedRef<IMessageLogListing> IDisplayClusterConfiguratorViewLog::GetMessageLogListing() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807176"></a>

## IDisplayClusterConfiguratorViewLog::CreateLogListing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Log/IDisplayClusterConfiguratorViewLog.h, строка 26 · prototype

```
TSharedRef<IMessageLogListing> IDisplayClusterConfiguratorViewLog::CreateLogListing()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807177"></a>

## IDisplayClusterConfiguratorViewLog::Log

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Log/IDisplayClusterConfiguratorViewLog.h, строка 28 · prototype

```
void IDisplayClusterConfiguratorViewLog::Log(const FText & Message,EVerbosityLevel Verbosity=EVerbosityLevel::Log)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807178"></a>

## IDisplayClusterConfiguratorOutputMappingBuilder::~IDisplayClusterConfiguratorOutputMappingBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingBuilder.h, строка 18 · prototype

```
IDisplayClusterConfiguratorOutputMappingBuilder::~IDisplayClusterConfiguratorOutputMappingBuilder()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807179"></a>

## IDisplayClusterConfiguratorOutputMappingBuilder::Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingBuilder.h, строка 28 · prototype

```
void IDisplayClusterConfiguratorOutputMappingBuilder::Build()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807180"></a>

## IDisplayClusterConfiguratorOutputMappingBuilder::GetCanvasWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingBuilder.h, строка 30 · prototype

```
TSharedRef<SWidget> IDisplayClusterConfiguratorOutputMappingBuilder::GetCanvasWidget() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807181"></a>

## IDisplayClusterConfiguratorOutputMappingBuilder::GetAllSlots

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingBuilder.h, строка 32 · prototype

```
const TArray<TSharedPtr<IDisplayClusterConfiguratorOutputMappingSlot>> & IDisplayClusterConfiguratorOutputMappingBuilder::GetAllSlots() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807182"></a>

## IDisplayClusterConfiguratorOutputMappingItem::~IDisplayClusterConfiguratorOutputMappingItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingItem.h, строка 16 · prototype

```
IDisplayClusterConfiguratorOutputMappingItem::~IDisplayClusterConfiguratorOutputMappingItem()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807183"></a>

## IDisplayClusterConfiguratorOutputMappingItem::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorOutputMappingItem.h, строка 19 · prototype

```
const FString & IDisplayClusterConfiguratorOutputMappingItem::GetNodeName() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807184"></a>

## FOutputMappingSettings::FOutputMappingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 22 · function

```
FOutputMappingSettings::FOutputMappingSettings()
```

AST · строки 22–33

```
22 Инициализирует — : bShowRuler(true), bShowWindowInfo(true), bShowWindowCornerImage(true), bShowOutsideViewports(false), bAllowClusterItemOverlap(false), bKeepClusterNodesInHosts(true), bLockViewports(false), bLockClusterNodes(false), bTintSelectedViewports(true), ViewScale(1.0f)
33 Пустое тело функции.
```

<a id="sym-807185"></a>

## FHostNodeArrangementSettings::FHostNodeArrangementSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 50 · function

```
FHostNodeArrangementSettings::FHostNodeArrangementSettings()
```

AST · строки 50–54

```
50 Инициализирует — : ArrangementType(EHostArrangementType::Wrap), WrapThreshold(5400), GridSize(4)
54 Пустое тело функции.
```

<a id="sym-807186"></a>

## FNodeAlignmentSettings::FNodeAlignmentSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 65 · function

```
FNodeAlignmentSettings::FNodeAlignmentSettings()
```

AST · строки 65–70

```
65 Инициализирует — : SnapProximity(25), AdjacentEdgesSnapPadding(0), bSnapAdjacentEdges(true), bSnapSameEdges(true)
70 Пустое тело функции.
```

<a id="sym-807187"></a>

## IDisplayClusterConfiguratorViewOutputMapping::~IDisplayClusterConfiguratorViewOutputMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 80 · prototype

```
IDisplayClusterConfiguratorViewOutputMapping::~IDisplayClusterConfiguratorViewOutputMapping()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807188"></a>

## IDisplayClusterConfiguratorViewOutputMapping::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 83 · prototype

```
IDisplayClusterConfiguratorViewOutputMapping::DECLARE_MULTICAST_DELEGATE(FOnOutputMappingBuilt)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutputMappingBuilt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807189"></a>

## IDisplayClusterConfiguratorViewOutputMapping::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 88 · prototype

```
void IDisplayClusterConfiguratorViewOutputMapping::Cleanup()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807190"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 90 · prototype

```
const FOutputMappingSettings & IDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807191"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 91 · prototype

```
FOutputMappingSettings & IDisplayClusterConfiguratorViewOutputMapping::GetOutputMappingSettings()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807192"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 93 · prototype

```
const FHostNodeArrangementSettings & IDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807193"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 94 · prototype

```
FHostNodeArrangementSettings & IDisplayClusterConfiguratorViewOutputMapping::GetHostArrangementSettings()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807194"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 96 · prototype

```
const FNodeAlignmentSettings & IDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807195"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 97 · prototype

```
FNodeAlignmentSettings & IDisplayClusterConfiguratorViewOutputMapping::GetNodeAlignmentSettings()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807196"></a>

## IDisplayClusterConfiguratorViewOutputMapping::GetOnOutputMappingBuiltDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 99 · prototype

```
FOnOutputMappingBuilt & IDisplayClusterConfiguratorViewOutputMapping::GetOnOutputMappingBuiltDelegate()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807197"></a>

## IDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 100 · prototype

```
FDelegateHandle IDisplayClusterConfiguratorViewOutputMapping::RegisterOnOutputMappingBuilt(const FOnOutputMappingBuiltDelegate & Delegate)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807198"></a>

## IDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 101 · prototype

```
void IDisplayClusterConfiguratorViewOutputMapping::UnregisterOnOutputMappingBuilt(FDelegateHandle DelegateHandle)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807199"></a>

## IDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 103 · prototype

```
void IDisplayClusterConfiguratorViewOutputMapping::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807200"></a>

## IDisplayClusterConfiguratorViewOutputMapping::JumpToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/OutputMapping/IDisplayClusterConfiguratorViewOutputMapping.h, строка 105 · prototype

```
void IDisplayClusterConfiguratorViewOutputMapping::JumpToObject(UObject * InObject)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807201"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::FDisplayClusterConfiguratorTreeBuilderOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 14 · function

```
FDisplayClusterConfiguratorTreeBuilderOutput::FDisplayClusterConfiguratorTreeBuilderOutput(TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InLinearItems)
```

AST · строки 14–17

```
15 Инициализирует — : Items(InItems) , LinearItems(InLinearItems)
17 Пустое тело функции.
```

<a id="sym-807202"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Add

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorTreeBuilderOutput::Add(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FName & InParentName,TArrayView<const FName> InParentTypes,bool bAddToHead=false)
```

[Разбор связанной реализации](symbols-0807.md#sym-806717)

Комментарий исходника

```
Add an item to the output
@param	InItem			The item to add
@param	InParentName	The name of the item's parent
@param	InParentTypes	The types of items to search. If this is empty all items will be searched.
@param	bAddToHead		Whether to add the item to the start or end of the parent's children array
```

<a id="sym-807203"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Add

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 35 · function

```
void FDisplayClusterConfiguratorTreeBuilderOutput::Add(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FName & InParentName,std::initializer_list<FName> InParentTypes,bool bAddToHead=false)
```

AST · строки 35–38

```
37 Вызывает Add(InItem, InParentName, MakeArrayView(InParentTypes), bAddToHead)
```

<a id="sym-807204"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Add

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorTreeBuilderOutput::Add(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FName & InParentName,const FName & InParentType,bool bAddToHead=false)
```

[Разбор связанной реализации](symbols-0807.md#sym-806716)

Комментарий исходника

```
Add an item to the output
@param	InItem			The item to add
@param	InParentName	The name of the item's parent
@param	InParentType	The type of items to search. If this is NAME_None all items will be searched.
@param	bAddToHead		Whether to add the item to the start or end of the parent's children array
```

<a id="sym-807205"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 55 · prototype

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeBuilderOutput::Find(const FName & InName,TArrayView<const FName> InTypes) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806719)

Комментарий исходника

```
Find the item with the specified name
@param	InName	The item's name
@param	InTypes	The types of items to search. If this is empty all items will be searched.
@return the item found, or an invalid ptr if it was not found.
```

<a id="sym-807206"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 63 · function

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeBuilderOutput::Find(const FName & InName,std::initializer_list<FName> InTypes) const
```

AST · строки 63–66

```
65 Возвращает Find(InName, MakeArrayView(InTypes))
```

<a id="sym-807207"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 74 · prototype

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeBuilderOutput::Find(const FName & InName,const FName & InType) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806718)

Комментарий исходника

```
Find the item with the specified name
@param	InName	The item's name
@param	InType	The type of items to search. If this is NAME_None all items will be searched.
@return the item found, or an invalid ptr if it was not found.
```

<a id="sym-807208"></a>

## IDisplayClusterConfiguratorTreeBuilder::~IDisplayClusterConfiguratorTreeBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 91 · prototype

```
IDisplayClusterConfiguratorTreeBuilder::~IDisplayClusterConfiguratorTreeBuilder()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807209"></a>

## IDisplayClusterConfiguratorTreeBuilder::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 95 · prototype

```
void IDisplayClusterConfiguratorTreeBuilder::Initialize(const TSharedRef<IDisplayClusterConfiguratorViewTree> & InConfiguratorTree)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807210"></a>

## IDisplayClusterConfiguratorTreeBuilder::Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeBuilder.h, строка 101 · prototype

```
void IDisplayClusterConfiguratorTreeBuilder::Build(FDisplayClusterConfiguratorTreeBuilderOutput & Output)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807211"></a>

## IDisplayClusterConfiguratorTreeItem::~IDisplayClusterConfiguratorTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 48 · prototype

```
IDisplayClusterConfiguratorTreeItem::~IDisplayClusterConfiguratorTreeItem()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807212"></a>

## IDisplayClusterConfiguratorTreeItem::NDISPLAY_TREE_BASE_ITEM_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 51 · prototype

```
IDisplayClusterConfiguratorTreeItem::NDISPLAY_TREE_BASE_ITEM_TYPE(IDisplayClusterConfiguratorTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1578)

<a id="sym-807213"></a>

## IDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 57 · prototype

```
TSharedRef<ITableRow> IDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807214"></a>

## IDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 66 · prototype

```
TSharedRef<SWidget> IDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn(const FName & ColumnName,TSharedPtr<ITableRow> TableRow,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807215"></a>

## IDisplayClusterConfiguratorTreeItem::GenerateInlineEditWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 69 · prototype

```
TSharedRef<SWidget> IDisplayClusterConfiguratorTreeItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807216"></a>

## IDisplayClusterConfiguratorTreeItem::HasInlineEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 72 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::HasInlineEditor() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807217"></a>

## IDisplayClusterConfiguratorTreeItem::ToggleInlineEditorExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 75 · prototype

```
void IDisplayClusterConfiguratorTreeItem::ToggleInlineEditorExpansion()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807218"></a>

## IDisplayClusterConfiguratorTreeItem::IsInlineEditorExpanded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 78 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::IsInlineEditorExpanded() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807219"></a>

## IDisplayClusterConfiguratorTreeItem::GetRowItemName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 81 · prototype

```
FName IDisplayClusterConfiguratorTreeItem::GetRowItemName() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807220"></a>

## IDisplayClusterConfiguratorTreeItem::GetIconStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 84 · prototype

```
FString IDisplayClusterConfiguratorTreeItem::GetIconStyle() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807221"></a>

## IDisplayClusterConfiguratorTreeItem::GetAttachName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 87 · prototype

```
FName IDisplayClusterConfiguratorTreeItem::GetAttachName() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807222"></a>

## IDisplayClusterConfiguratorTreeItem::CanRenameItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 90 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::CanRenameItem() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807223"></a>

## IDisplayClusterConfiguratorTreeItem::RequestRename

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 93 · prototype

```
void IDisplayClusterConfiguratorTreeItem::RequestRename()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807224"></a>

## IDisplayClusterConfiguratorTreeItem::CanDeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 96 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::CanDeleteItem() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807225"></a>

## IDisplayClusterConfiguratorTreeItem::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 99 · prototype

```
void IDisplayClusterConfiguratorTreeItem::DeleteItem() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807226"></a>

## IDisplayClusterConfiguratorTreeItem::CanDuplicateItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 102 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::CanDuplicateItem() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807227"></a>

## IDisplayClusterConfiguratorTreeItem::CanHideItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 105 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::CanHideItem() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807228"></a>

## IDisplayClusterConfiguratorTreeItem::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 108 · prototype

```
void IDisplayClusterConfiguratorTreeItem::SetItemHidden(bool bIsHidden)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807229"></a>

## IDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 111 · prototype

```
void IDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive(TArray<UObject * > & OutObjects) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807230"></a>

## IDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 114 · prototype

```
void IDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive(TArray<UObject * > & OutObjects) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807231"></a>

## IDisplayClusterConfiguratorTreeItem::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 117 · prototype

```
void IDisplayClusterConfiguratorTreeItem::OnItemDoubleClicked()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807232"></a>

## IDisplayClusterConfiguratorTreeItem::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 120 · prototype

```
void IDisplayClusterConfiguratorTreeItem::OnMouseEnter()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807233"></a>

## IDisplayClusterConfiguratorTreeItem::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 123 · prototype

```
void IDisplayClusterConfiguratorTreeItem::OnMouseLeave()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807234"></a>

## IDisplayClusterConfiguratorTreeItem::IsHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 126 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::IsHovered() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807235"></a>

## IDisplayClusterConfiguratorTreeItem::IsRoot

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 129 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::IsRoot() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807236"></a>

## IDisplayClusterConfiguratorTreeItem::IsChildOfRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 132 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::IsChildOfRecursive(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InParentTreeItem) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807237"></a>

## IDisplayClusterConfiguratorTreeItem::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 135 · prototype

```
FReply IDisplayClusterConfiguratorTreeItem::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807238"></a>

## IDisplayClusterConfiguratorTreeItem::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 138 · prototype

```
void IDisplayClusterConfiguratorTreeItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807239"></a>

## IDisplayClusterConfiguratorTreeItem::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 141 · prototype

```
void IDisplayClusterConfiguratorTreeItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807240"></a>

## IDisplayClusterConfiguratorTreeItem::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 144 · prototype

```
TOptional<EItemDropZone> IDisplayClusterConfiguratorTreeItem::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807241"></a>

## IDisplayClusterConfiguratorTreeItem::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 147 · prototype

```
FReply IDisplayClusterConfiguratorTreeItem::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807242"></a>

## IDisplayClusterConfiguratorTreeItem::HandleDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 150 · prototype

```
FReply IDisplayClusterConfiguratorTreeItem::HandleDrop(FDragDropEvent const & DragDropEvent)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807243"></a>

## IDisplayClusterConfiguratorTreeItem::GetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 153 · prototype

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> IDisplayClusterConfiguratorTreeItem::GetParent() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807244"></a>

## IDisplayClusterConfiguratorTreeItem::SetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 156 · prototype

```
void IDisplayClusterConfiguratorTreeItem::SetParent(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InParent)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807245"></a>

## IDisplayClusterConfiguratorTreeItem::GetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 159 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & IDisplayClusterConfiguratorTreeItem::GetChildren()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807246"></a>

## IDisplayClusterConfiguratorTreeItem::GetChildrenConst

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 162 · prototype

```
const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & IDisplayClusterConfiguratorTreeItem::GetChildrenConst() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807247"></a>

## IDisplayClusterConfiguratorTreeItem::GetFilteredChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 165 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & IDisplayClusterConfiguratorTreeItem::GetFilteredChildren()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807248"></a>

## IDisplayClusterConfiguratorTreeItem::GetConfiguratorTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 168 · prototype

```
TSharedRef<IDisplayClusterConfiguratorViewTree> IDisplayClusterConfiguratorTreeItem::GetConfiguratorTree() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807249"></a>

## IDisplayClusterConfiguratorTreeItem::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 175 · prototype

```
EDisplayClusterConfiguratorTreeFilterResult IDisplayClusterConfiguratorTreeItem::ApplyFilter(const TSharedPtr<FTextFilterExpressionEvaluator> & TextFilter)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807250"></a>

## IDisplayClusterConfiguratorTreeItem::GetFilterResult

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 178 · prototype

```
EDisplayClusterConfiguratorTreeFilterResult IDisplayClusterConfiguratorTreeItem::GetFilterResult() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807251"></a>

## IDisplayClusterConfiguratorTreeItem::SetFilterResult

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 181 · prototype

```
void IDisplayClusterConfiguratorTreeItem::SetFilterResult(EDisplayClusterConfiguratorTreeFilterResult InResult)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807252"></a>

## IDisplayClusterConfiguratorTreeItem::IsInitiallyExpanded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorTreeItem.h, строка 184 · prototype

```
bool IDisplayClusterConfiguratorTreeItem::IsInitiallyExpanded() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807253"></a>

## FDisplayClusterConfiguratorTreeArgs::FDisplayClusterConfiguratorTreeArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 27 · function

```
FDisplayClusterConfiguratorTreeArgs::FDisplayClusterConfiguratorTreeArgs()
```

AST · строки 27–30

```
28 Инициализирует — : Mode(EDisplayClusterConfiguratorTreeMode::Editor) , ContextName(TEXT("ConfiguratorTree"))
30 Пустое тело функции.
```

<a id="sym-807254"></a>

## FDisplayClusterConfiguratorTreeFilterArgs::FDisplayClusterConfiguratorTreeFilterArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 46 · function

```
FDisplayClusterConfiguratorTreeFilterArgs::FDisplayClusterConfiguratorTreeFilterArgs(TSharedPtr<FTextFilterExpressionEvaluator> InTextFilter)
```

AST · строки 46–49

```
47 Инициализирует — : TextFilter(InTextFilter) , bFlattenHierarchyOnFilter(false)
49 Пустое тело функции.
```

<a id="sym-807255"></a>

## IDisplayClusterConfiguratorViewTree::~IDisplayClusterConfiguratorViewTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 65 · prototype

```
IDisplayClusterConfiguratorViewTree::~IDisplayClusterConfiguratorViewTree()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807256"></a>

## IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 68 · prototype

```
IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHoveredItemSet,const TSharedRef<IDisplayClusterConfiguratorTreeItem> &)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoveredItemSet,const TSharedRef<IDisplayClusterConfiguratorTreeItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-807257"></a>

## IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 69 · prototype

```
IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE(FOnHoveredItemCleared)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoveredItemCleared). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807258"></a>

## IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 70 · prototype

```
IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemsSelected,const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> &)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemsSelected,const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-807259"></a>

## IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 71 · prototype

```
IDisplayClusterConfiguratorViewTree::DECLARE_MULTICAST_DELEGATE(FOnSelectionCleared)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionCleared). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807260"></a>

## IDisplayClusterConfiguratorViewTree::RebuildTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 90 · prototype

```
void IDisplayClusterConfiguratorViewTree::RebuildTree()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807261"></a>

## IDisplayClusterConfiguratorViewTree::GetEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 95 · prototype

```
UDisplayClusterConfigurationData * IDisplayClusterConfiguratorViewTree::GetEditorData() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807262"></a>

## IDisplayClusterConfiguratorViewTree::ConstructColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 101 · prototype

```
void IDisplayClusterConfiguratorViewTree::ConstructColumns(TArray<SHeaderRow::FColumn::FArguments> & OutColumnArgs)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807263"></a>

## IDisplayClusterConfiguratorViewTree::SetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 108 · prototype

```
void IDisplayClusterConfiguratorViewTree::SetHoveredItem(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InTreeItem)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807264"></a>

## IDisplayClusterConfiguratorViewTree::ClearHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 113 · prototype

```
void IDisplayClusterConfiguratorViewTree::ClearHoveredItem()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807265"></a>

## IDisplayClusterConfiguratorViewTree::GetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 118 · prototype

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> IDisplayClusterConfiguratorViewTree::GetHoveredItem() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807266"></a>

## IDisplayClusterConfiguratorViewTree::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 125 · prototype

```
void IDisplayClusterConfiguratorViewTree::SetSelectedItems(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InTreeItems)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807267"></a>

## IDisplayClusterConfiguratorViewTree::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 130 · prototype

```
void IDisplayClusterConfiguratorViewTree::ClearSelection()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807268"></a>

## IDisplayClusterConfiguratorViewTree::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 135 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> IDisplayClusterConfiguratorViewTree::GetSelectedItems() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807269"></a>

## IDisplayClusterConfiguratorViewTree::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 138 · prototype

```
void IDisplayClusterConfiguratorViewTree::GetSelectedObjects(TArray<UObject * > & OutObjects) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807270"></a>

## IDisplayClusterConfiguratorViewTree::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 144 · prototype

```
void IDisplayClusterConfiguratorViewTree::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807271"></a>

## IDisplayClusterConfiguratorViewTree::Filter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 152 · prototype

```
void IDisplayClusterConfiguratorViewTree::Filter(const FDisplayClusterConfiguratorTreeFilterArgs & InArgs,const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutFilteredItems)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807272"></a>

## IDisplayClusterConfiguratorViewTree::Sort

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 159 · prototype

```
void IDisplayClusterConfiguratorViewTree::Sort(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutSortedItems)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807273"></a>

## IDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 164 · prototype

```
FDelegateHandle IDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet(const FOnHoveredItemSetDelegate & Delegate)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807274"></a>

## IDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 169 · prototype

```
void IDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet(FDelegateHandle DelegateHandle)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807275"></a>

## IDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 174 · prototype

```
FDelegateHandle IDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared(const FOnHoveredItemClearedDelegate & Delegate)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807276"></a>

## IDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 179 · prototype

```
void IDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared(FDelegateHandle DelegateHandle)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807277"></a>

## IDisplayClusterConfiguratorViewTree::FillContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 186 · prototype

```
void IDisplayClusterConfiguratorViewTree::FillContextMenu(FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807278"></a>

## IDisplayClusterConfiguratorViewTree::BindPinnableCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 192 · prototype

```
void IDisplayClusterConfiguratorViewTree::BindPinnableCommands(FUICommandList_Pinnable & CommandList)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807279"></a>

## IDisplayClusterConfiguratorViewTree::ShowAddNewButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 197 · prototype

```
bool IDisplayClusterConfiguratorViewTree::ShowAddNewButton() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807280"></a>

## IDisplayClusterConfiguratorViewTree::FillAddNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 202 · prototype

```
void IDisplayClusterConfiguratorViewTree::FillAddNewMenu(FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807281"></a>

## IDisplayClusterConfiguratorViewTree::ShowFilterOptionsButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 207 · prototype

```
bool IDisplayClusterConfiguratorViewTree::ShowFilterOptionsButton() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807282"></a>

## IDisplayClusterConfiguratorViewTree::FillFilterOptionsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 212 · prototype

```
void IDisplayClusterConfiguratorViewTree::FillFilterOptionsMenu(FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807283"></a>

## IDisplayClusterConfiguratorViewTree::ShowViewOptionsButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 217 · prototype

```
bool IDisplayClusterConfiguratorViewTree::ShowViewOptionsButton() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807284"></a>

## IDisplayClusterConfiguratorViewTree::FillViewOptionsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 222 · prototype

```
void IDisplayClusterConfiguratorViewTree::FillViewOptionsMenu(FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807285"></a>

## IDisplayClusterConfiguratorViewTree::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/TreeViews/IDisplayClusterConfiguratorViewTree.h, строка 227 · prototype

```
FText IDisplayClusterConfiguratorViewTree::GetCornerText() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807286"></a>

## IDisplayClusterConfiguratorPreviewScene::IDisplayClusterConfiguratorPreviewScene

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorPreviewScene.h, строка 14 · function

```
IDisplayClusterConfiguratorPreviewScene::IDisplayClusterConfiguratorPreviewScene(ConstructionValues CVS)
```

AST · строки 14–16

```
15 Инициализирует — : FAdvancedPreviewScene(CVS)
16 Пустое тело функции.
```

<a id="sym-807287"></a>

## IDisplayClusterConfiguratorPreviewScene::~IDisplayClusterConfiguratorPreviewScene

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorPreviewScene.h, строка 18 · prototype

```
IDisplayClusterConfiguratorPreviewScene::~IDisplayClusterConfiguratorPreviewScene()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807288"></a>

## IDisplayClusterConfiguratorViewViewport::~IDisplayClusterConfiguratorViewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorViewViewport.h, строка 14 · prototype

```
IDisplayClusterConfiguratorViewViewport::~IDisplayClusterConfiguratorViewViewport()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807289"></a>

## IDisplayClusterConfiguratorViewViewport::GetPreviewScene

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorViewViewport.h, строка 17 · prototype

```
TSharedRef<IDisplayClusterConfiguratorPreviewScene> IDisplayClusterConfiguratorViewViewport::GetPreviewScene() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807290"></a>

## IDisplayClusterConfiguratorViewportBuilder::~IDisplayClusterConfiguratorViewportBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorViewportBuilder.h, строка 12 · prototype

```
IDisplayClusterConfiguratorViewportBuilder::~IDisplayClusterConfiguratorViewportBuilder()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807291"></a>

## IDisplayClusterConfiguratorViewportBuilder::BuildViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorViewportBuilder.h, строка 15 · prototype

```
void IDisplayClusterConfiguratorViewportBuilder::BuildViewport()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807292"></a>

## IDisplayClusterConfiguratorViewportBuilder::ClearViewportSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Public/Views/Viewport/IDisplayClusterConfiguratorViewportBuilder.h, строка 17 · prototype

```
void IDisplayClusterConfiguratorViewportBuilder::ClearViewportSelection()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807293"></a>

## FDisplayClusterDetailsGenerator_Base::FindPropertyTreeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 37 · function

```
TSharedPtr<IDetailTreeNode> FDisplayClusterDetailsGenerator_Base::FindPropertyTreeNode(const TSharedRef<IDetailTreeNode> & Node,const FCachedPropertyPath & PropertyPath)
```

AST · строки 37–68

```
39 Если (Node->GetNodeType() == EDetailNodeType::Item)
41   Если (Node->GetNodeName() == PropertyPath.GetLastSegment().GetName())
43     Объявляет — TSharedPtr<IPropertyHandle> FoundPropertyHandle = Node->CreatePropertyHandle();
44     Объявляет — FString FoundPropertyPath = FoundPropertyHandle->GeneratePathToProperty();
46     Если (PropertyPath == FoundPropertyPath)
48       Возвращает Node
52   Возвращает nullptr
54 Иначе
56   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
57   Вызывает Node->GetChildren(Children)
58   Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
60     Если (TSharedPtr<IDetailTreeNode> PropertyTreeNode = FindPropertyTreeNode(Child, PropertyPath))
62       Возвращает PropertyTreeNode
66   Возвращает nullptr
```

<a id="sym-807294"></a>

## FDisplayClusterDetailsGenerator_Base::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 70 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterDetailsGenerator_Base::FindPropertyHandle(IPropertyRowGenerator & PropertyRowGenerator,const FCachedPropertyPath & PropertyPath)
```

AST · строки 70–83

```
72 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
74 Перебор — for (const TSharedRef<IDetailTreeNode>& RootNode : RootNodes)
76   Если (TSharedPtr<IDetailTreeNode> PropertyTreeNode = FindPropertyTreeNode(RootNode, PropertyPath))
78     Возвращает PropertyTreeNode->CreatePropertyHandle()
82 Возвращает nullptr
```

<a id="sym-807295"></a>

## MakePropertyTransactional

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 87 · function

```
TSharedPtr<IPropertyHandle> MakePropertyTransactional(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 87–109

```
89 Если (PropertyHandle.IsValid())
91   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle] { TArray<UObject*> OuterObjects; PropertyHandle->GetOuterObjects(OuterObjects); for (UObject* Object : OuterObjects) { if (!Object->HasAnyFlags(RF_Transactional)) { Object->SetFlags(RF_Transactional); } SaveToTransactionBuffer(Object, false); SnapshotTransactionBuffer(Object); } }))
108 Возвращает PropertyHandle
```

<a id="sym-807296"></a>

## MakePropertyTransactional::__anon457976990102

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 92 · function

```
MakePropertyTransactional::__anon457976990102
```

Лямбда AST · строки 92–105

```
91 Захват лямбды — [PropertyHandle]
93 Объявляет — TArray<UObject*> OuterObjects;
94 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
95 Перебор — for (UObject* Object : OuterObjects)
97   Если (!Object->HasAnyFlags(RF_Transactional))
99     Вызывает Object->SetFlags(RF_Transactional)
102   Вызывает SaveToTransactionBuffer(Object, false)
103   Вызывает SnapshotTransactionBuffer(Object)
```

<a id="sym-807297"></a>

## FDisplayClusterDetailsGenerator_RootActor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 111 · function

```
TSharedRef<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsGenerator_RootActor::MakeInstance()
```

AST · строки 111–114

```
113 Возвращает MakeShareable(new FDisplayClusterDetailsGenerator_RootActor())
```

<a id="sym-807298"></a>

## FRootActorDetailsCustomization::FRootActorDetailsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 123 · function

```
FRootActorDetailsCustomization::FRootActorDetailsCustomization(const TSharedRef<FDisplayClusterDetailsDataModel> & InDetailsDataModel)
```

AST · строки 123–125

```
124 Инициализирует — : DetailsDataModel(InDetailsDataModel)
125 Пустое тело функции.
```

<a id="sym-807299"></a>

## FRootActorDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 127 · function

```
void FRootActorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 127–177

```
129 Объявляет — auto AddProperty = [&DetailBuilder](IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false) { TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, ADisplayClusterRootActor::StaticClass()); if (bExpandChildProperties) { PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1")); } Category.AddProperty(PropertyHandle); };
142 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailBuilder.GetSelectedObjects();
144 Объявляет — TArray<UObject*> RootComponents;
145 Вызывает Algo::Transform(SelectedObjects, RootComponents, [](TWeakObjectPtr<UObject> Obj) { USceneComponent* RootComponent = nullptr; if (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Obj.Get())) { RootComponent = RootActor->GetRootComponent(); } return RootComponent; })
156 Вызывает DetailBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeLocationPropertyName())
157 Вызывает DetailBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeRotationPropertyName())
158 Вызывает DetailBuilder.AddObjectPropertyData(RootComponents, USceneComponent::GetRelativeScale3DPropertyName())
161 Объявляет — IDetailCategoryBuilder& ViewportsCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportsCategory"), LOCTEXT("CustomViewportsCategoryLabel", "Viewports"));
162 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("OuterViewportUpscalerSettingsRef"))
163 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("ViewportScreenPercentageMultiplierRef"))
164 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("FreezeRenderOuterViewportsRef"))
166 Объявляет — IDetailCategoryBuilder& InnerFrustumCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomICVFXCategory"), LOCTEXT("CustomICVFXCategoryLabel", "In-Camera VFX"));
167 Вызывает AddProperty(InnerFrustumCategoryBuilder, TEXT("GlobalInnerFrustumUpscalerSettingsRef"))
168 Вызывает AddProperty(InnerFrustumCategoryBuilder, TEXT("ShowInnerFrustumOverlapsRef"))
169 Вызывает AddProperty(InnerFrustumCategoryBuilder, GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, InnerFrustumPriority))
172 Объявляет — IDetailCategoryBuilder& ViewportChromakeyCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportChromakeyCategory"), LOCTEXT("CustomViewportChromakeyCategoryLabel", "Chromakey"));
173 Вызывает AddProperty(ViewportChromakeyCategoryBuilder, TEXT("GlobalChromakeyColorRef"))
175 Объявляет — IDetailCategoryBuilder& ViewportChromakeyMarkersCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportChromakeyMarkersCategory"), LOCTEXT("CustomViewportChromakeyMarkersCategoryLabel", "Chromakey Markers"));
176 Вызывает AddProperty(ViewportChromakeyMarkersCategoryBuilder, TEXT("GlobalChromakeyMarkersRef"), true)
```

<a id="sym-807300"></a>

## FRootActorDetailsCustomization::CustomizeDetails::__anon457976990202

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 130 · function

```
FRootActorDetailsCustomization::CustomizeDetails::__anon457976990202(IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false)
```

Лямбда AST · строки 130–139

```
129 Захват лямбды — [&DetailBuilder]
131 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, ADisplayClusterRootActor::StaticClass());
133 Если (bExpandChildProperties)
135   Вызывает PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1"))
138 Вызывает Category.AddProperty(PropertyHandle)
```

<a id="sym-807301"></a>

## FRootActorDetailsCustomization::CustomizeDetails::__anon457976990302

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 146 · function

```
FRootActorDetailsCustomization::CustomizeDetails::__anon457976990302(TWeakObjectPtr<UObject> Obj)
```

Лямбда AST · строки 146–154

```
145 Захват лямбды — []
147 Объявляет — USceneComponent* RootComponent = nullptr;
148 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Obj.Get()))
150   Записывает в RootComponent значение RootActor->GetRootComponent()
153 Возвращает RootComponent
```

<a id="sym-807302"></a>

## FDisplayClusterDetailsGenerator_RootActor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 183 · function

```
void FDisplayClusterDetailsGenerator_RootActor::Initialize(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 183–189

```
185 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(ADisplayClusterRootActor::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([DetailsDataModel] { return MakeShared<FRootActorDetailsCustomization>(DetailsDataModel); }))
```

<a id="sym-807303"></a>

## FDisplayClusterDetailsGenerator_RootActor::Initialize::__anon457976990402

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 186 · function

```
FDisplayClusterDetailsGenerator_RootActor::Initialize::__anon457976990402
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [DetailsDataModel]
187 Возвращает MakeShared<FRootActorDetailsCustomization>(DetailsDataModel)
```

<a id="sym-807304"></a>

## FDisplayClusterDetailsGenerator_RootActor::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 191 · function

```
void FDisplayClusterDetailsGenerator_RootActor::Destroy(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 191–194

```
193 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(ADisplayClusterRootActor::StaticClass())
```

<a id="sym-807305"></a>

## FDisplayClusterDetailsGenerator_RootActor::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 196 · function

```
void FDisplayClusterDetailsGenerator_RootActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FDisplayClusterDetailsDataModel & OutDetailsDataModel)
```

AST · строки 196–234

```
198 Вызывает RootActors.Empty()
200 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
201 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
203   Если (SelectedObject.IsValid() && SelectedObject->IsA<ADisplayClusterRootActor>())
205     Объявляет — TWeakObjectPtr<ADisplayClusterRootActor> SelectedRootActor = CastChecked<ADisplayClusterRootActor>(SelectedObject.Get());
206     Вызывает RootActors.Add(SelectedRootActor)
211 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection InnerFrustumDetailsSection;
212 Записывает в InnerFrustumDetailsSection.DisplayName значение LOCTEXT("InnerFrustumDetailsSectionLabel", "Inner Frustum")
213 Вызывает InnerFrustumDetailsSection.Categories.Add(TEXT("CustomViewportsCategory"))
214 Вызывает InnerFrustumDetailsSection.Categories.Add(TEXT("CustomICVFXCategory"))
215 Записывает в InnerFrustumDetailsSection.EditConditionPropertyHandle значение FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterConfigurationData, StageSettings.bEnableInnerFrustums))
217 Вызывает OutDetailsDataModel.DetailsSections.Add(InnerFrustumDetailsSection)
221 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection TransformDetailsSection;
222 Вызывает TransformDetailsSection.Categories.Add(TEXT("TransformCommon"))
224 Вызывает OutDetailsDataModel.DetailsSections.Add(TransformDetailsSection)
228 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection ChromakeyDetailsSection;
229 Вызывает ChromakeyDetailsSection.Categories.Add(TEXT("CustomViewportChromakeyCategory"))
230 Вызывает ChromakeyDetailsSection.Categories.Add(TEXT("CustomViewportChromakeyMarkersCategory"))
232 Вызывает OutDetailsDataModel.DetailsSections.Add(ChromakeyDetailsSection)
```

<a id="sym-807306"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 236 · function

```
TSharedRef<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsGenerator_ICVFXCamera::MakeInstance()
```

AST · строки 236–239

```
238 Возвращает MakeShareable(new FDisplayClusterDetailsGenerator_ICVFXCamera())
```

<a id="sym-807307"></a>

## FICVFXCameraDetailsCustomization::FICVFXCameraDetailsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 248 · function

```
FICVFXCameraDetailsCustomization::FICVFXCameraDetailsCustomization(const TSharedRef<FDisplayClusterDetailsDataModel> & InDetailsDataModel)
```

AST · строки 248–250

```
249 Инициализирует — : DetailsDataModel(InDetailsDataModel)
250 Пустое тело функции.
```

<a id="sym-807308"></a>

## FICVFXCameraDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 252 · function

```
void FICVFXCameraDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 252–290

```
254 Объявляет — auto AddProperty = [&DetailBuilder](IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false) { TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, UDisplayClusterICVFXCameraComponent::StaticClass()); if (bExpandChildProperties) { PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1")); } Category.AddProperty(PropertyHandle); };
266 Объявляет — IDetailCategoryBuilder& ICVFXCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomICVFXCategory"), LOCTEXT("CustomICVFXCategoryLabel", "In-Camera VFX"));
268 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("UpscalerSettingsRef"))
269 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("BufferRatioRef"))
271 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("ExternalCameraActorRef"))
272 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("HiddenICVFXViewportsRef"))
274 Объявляет — IDetailCategoryBuilder& SoftEdgeCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomSoftEdgeCategory"), LOCTEXT("CustomSoftEdgeCategoryLabel", "Soft Edge"));
275 Вызывает AddProperty(SoftEdgeCategoryBuilder, TEXT("SoftEdgeRef"), true)
277 Объявляет — IDetailCategoryBuilder& BorderCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomBorderCategory"), LOCTEXT("CustomBorderCategoryLabel", "Border"));
278 Вызывает AddProperty(BorderCategoryBuilder, TEXT("BorderRef"), true)
280 Объявляет — IDetailCategoryBuilder& OverscanCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomOverscanCategory"), LOCTEXT("CustomOverscanCategoryLabel", "Inner Frustum Overscan"));
281 Вызывает AddProperty(OverscanCategoryBuilder, TEXT("CustomFrustumRef"), true)
283 Объявляет — IDetailCategoryBuilder& ChromakeyCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomChromakeyCategory"), LOCTEXT("CustomChromakeyCategoryLabel", "Chromakey"));
284 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeyTypeRef"))
285 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeySettingsSourceRef"))
286 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeyColorRef"))
288 Объявляет — IDetailCategoryBuilder& ChromakeyMarkersCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomChromakeyMarkersCategory"), LOCTEXT("CustomChromakeyMarkersCategoryLabel", "ChromakeyMarkers"));
289 Вызывает AddProperty(ChromakeyMarkersCategoryBuilder, TEXT("ChromakeyMarkersRef"), true)
```

<a id="sym-807309"></a>

## FICVFXCameraDetailsCustomization::CustomizeDetails::__anon457976990502

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 255 · function

```
FICVFXCameraDetailsCustomization::CustomizeDetails::__anon457976990502(IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false)
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [&DetailBuilder]
256 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, UDisplayClusterICVFXCameraComponent::StaticClass());
258 Если (bExpandChildProperties)
260   Вызывает PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1"))
263 Вызывает Category.AddProperty(PropertyHandle)
```

<a id="sym-807310"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 296 · function

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 296–302

```
298 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(UDisplayClusterICVFXCameraComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([DetailsDataModel] { return MakeShared<FICVFXCameraDetailsCustomization>(DetailsDataModel); }))
```

<a id="sym-807311"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize::__anon457976990602

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 299 · function

```
FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize::__anon457976990602
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [DetailsDataModel]
300 Возвращает MakeShared<FICVFXCameraDetailsCustomization>(DetailsDataModel)
```

<a id="sym-807312"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 304 · function

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::Destroy(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 304–307

```
306 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(UDisplayClusterICVFXCameraComponent::StaticClass())
```

<a id="sym-807313"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.cpp, строка 309 · function

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FDisplayClusterDetailsDataModel & OutDetailsDataModel)
```

AST · строки 309–349

```
311 Вызывает CameraComponents.Empty()
313 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
314 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
316   Если (SelectedObject.IsValid() && SelectedObject->IsA<UDisplayClusterICVFXCameraComponent>())
318     Объявляет — TWeakObjectPtr<UDisplayClusterICVFXCameraComponent> SelectedCameraComponent = CastChecked<UDisplayClusterICVFXCameraComponent>(SelectedObject.Get());
319     Вызывает CameraComponents.Add(SelectedCameraComponent)
324 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection InnerFrustumDetailsSection;
325 Записывает в InnerFrustumDetailsSection.DisplayName значение LOCTEXT("InnerFrustumDetailsSectionLabel", "Inner Frustum")
326 Записывает в InnerFrustumDetailsSection.EditConditionPropertyHandle значение FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterICVFXCameraComponent, CameraSettings.bEnable))
327 Записывает в InnerFrustumDetailsSection.Categories значение { TEXT("CustomICVFXCategory"), TEXT("CustomSoftEdgeCategory"), TEXT("CustomBorderCategory") }
329 Вызывает OutDetailsDataModel.DetailsSections.Add(InnerFrustumDetailsSection)
333 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection InnerFrustumOverscanDetailsSection;
334 Записывает в InnerFrustumOverscanDetailsSection.DisplayName значение LOCTEXT("InnerFrustumOverscanDetailsSectionLabel", "Inner Frustum Overscan")
335 Записывает в InnerFrustumOverscanDetailsSection.EditConditionPropertyHandle значение FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterICVFXCameraComponent, CameraSettings.CustomFrustum.bEnable))
336 Записывает в InnerFrustumOverscanDetailsSection.Categories значение { TEXT("CustomOverscanCategory") }
338 Вызывает OutDetailsDataModel.DetailsSections.Add(InnerFrustumOverscanDetailsSection)
342 Объявляет — FDisplayClusterDetailsDataModel::FDetailsSection ChromakeyDetailsSection;
343 Записывает в ChromakeyDetailsSection.DisplayName значение LOCTEXT("ChromakeyDetailsSectionLabel", "Chromakey")
344 Записывает в ChromakeyDetailsSection.EditConditionPropertyHandle значение FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterICVFXCameraComponent, CameraSettings.Chromakey.bEnable))
345 Записывает в ChromakeyDetailsSection.Categories значение { TEXT("CustomChromakeyCategory"), TEXT("CustomChromakeyMarkersCategory") }
347 Вызывает OutDetailsDataModel.DetailsSections.Add(ChromakeyDetailsSection)
```

<a id="sym-807314"></a>

## FDisplayClusterDetailsGenerator_Base::FindPropertyTreeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 23 · prototype

```
TSharedPtr<IDetailTreeNode> FDisplayClusterDetailsGenerator_Base::FindPropertyTreeNode(const TSharedRef<IDetailTreeNode> & Node,const FCachedPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0808.md#sym-807293)

Комментарий исходника

```
Recursively searches the detail tree hierarchy for a property detail tree node whose name matches the specified name
```

<a id="sym-807315"></a>

## FDisplayClusterDetailsGenerator_Base::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 26 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterDetailsGenerator_Base::FindPropertyHandle(IPropertyRowGenerator & PropertyRowGenerator,const FCachedPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0808.md#sym-807294)

Комментарий исходника

```
Finds a property handle in the specified property row generator whose name matches the specified name
```

<a id="sym-807316"></a>

## FDisplayClusterDetailsGenerator_RootActor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 33 · prototype

```
TSharedRef<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsGenerator_RootActor::MakeInstance()
```

[Разбор связанной реализации](symbols-0808.md#sym-807297)

<a id="sym-807317"></a>

## FDisplayClusterDetailsGenerator_RootActor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 36 · prototype

```
void FDisplayClusterDetailsGenerator_RootActor::Initialize(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0808.md#sym-807302)

Комментарий исходника

```
~ IDisplayClusterDetailsDataModelGenerator interface
```

<a id="sym-807318"></a>

## FDisplayClusterDetailsGenerator_RootActor::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 37 · prototype

```
void FDisplayClusterDetailsGenerator_RootActor::Destroy(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0808.md#sym-807304)

<a id="sym-807319"></a>

## FDisplayClusterDetailsGenerator_RootActor::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 38 · prototype

```
void FDisplayClusterDetailsGenerator_RootActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FDisplayClusterDetailsDataModel & OutDetailsDataModel)
```

[Разбор связанной реализации](symbols-0808.md#sym-807305)

<a id="sym-807320"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 50 · prototype

```
TSharedRef<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsGenerator_ICVFXCamera::MakeInstance()
```

[Разбор связанной реализации](symbols-0808.md#sym-807306)

<a id="sym-807321"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 53 · prototype

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::Initialize(const TSharedRef<class FDisplayClusterDetailsDataModel> & InDetailsDataModel,const TSharedRef<IPropertyRowGenerator> & InPropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0808.md#sym-807310)

Комментарий исходника

```
~ IDisplayClusterDetailsDataModelGenerator interface
```

<a id="sym-807322"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 54 · prototype

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::Destroy(const TSharedRef<class FDisplayClusterDetailsDataModel> & InDetailsDataModel,const TSharedRef<IPropertyRowGenerator> & InPropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0808.md#sym-807312)

<a id="sym-807323"></a>

## FDisplayClusterDetailsGenerator_ICVFXCamera::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DataModelGenerators/DisplayClusterDetailsGenerator_RootActor.h, строка 55 · prototype

```
void FDisplayClusterDetailsGenerator_ICVFXCamera::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FDisplayClusterDetailsDataModel & OutDetailsDataModel)
```

[Разбор связанной реализации](symbols-0808.md#sym-807313)

<a id="sym-807324"></a>

## FDisplayClusterDetailsCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsCommands.cpp, строка 7 · function

```
void FDisplayClusterDetailsCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(OpenDetailsDrawer, "Open In-Camera VFX Drawer", "Opens the In-Camera VFX details drawer from the status bar", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::SpaceBar))
```

<a id="sym-807325"></a>

## FDisplayClusterDetailsCommands::FDisplayClusterDetailsCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsCommands.h, строка 15 · function

```
FDisplayClusterDetailsCommands::FDisplayClusterDetailsCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FDisplayClusterDetailsCommands>(TEXT("DisplayClusterDetails"), NSLOCTEXT("Contexts", "DisplayClusterDetails", "Display Cluster Details"), NAME_None, FDisplayClusterDetailsStyle::Get().GetStyleSetName())
18 Пустое тело функции.
```

<a id="sym-807326"></a>

## FDisplayClusterDetailsCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsCommands.h, строка 20 · prototype

```
void FDisplayClusterDetailsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0808.md#sym-807324)

<a id="sym-807327"></a>

## FFastColorStructCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FFastColorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFastColorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FFastColorStructCustomization)
```

<a id="sym-807328"></a>

## FFastColorStructCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 29 · function

```
void FFastColorStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 29–35

```
31 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-807329"></a>

## FFastColorStructCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 37 · function

```
void FFastColorStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-807330"></a>

## FColorPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 44 · function

```
bool FColorPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 44–47

```
46 Возвращает PropertyHandle.HasMetaData(TEXT("ColorGradingMode"))
```

<a id="sym-807331"></a>

## FDisplayClusterDetailsDataModel::FDisplayClusterDetailsDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 50 · function

```
FDisplayClusterDetailsDataModel::FDisplayClusterDetailsDataModel()
```

AST · строки 50–65

```
52 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
54 Объявляет — FPropertyRowGeneratorArgs Args;
55 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
56 Вызывает PropertyRowGenerator->OnRowsRefreshed().AddRaw(this, &FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed)
58 Объявляет — TSharedRef<FColorPropertyTypeIdentifier> ColorPropertyTypeIdentifier = MakeShared<FColorPropertyTypeIdentifier>();
62 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
63 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4f, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
64 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(NAME_Vector4d, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFastColorStructCustomization::MakeInstance), ColorPropertyTypeIdentifier)
```

<a id="sym-807332"></a>

## FDisplayClusterDetailsDataModel::GetObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 67 · function

```
TArray<TWeakObjectPtr<UObject>> FDisplayClusterDetailsDataModel::GetObjects() const
```

AST · строки 67–75

```
69 Если (PropertyRowGenerator.IsValid())
71   Возвращает PropertyRowGenerator->GetSelectedObjects()
74 Возвращает TArray<TWeakObjectPtr<UObject>>()
```

<a id="sym-807333"></a>

## FDisplayClusterDetailsDataModel::SetObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 77 · function

```
void FDisplayClusterDetailsDataModel::SetObjects(const TArray<UObject * > & InObjects)
```

AST · строки 77–121

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterDetailsDataModel::SetObjects)
82 Объявляет — bool bUpdateDataModel = false;
83 Если (PropertyRowGenerator.IsValid())
85   Объявляет — const TArray<TWeakObjectPtr<UObject>>& CurrentObjects = PropertyRowGenerator->GetSelectedObjects();
87   Если (CurrentObjects.Num() != InObjects.Num())
89     Записывает в bUpdateDataModel значение true
91   Иначе
93     Перебор — for (UObject* NewObject : InObjects)
95       Если (!CurrentObjects.Contains(NewObject))
97         Записывает в bUpdateDataModel значение true
98         Выходит из ближайшего цикла или switch — break;
104 Если (bUpdateDataModel)
106   Вызывает Reset()
108   Перебор — for (const UObject* Object : InObjects)
110     Если (Object)
112       Вызывает InitializeDataModelGenerator(Object->GetClass())
116   Если (PropertyRowGenerator.IsValid())
118     Вызывает PropertyRowGenerator->SetObjects(InObjects)
```

<a id="sym-807334"></a>

## FDisplayClusterDetailsDataModel::HasObjectOfType

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 123 · function

```
bool FDisplayClusterDetailsDataModel::HasObjectOfType(const UClass * InClass) const
```

AST · строки 123–139

```
125 Если (PropertyRowGenerator.IsValid())
127   Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyRowGenerator->GetSelectedObjects();
129   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
131     Если (Object.IsValid() && Object->GetClass()->IsChildOf(InClass))
133       Возвращает true
138 Возвращает false
```

<a id="sym-807335"></a>

## FDisplayClusterDetailsDataModel::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 141 · function

```
void FDisplayClusterDetailsDataModel::Reset()
```

AST · строки 141–151

```
143 Перебор — for (const TPair<TWeakObjectPtr<UClass>, TSharedPtr<IDisplayClusterDetailsDataModelGenerator>>& GeneratorInstance : DataModelGeneratorInstances)
145   Вызывает GeneratorInstance.Value->Destroy(SharedThis(this), PropertyRowGenerator.ToSharedRef())
146   Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(GeneratorInstance.Key.Get())
149 Вызывает DataModelGeneratorInstances.Empty()
150 Вызывает DetailsSections.Empty()
```

<a id="sym-807336"></a>

## FDisplayClusterDetailsDataModel::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 153 · function

```
void FDisplayClusterDetailsDataModel::GetDrawerState(FDisplayClusterDetailsDrawerState & OutDrawerState)
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-807337"></a>

## FDisplayClusterDetailsDataModel::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 157 · function

```
void FDisplayClusterDetailsDataModel::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

AST · строки 157–182

```
159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterDetailsDataModel::SetDrawerState)
161 Объявляет — TArray<UObject*> ObjectsToSelect;
162 Перебор — for (const TWeakObjectPtr<UObject>& Object : InDrawerState.SelectedObjects)
164   Если (Object.IsValid())
166     Вызывает ObjectsToSelect.Add(Object.Get())
170 Перебор — for (const UObject* Object : ObjectsToSelect)
172   Если (Object)
174     Вызывает InitializeDataModelGenerator(Object->GetClass())
178 Если (PropertyRowGenerator.IsValid())
180   Вызывает PropertyRowGenerator->SetObjects(ObjectsToSelect)
```

<a id="sym-807338"></a>

## FDisplayClusterDetailsDataModel::InitializeDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 184 · function

```
void FDisplayClusterDetailsDataModel::InitializeDataModelGenerator(UClass * InClass)
```

AST · строки 184–202

```
186 Объявляет — UClass* CurrentClass = InClass;
187 Цикл с условием — while (CurrentClass)
189   Если (RegisteredDataModelGenerators.Contains(CurrentClass) && !DataModelGeneratorInstances.Contains(CurrentClass))
191     Если (RegisteredDataModelGenerators[CurrentClass].IsBound())
193       Объявляет — TSharedRef<IDisplayClusterDetailsDataModelGenerator> Generator = RegisteredDataModelGenerators[CurrentClass].Execute();
194       Вызывает Generator->Initialize(SharedThis(this), PropertyRowGenerator.ToSharedRef())
196       Вызывает DataModelGeneratorInstances.Add(CurrentClass, Generator)
200   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
```

<a id="sym-807339"></a>

## FDisplayClusterDetailsDataModel::GetDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 204 · function

```
TSharedPtr<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsDataModel::GetDataModelGenerator(UClass * InClass) const
```

AST · строки 204–218

```
206 Объявляет — UClass* CurrentClass = InClass;
207 Цикл с условием — while (CurrentClass)
209   Если (DataModelGeneratorInstances.Contains(CurrentClass))
211     Возвращает DataModelGeneratorInstances[CurrentClass]
214   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
217 Возвращает nullptr
```

<a id="sym-807340"></a>

## FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.cpp, строка 220 · function

```
void FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed()
```

AST · строки 220–244

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed)
224 Вызывает DetailsSections.Empty()
226 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator->GetSelectedObjects();
228 Если (SelectedObjects.Num() == 1)
230   Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
232   Если (SelectedObject.IsValid())
234     Если (TSharedPtr<IDisplayClusterDetailsDataModelGenerator> Generator = GetDataModelGenerator(SelectedObject->GetClass()))
236       Вызывает Generator->GenerateDataModel(*PropertyRowGenerator, *this)
243 Вызывает OnDataModelGeneratedDelegate.Broadcast()
```

<a id="sym-807341"></a>

## IDisplayClusterDetailsDataModelGenerator::~IDisplayClusterDetailsDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 17 · function

```
IDisplayClusterDetailsDataModelGenerator::~IDisplayClusterDetailsDataModelGenerator()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-807342"></a>

## IDisplayClusterDetailsDataModelGenerator::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 19 · prototype

```
void IDisplayClusterDetailsDataModelGenerator::Initialize(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807343"></a>

## IDisplayClusterDetailsDataModelGenerator::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 20 · prototype

```
void IDisplayClusterDetailsDataModelGenerator::Destroy(const TSharedRef<class FDisplayClusterDetailsDataModel> & DetailsDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807344"></a>

## IDisplayClusterDetailsDataModelGenerator::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 23 · prototype

```
void IDisplayClusterDetailsDataModelGenerator::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,class FDisplayClusterDetailsDataModel & OutDetailsDataModel)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807345"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IDisplayClusterDetailsDataModelGenerator>,FGetDetailsDataModelGenerator)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IDisplayClusterDetailsDataModelGenerator>,FGetDetailsDataModelGenerator). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-807346"></a>

## FDisplayClusterDetailsDataModel::RegisterDetailsDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 36 · function

```
void FDisplayClusterDetailsDataModel::RegisterDetailsDataModelGenerator(FGetDetailsDataModelGenerator CreateGeneratorDelegate)
```

AST · строки 36–40

```
38 Объявляет — UClass* Class = T::StaticClass();
39 Вызывает RegisteredDataModelGenerators.Add(Class, CreateGeneratorDelegate)
```

<a id="sym-807347"></a>

## FDisplayClusterDetailsDataModel::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 80 · prototype

```
FDisplayClusterDetailsDataModel::DECLARE_MULTICAST_DELEGATE(FOnDataModelGenerated)
```

Явное объявление · строки 80–80

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataModelGenerated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-807348"></a>

## FDisplayClusterDetailsDataModel::FDisplayClusterDetailsDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 83 · prototype

```
FDisplayClusterDetailsDataModel::FDisplayClusterDetailsDataModel()
```

[Разбор связанной реализации](symbols-0808.md#sym-807331)

<a id="sym-807349"></a>

## FDisplayClusterDetailsDataModel::GetPropertyRowGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 86 · function

```
TSharedRef<IPropertyRowGenerator> FDisplayClusterDetailsDataModel::GetPropertyRowGenerator() const
```

Возвращает результат PropertyRowGenerator.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает PropertyRowGenerator.ToSharedRef()
```

<a id="sym-807350"></a>

## FDisplayClusterDetailsDataModel::GetObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 89 · prototype

```
TArray<TWeakObjectPtr<UObject>> FDisplayClusterDetailsDataModel::GetObjects() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807332)

Комментарий исходника

```
Gets the list of objects from which the details properties were generated from
```

<a id="sym-807351"></a>

## FDisplayClusterDetailsDataModel::SetObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 92 · prototype

```
void FDisplayClusterDetailsDataModel::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0808.md#sym-807333)

Комментарий исходника

```
Sets the objects from which the details properties will be generated
```

<a id="sym-807352"></a>

## FDisplayClusterDetailsDataModel::HasObjectOfType

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 95 · prototype

```
bool FDisplayClusterDetailsDataModel::HasObjectOfType(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807334)

Комментарий исходника

```
Gets whether the data model has objects of the specified class
```

<a id="sym-807353"></a>

## FDisplayClusterDetailsDataModel::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 98 · prototype

```
void FDisplayClusterDetailsDataModel::Reset()
```

[Разбор связанной реализации](symbols-0808.md#sym-807335)

Комментарий исходника

```
Resets the data model to be empty
```

<a id="sym-807354"></a>

## FDisplayClusterDetailsDataModel::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 101 · prototype

```
void FDisplayClusterDetailsDataModel::GetDrawerState(FDisplayClusterDetailsDrawerState & OutDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807336)

Комментарий исходника

```
Adds the state of the data model to the specified drawer state
```

<a id="sym-807355"></a>

## FDisplayClusterDetailsDataModel::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 104 · prototype

```
void FDisplayClusterDetailsDataModel::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807337)

Комментарий исходника

```
Sets the state of the data model from the specified drawer state
```

<a id="sym-807356"></a>

## FDisplayClusterDetailsDataModel::OnDataModelGenerated

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 107 · function

```
FOnDataModelGenerated & FDisplayClusterDetailsDataModel::OnDataModelGenerated()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnDataModelGeneratedDelegate
```

<a id="sym-807357"></a>

## FDisplayClusterDetailsDataModel::InitializeDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 111 · prototype

```
void FDisplayClusterDetailsDataModel::InitializeDataModelGenerator(UClass * InClass)
```

[Разбор связанной реализации](symbols-0808.md#sym-807338)

Комментарий исходника

```
Initializes any needed data model generators for the specified class
```

<a id="sym-807358"></a>

## FDisplayClusterDetailsDataModel::GetDataModelGenerator

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 114 · prototype

```
TSharedPtr<IDisplayClusterDetailsDataModelGenerator> FDisplayClusterDetailsDataModel::GetDataModelGenerator(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807339)

Комментарий исходника

```
Attempts to find an instance of a data model generator that can be used for the specified class
```

<a id="sym-807359"></a>

## FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsDataModel.h, строка 117 · prototype

```
void FDisplayClusterDetailsDataModel::OnPropertyRowGeneratorRefreshed()
```

[Разбор связанной реализации](symbols-0808.md#sym-807340)

Комментарий исходника

```
Callback that is raised when the property row generator the data model is generated from has been refreshed
```

<a id="sym-807360"></a>

## FDisplayClusterDetailsModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.cpp, строка 18 · function

```
void FDisplayClusterDetailsModule::StartupModule()
```

AST · строки 18–29

```
20 Записывает в DetailsDrawerSingleton значение MakeUnique<FDisplayClusterDetailsDrawerSingleton>()
22 Вызывает FDisplayClusterDetailsDataModel::RegisterDetailsDataModelGenerator<ADisplayClusterRootActor>( FGetDetailsDataModelGenerator::CreateStatic(&FDisplayClusterDetailsGenerator_RootActor::MakeInstance))
25 Вызывает FDisplayClusterDetailsDataModel::RegisterDetailsDataModelGenerator<UDisplayClusterICVFXCameraComponent>( FGetDetailsDataModelGenerator::CreateStatic(&FDisplayClusterDetailsGenerator_ICVFXCamera::MakeInstance))
28 Вызывает FDisplayClusterDetailsCommands::Register()
```

<a id="sym-807361"></a>

## FDisplayClusterDetailsModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.cpp, строка 31 · function

```
void FDisplayClusterDetailsModule::ShutdownModule()
```

Передаёт управление DetailsDrawerSingleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает DetailsDrawerSingleton.Reset()
```

<a id="sym-807362"></a>

## FDisplayClusterDetailsModule::GetDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.cpp, строка 36 · function

```
IDisplayClusterDetailsDrawerSingleton & FDisplayClusterDetailsModule::GetDetailsDrawerSingleton() const
```

Границы Ctags · строки 36–39

```
38 Возвращает *DetailsDrawerSingleton.Get()
```

<a id="sym-807363"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterDetailsModule,DisplayClusterDetails)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-807364"></a>

## FDisplayClusterDetailsModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.h, строка 16 · prototype

```
void FDisplayClusterDetailsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807360)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-807365"></a>

## FDisplayClusterDetailsModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.h, строка 17 · prototype

```
void FDisplayClusterDetailsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807361)

<a id="sym-807366"></a>

## FDisplayClusterDetailsModule::GetDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsModule.h, строка 21 · prototype

```
IDisplayClusterDetailsDrawerSingleton & FDisplayClusterDetailsModule::GetDetailsDrawerSingleton() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807362)

Комментарий исходника

```
~ IDisplayClusterDetails interface
```

<a id="sym-807367"></a>

## FDisplayClusterDetailsStyle::FDisplayClusterDetailsStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsStyle.h, строка 18 · function

```
FDisplayClusterDetailsStyle::FDisplayClusterDetailsStyle()
```

AST · строки 18–32

```
19 Инициализирует — : FSlateStyleSet("DisplayClusterDetailsStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
26 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/nDisplay/Content/Icons/"))
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
29 Вызывает Set("DisplayClusterDetails.Icon", new IMAGE_BRUSH_SVG("Components/nDisplayCamera", Icon16x16))
31 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-807368"></a>

## FDisplayClusterDetailsStyle::~FDisplayClusterDetailsStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsStyle.h, строка 34 · function

```
FDisplayClusterDetailsStyle::~FDisplayClusterDetailsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-807369"></a>

## FDisplayClusterDetailsStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/DisplayClusterDetailsStyle.h, строка 39 · function

```
FDisplayClusterDetailsStyle & FDisplayClusterDetailsStyle::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FDisplayClusterDetailsStyle Inst;
42 Возвращает Inst
```

<a id="sym-807370"></a>

## FDisplayClusterDetailsDrawerSingleton::FDisplayClusterDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 31 · function

```
FDisplayClusterDetailsDrawerSingleton::FDisplayClusterDetailsDrawerSingleton()
```

AST · строки 31–45

```
33 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DetailsDrawerTab, FOnSpawnTab::CreateRaw(this, &FDisplayClusterDetailsDrawerSingleton::SpawnDetailsDrawerTab)) .SetIcon(FSlateIcon(FDisplayClusterDetailsStyle::Get().GetStyleSetName(), "DisplayClusterDetails.Icon")) .SetDisplayName(LOCTEXT("DisplayClusterDetailsDrawerTab_DisplayName", "In-Camera VFX")) .SetTooltipText(LOCTEXT("DisplayClusterDetailsDrawerTab_Tooltip", "Editing tools for in-camera VFX.")) .SetMenuType(ETabSpawnerMenuType::Hidden)
39 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().AddRaw(this, &FDisplayClusterDetailsDrawerSingleton::ExtendOperatorTabLayout)
40 Вызывает IDisplayClusterOperator::Get().OnRegisterStatusBarExtensions().AddRaw(this, &FDisplayClusterDetailsDrawerSingleton::ExtendOperatorStatusBar)
41 Вызывает IDisplayClusterOperator::Get().OnAppendOperatorPanelCommands().AddRaw(this, &FDisplayClusterDetailsDrawerSingleton::AppendOperatorPanelCommands)
43 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActiveRootActorChanged().AddRaw(this, &FDisplayClusterDetailsDrawerSingleton::OnActiveRootActorChanged)
44 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnDetailObjectsChanged().AddRaw(this, &FDisplayClusterDetailsDrawerSingleton::OnDetailObjectsChanged)
```

<a id="sym-807371"></a>

## FDisplayClusterDetailsDrawerSingleton::~FDisplayClusterDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 47 · function

```
FDisplayClusterDetailsDrawerSingleton::~FDisplayClusterDetailsDrawerSingleton()
```

AST · строки 47–59

```
49 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().RemoveAll(this)
50 Вызывает IDisplayClusterOperator::Get().OnRegisterStatusBarExtensions().RemoveAll(this)
51 Вызывает IDisplayClusterOperator::Get().OnAppendOperatorPanelCommands().RemoveAll(this)
52 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActiveRootActorChanged().RemoveAll(this)
53 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnDetailObjectsChanged().RemoveAll(this)
55 Если (FSlateApplication::IsInitialized())
57   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DetailsDrawerTab)
```

<a id="sym-807372"></a>

## FDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 61 · function

```
void FDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer()
```

AST · строки 61–75

```
63 Если (TSharedPtr<FTabManager> OperatorPanelTabManager = IDisplayClusterOperator::Get().GetOperatorViewModel()->GetTabManager())
65   Если (TSharedPtr<SDockTab> ExistingTab = OperatorPanelTabManager->FindExistingLiveTab(DetailsDrawerTab))
67     Вызывает IDisplayClusterOperator::Get().ForceDismissDrawers()
68     Вызывает ExistingTab->ActivateInParent(ETabActivationCause::SetDirectly)
70   Иначе
72     Вызывает OperatorPanelTabManager->TryInvokeTab(DetailsDrawerTab)
```

<a id="sym-807373"></a>

## FDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 77 · function

```
void FDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers(bool bPreserveDrawerState)
```

AST · строки 77–92

```
79 Если (DetailsDrawer.IsValid())
81   Вызывает DetailsDrawer.Pin()->Refresh(bPreserveDrawerState)
84 Если (TSharedPtr<FTabManager> OperatorPanelTabManager = IDisplayClusterOperator::Get().GetOperatorViewModel()->GetTabManager())
86   Если (TSharedPtr<SDockTab> ExistingTab = OperatorPanelTabManager->FindExistingLiveTab(DetailsDrawerTab))
88     Объявляет — TSharedRef<SDisplayClusterDetailsDrawer> DockedDrawer = StaticCastSharedRef<SDisplayClusterDetailsDrawer>(ExistingTab->GetContent());
89     Вызывает DockedDrawer->Refresh(bPreserveDrawerState)
```

<a id="sym-807374"></a>

## FDisplayClusterDetailsDrawerSingleton::CreateDrawerContent

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 94 · function

```
TSharedRef<SWidget> FDisplayClusterDetailsDrawerSingleton::CreateDrawerContent(bool bIsInDrawer,bool bCopyStateFromActiveDrawer)
```

AST · строки 94–129

```
96 Если (bIsInDrawer)
98   Объявляет — TSharedPtr<SDisplayClusterDetailsDrawer> Drawer = DetailsDrawer.IsValid() ? DetailsDrawer.Pin() : nullptr;
100   Если (!Drawer.IsValid())
102     Записывает в Drawer значение SNew(SDisplayClusterDetailsDrawer, true)
103     Записывает в DetailsDrawer значение Drawer
106   Если (PreviousDrawerState.IsSet())
108     Вызывает DetailsDrawer.Pin()->SetDrawerState(PreviousDrawerState.GetValue())
109     Вызывает PreviousDrawerState.Reset()
111   Иначе
113     Вызывает DetailsDrawer.Pin()->SetDrawerStateToDefault()
116   Возвращает Drawer.ToSharedRef()
118 Иначе
120   Объявляет — TSharedRef<SDisplayClusterDetailsDrawer> NewDrawer = SNew(SDisplayClusterDetailsDrawer, false);
122   Если (bCopyStateFromActiveDrawer && DetailsDrawer.IsValid())
124     Вызывает NewDrawer->SetDrawerState(DetailsDrawer.Pin()->GetDrawerState())
127   Возвращает NewDrawer
```

<a id="sym-807375"></a>

## FDisplayClusterDetailsDrawerSingleton::SpawnDetailsDrawerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 131 · function

```
TSharedRef<SDockTab> FDisplayClusterDetailsDrawerSingleton::SpawnDetailsDrawerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 131–139

```
133 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
136 Вызывает MajorTab->SetContent(CreateDrawerContent(false, true))
138 Возвращает MajorTab
```

<a id="sym-807376"></a>

## FDisplayClusterDetailsDrawerSingleton::ExtendOperatorTabLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 141 · function

```
void FDisplayClusterDetailsDrawerSingleton::ExtendOperatorTabLayout(FLayoutExtender & InExtender)
```

AST · строки 141–145

```
143 Объявляет — FTabManager::FTab NewTab(FTabId(DetailsDrawerTab, ETabIdFlags::SaveLayout), ETabState::ClosedTab);
144 Вызывает InExtender.ExtendStack(IDisplayClusterOperator::Get().GetAuxilliaryOperatorExtensionId(), ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-807377"></a>

## FDisplayClusterDetailsDrawerSingleton::ExtendOperatorStatusBar

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 147 · function

```
void FDisplayClusterDetailsDrawerSingleton::ExtendOperatorStatusBar(FDisplayClusterOperatorStatusBarExtender & StatusBarExtender)
```

AST · строки 147–157

```
149 Объявляет — FWidgetDrawerConfig DetailsDrawerConfig(DetailsDrawerId);
151 Вызывает DetailsDrawerConfig.GetDrawerContentDelegate.BindRaw(this, &FDisplayClusterDetailsDrawerSingleton::CreateDrawerContent, true, false)
152 Вызывает DetailsDrawerConfig.OnDrawerDismissedDelegate.BindRaw(this, &FDisplayClusterDetailsDrawerSingleton::SaveDrawerState)
153 Записывает в DetailsDrawerConfig.ButtonText значение LOCTEXT("DisplayClusterDetailsDrawer_ButtonText", "In-Camera VFX")
154 Записывает в DetailsDrawerConfig.Icon значение FDisplayClusterDetailsStyle::Get().GetBrush("DisplayClusterDetails.Icon")
156 Вызывает StatusBarExtender.AddWidgetDrawer(DetailsDrawerConfig)
```

<a id="sym-807378"></a>

## FDisplayClusterDetailsDrawerSingleton::AppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 159 · function

```
void FDisplayClusterDetailsDrawerSingleton::AppendOperatorPanelCommands(TSharedRef<FUICommandList> OperatorPanelCommandList)
```

AST · строки 159–165

```
161 Вызывает OperatorPanelCommandList->MapAction( FDisplayClusterDetailsCommands::Get().OpenDetailsDrawer, FExecuteAction::CreateRaw(this, &FDisplayClusterDetailsDrawerSingleton::OpenDetailsDrawer) )
```

<a id="sym-807379"></a>

## FDisplayClusterDetailsDrawerSingleton::OpenDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 167 · function

```
void FDisplayClusterDetailsDrawerSingleton::OpenDetailsDrawer()
```

AST · строки 167–170

```
169 Вызывает IDisplayClusterOperator::Get().ToggleDrawer(DetailsDrawerId)
```

<a id="sym-807380"></a>

## FDisplayClusterDetailsDrawerSingleton::SaveDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 172 · function

```
void FDisplayClusterDetailsDrawerSingleton::SaveDrawerState(const TSharedPtr<SWidget> & DrawerContent)
```

AST · строки 172–182

```
174 Если (DetailsDrawer.IsValid())
176   Записывает в PreviousDrawerState значение DetailsDrawer.Pin()->GetDrawerState()
178 Иначе
180   Вызывает PreviousDrawerState.Reset()
```

<a id="sym-807381"></a>

## FDisplayClusterDetailsDrawerSingleton::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 184 · function

```
void FDisplayClusterDetailsDrawerSingleton::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

Передаёт управление PreviousDrawerState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–188

```
187 Вызывает PreviousDrawerState.Reset()
```

<a id="sym-807382"></a>

## FDisplayClusterDetailsDrawerSingleton::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.cpp, строка 190 · function

```
void FDisplayClusterDetailsDrawerSingleton::OnDetailObjectsChanged(const TArray<UObject * > & NewObjects)
```

Передаёт управление PreviousDrawerState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–194

```
193 Вызывает PreviousDrawerState.Reset()
```

<a id="sym-807383"></a>

## FDisplayClusterDetailsDrawerSingleton::FDisplayClusterDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 27 · prototype

```
FDisplayClusterDetailsDrawerSingleton::FDisplayClusterDetailsDrawerSingleton()
```

[Разбор связанной реализации](symbols-0808.md#sym-807370)

<a id="sym-807384"></a>

## FDisplayClusterDetailsDrawerSingleton::~FDisplayClusterDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 28 · prototype

```
FDisplayClusterDetailsDrawerSingleton::~FDisplayClusterDetailsDrawerSingleton()
```

[Разбор связанной реализации](symbols-0808.md#sym-807371)

<a id="sym-807385"></a>

## FDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 31 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer()
```

[Разбор связанной реализации](symbols-0808.md#sym-807372)

Комментарий исходника

```
Docks the details drawer in the nDisplay operator window
```

<a id="sym-807386"></a>

## FDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 34 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers(bool bPreserveDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807373)

Комментарий исходника

```
Refreshes the UI of any open details drawers
```

<a id="sym-807387"></a>

## FDisplayClusterDetailsDrawerSingleton::CreateDrawerContent

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 38 · prototype

```
TSharedRef<SWidget> FDisplayClusterDetailsDrawerSingleton::CreateDrawerContent(bool bIsInDrawer,bool bCopyStateFromActiveDrawer)
```

[Разбор связанной реализации](symbols-0808.md#sym-807374)

Комментарий исходника

```
Creates a new drawer widget to place in a drawer or in a tab
```

<a id="sym-807388"></a>

## FDisplayClusterDetailsDrawerSingleton::SpawnDetailsDrawerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 41 · prototype

```
TSharedRef<SDockTab> FDisplayClusterDetailsDrawerSingleton::SpawnDetailsDrawerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0808.md#sym-807375)

Комментарий исходника

```
Tab spawn delegate handler used to create the drawer tab when the drawer is docked in the operator panel
```

<a id="sym-807389"></a>

## FDisplayClusterDetailsDrawerSingleton::ExtendOperatorTabLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 44 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::ExtendOperatorTabLayout(FLayoutExtender & InExtender)
```

[Разбор связанной реализации](symbols-0808.md#sym-807376)

Комментарий исходника

```
Tab extender delegate callback that registers the tab spawner with the operator panel's tab manager
```

<a id="sym-807390"></a>

## FDisplayClusterDetailsDrawerSingleton::ExtendOperatorStatusBar

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 47 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::ExtendOperatorStatusBar(FDisplayClusterOperatorStatusBarExtender & StatusBarExtender)
```

[Разбор связанной реализации](symbols-0808.md#sym-807377)

Комментарий исходника

```
Status bar extender delegate callback that registers the drawer spawner with the operator panel's status bar
```

<a id="sym-807391"></a>

## FDisplayClusterDetailsDrawerSingleton::AppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 50 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::AppendOperatorPanelCommands(TSharedRef<FUICommandList> OperatorPanelCommandList)
```

[Разбор связанной реализации](symbols-0808.md#sym-807378)

Комментарий исходника

```
Delegate callback that appends the operator panel command list to add details drawer commands
```

<a id="sym-807392"></a>

## FDisplayClusterDetailsDrawerSingleton::OpenDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 53 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::OpenDetailsDrawer()
```

[Разбор связанной реализации](symbols-0808.md#sym-807379)

Комментарий исходника

```
Opens the details drawer
```

<a id="sym-807393"></a>

## FDisplayClusterDetailsDrawerSingleton::SaveDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 56 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::SaveDrawerState(const TSharedPtr<SWidget> & DrawerContent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807380)

Комментарий исходника

```
Delegate callback when the drawer is closed to save the drawer state
```

<a id="sym-807394"></a>

## FDisplayClusterDetailsDrawerSingleton::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 59 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807381)

Комментарий исходника

```
Delegate callback that is raised when the active root actor of the operator panel has changed
```

<a id="sym-807395"></a>

## FDisplayClusterDetailsDrawerSingleton::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/DisplayClusterDetailsDrawerSingleton.h, строка 62 · prototype

```
void FDisplayClusterDetailsDrawerSingleton::OnDetailObjectsChanged(const TArray<UObject * > & NewObjects)
```

[Разбор связанной реализации](symbols-0808.md#sym-807382)

Комментарий исходника

```
Delegate callback that is raised when the list of objects displayed in the operator panel's details panel has changed
```

<a id="sym-807396"></a>

## SDisplayClusterDetailsDrawer::~SDisplayClusterDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 43 · function

```
SDisplayClusterDetailsDrawer::~SDisplayClusterDetailsDrawer()
```

AST · строки 43–66

```
45 Записывает в OperatorViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
46 Вызывает OperatorViewModel->OnActiveRootActorChanged().RemoveAll(this)
48 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
49 Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
50 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
52 Вызывает GEditor->UnregisterForUndo(this)
54 Перебор — for (const FDisplayClusterDetailsListItemRef& DetailsItem : ObjectItemList)
56   Если (DetailsItem->Component.IsValid())
58     Вызывает UnbindBlueprintCompiledDelegate(DetailsItem->Component->GetClass())
61   Если (DetailsItem->Actor.IsValid())
63     Вызывает UnbindBlueprintCompiledDelegate(DetailsItem->Actor->GetClass())
```

<a id="sym-807397"></a>

## SDisplayClusterDetailsDrawer::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 68 · function

```
void SDisplayClusterDetailsDrawer::Construct(const FArguments & InArgs,bool bInIsInDrawer)
```

AST · строки 68–186

```
70 Записывает в DetailsDataModel значение MakeShared<FDisplayClusterDetailsDataModel>()
71 Вызывает DetailsDataModel->OnDataModelGenerated().AddSP(this, &SDisplayClusterDetailsDrawer::OnDetailsDataModelGenerated)
73 Записывает в bIsInDrawer значение bInIsInDrawer
74 Записывает в OperatorViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
75 Вызывает OperatorViewModel->OnActiveRootActorChanged().AddSP(this, &SDisplayClusterDetailsDrawer::OnActiveRootActorChanged)
77 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SDisplayClusterDetailsDrawer::OnObjectsReplaced)
78 Вызывает GEngine->OnLevelActorAdded().AddSP(this, &SDisplayClusterDetailsDrawer::OnLevelActorAdded)
79 Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SDisplayClusterDetailsDrawer::OnLevelActorDeleted)
81 Вызывает GEditor->RegisterForUndo(this)
83 Вызывает RefreshObjectList()
85 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f, 0.0f)) [ // Splitter to divide the object list and the color panel SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) +SSplitter::Slot() .Value(0.12f) [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0.0f)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 2.0f)) .InitiallyCollapsed(false) .AllowAnimatedTransition(false) .Visibility_Lambda([this]() { return ObjectItemList.Num() ? EVisibility::Visible : EVisibility::Collapsed; }) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DisplayClusterDetailsObjectListLabel", "Objects")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ] .BodyContent() [ SAssignNew(ObjectListView, SDisplayClusterDetailsObjectList) .DetailsItemsSource(&ObjectItemList) .OnSelectionChanged(this, &SDisplayClusterDetailsDrawer::OnListSelectionChanged) ] ] ] ] ] +SSplitter::Slot() .Value(0.88f) [ SNew(SVerticalBox) // Toolbar slot for the main drawer toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(bIsInDrawer ? FStyleDefaults::GetNoBrush() : FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SBox) .HeightOverride(28.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateDockInLayoutButton() ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] // Slot for the details views +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(2.0f, 2.0f, 2.0f, 0.0f)) [ SAssignNew(DetailsPanel, SDisplayClusterDetailsPanel) .DetailsDataModelSource(DetailsDataModel) ] ] ] ] ]
```

<a id="sym-807398"></a>

## SDisplayClusterDetailsDrawer::Construct::__anon3682872e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 117 · function

```
SDisplayClusterDetailsDrawer::Construct::__anon3682872e0102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает ObjectItemList.Num() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-807399"></a>

## SDisplayClusterDetailsDrawer::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 188 · function

```
void SDisplayClusterDetailsDrawer::Refresh(bool bPreserveDrawerState)
```

AST · строки 188–209

```
190 Объявляет — FDisplayClusterDetailsDrawerState DrawerState = GetDrawerState();
192 Вызывает DetailsDataModel->Reset()
194 Вызывает RefreshObjectList()
196 Если (DetailsPanel.IsValid())
198   Вызывает DetailsPanel->Refresh()
201 Если (bPreserveDrawerState)
203   Вызывает SetDrawerState(DrawerState)
205 Иначе
207   Вызывает SetDrawerStateToDefault()
```

<a id="sym-807400"></a>

## SDisplayClusterDetailsDrawer::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 211 · function

```
void SDisplayClusterDetailsDrawer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 211–222

```
213 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
215 Если (bRefreshOnNextTick)
217   Объявляет — const bool bPreserveDrawerState = true;
218   Вызывает Refresh(bPreserveDrawerState)
220   Записывает в bRefreshOnNextTick значение false
```

<a id="sym-807401"></a>

## SDisplayClusterDetailsDrawer::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 224 · function

```
void SDisplayClusterDetailsDrawer::PostUndo(bool bSuccess)
```

AST · строки 224–231

```
226 Если (bSuccess)
228   Объявляет — const bool bPreserveDrawerState = true;
229   Вызывает Refresh(bPreserveDrawerState)
```

<a id="sym-807402"></a>

## SDisplayClusterDetailsDrawer::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 233 · function

```
void SDisplayClusterDetailsDrawer::PostRedo(bool bSuccess)
```

AST · строки 233–240

```
235 Если (bSuccess)
237   Объявляет — const bool bPreserveDrawerState = true;
238   Вызывает Refresh(bPreserveDrawerState)
```

<a id="sym-807403"></a>

## SDisplayClusterDetailsDrawer::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 242 · function

```
FDisplayClusterDetailsDrawerState SDisplayClusterDetailsDrawer::GetDrawerState() const
```

AST · строки 242–274

```
244 Объявляет — FDisplayClusterDetailsDrawerState DrawerState;
246 Вызывает DetailsDataModel->GetDrawerState(DrawerState)
248 Если (DetailsPanel.IsValid())
250   Вызывает DetailsPanel->GetDrawerState(DrawerState)
253 Если (ObjectListView.IsValid())
255   Объявляет — TArray<FDisplayClusterDetailsListItemRef> SelectedItems = ObjectListView->GetSelectedItems();
257   Перебор — for (const FDisplayClusterDetailsListItemRef& SelectedItem : SelectedItems)
259     Если (SelectedItem.IsValid())
261       Если (SelectedItem->Component.IsValid())
263         Вызывает DrawerState.SelectedObjects.Add(SelectedItem->Component)
265       Иначе
265         Если (SelectedItem->Actor.IsValid())
267           Вызывает DrawerState.SelectedObjects.Add(SelectedItem->Actor)
273 Возвращает DrawerState
```

<a id="sym-807404"></a>

## SDisplayClusterDetailsDrawer::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 276 · function

```
void SDisplayClusterDetailsDrawer::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

AST · строки 276–304

```
278 Объявляет — TArray<FDisplayClusterDetailsListItemRef> ItemsToSelect;
280 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : InDrawerState.SelectedObjects)
282   Если (SelectedObject.IsValid())
284     Объявляет — auto FindDetailsItem = [&SelectedObject](const FDisplayClusterDetailsListItemRef& DetailsItem) { return DetailsItem->Actor == SelectedObject || DetailsItem->Component == SelectedObject; };
289     Если (FDisplayClusterDetailsListItemRef* FoundItem = ObjectItemList.FindByPredicate(FindDetailsItem))
291       Вызывает ItemsToSelect.Add(*FoundItem)
292       Выходит из ближайшего цикла или switch — break;
297 Вызывает ObjectListView->SetSelectedItems(ItemsToSelect)
298 Вызывает DetailsDataModel->SetDrawerState(InDrawerState)
300 Если (DetailsPanel.IsValid())
302   Вызывает DetailsPanel->SetDrawerState(InDrawerState)
```

<a id="sym-807405"></a>

## SDisplayClusterDetailsDrawer::SetDrawerState::__anon3682872e0202

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 285 · function

```
SDisplayClusterDetailsDrawer::SetDrawerState::__anon3682872e0202(const FDisplayClusterDetailsListItemRef& DetailsItem)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&SelectedObject]
286 Возвращает DetailsItem->Actor == SelectedObject || DetailsItem->Component == SelectedObject
```

<a id="sym-807406"></a>

## SDisplayClusterDetailsDrawer::SetDrawerStateToDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 306 · function

```
void SDisplayClusterDetailsDrawer::SetDrawerStateToDefault()
```

AST · строки 306–318

```
308 Перебор — for (FDisplayClusterDetailsListItemRef& ListItem : ObjectItemList)
310   Если (ListItem.IsValid() && ListItem->Actor.IsValid() && ListItem->Actor->IsA<ADisplayClusterRootActor>())
313     Вызывает ObjectListView->SetSelectedItems({ ListItem })
314     Вызывает SetDetailsDataModelObjects({ ListItem->Actor.Get() })
315     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-807407"></a>

## SDisplayClusterDetailsDrawer::CreateDockInLayoutButton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 320 · function

```
TSharedRef<SWidget> SDisplayClusterDetailsDrawer::CreateDockInLayoutButton()
```

AST · строки 320–353

```
322 Если (bIsInDrawer)
324   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayout_Tooltip", "Docks this panel in the current operator window, copying all settings from the drawer.\nThe drawer will still be usable.")) .OnClicked(this, &SDisplayClusterDetailsDrawer::DockInLayout) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DockInLayout", "Dock in Layout")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
352 Возвращает SNullWidget::NullWidget
```

<a id="sym-807408"></a>

## SDisplayClusterDetailsDrawer::BindBlueprintCompiledDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 355 · function

```
void SDisplayClusterDetailsDrawer::BindBlueprintCompiledDelegate(const UClass * Class)
```

AST · строки 355–364

```
357 Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(Class))
359   Если (!Blueprint->OnCompiled().IsBoundToObject(this))
361     Вызывает Blueprint->OnCompiled().AddSP(this, &SDisplayClusterDetailsDrawer::OnBlueprintCompiled)
```

<a id="sym-807409"></a>

## SDisplayClusterDetailsDrawer::UnbindBlueprintCompiledDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 366 · function

```
void SDisplayClusterDetailsDrawer::UnbindBlueprintCompiledDelegate(const UClass * Class)
```

AST · строки 366–372

```
368 Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(Class))
370   Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-807410"></a>

## SDisplayClusterDetailsDrawer::RefreshObjectList

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 374 · function

```
void SDisplayClusterDetailsDrawer::RefreshObjectList()
```

AST · строки 374–430

```
376 Перебор — for (const FDisplayClusterDetailsListItemRef& Item : ObjectItemList)
378   Если (Item->Component.IsValid())
380     Вызывает UnbindBlueprintCompiledDelegate(Item->Component->GetClass())
383   Если (Item->Actor.IsValid())
385     Вызывает UnbindBlueprintCompiledDelegate(Item->Actor->GetClass())
389 Вызывает ObjectItemList.Empty()
391 Если (ADisplayClusterRootActor* RootActor = OperatorViewModel->GetRootActor())
393   Вызывает BindBlueprintCompiledDelegate(RootActor->GetClass())
395   Объявляет — FDisplayClusterDetailsListItemRef RootActorListItemRef = MakeShared<FDisplayClusterDetailsListItem>(RootActor);
396   Вызывает ObjectItemList.Add(RootActorListItemRef)
398   Объявляет — auto AlphabeticalSort = [](const FDisplayClusterDetailsListItemRef& A, const FDisplayClusterDetailsListItemRef& B) { if (A.IsValid() && B.IsValid()) { return *A < *B; } else { return false; } };
412   Объявляет — TArray<FDisplayClusterDetailsListItemRef> SortedICVFXCameras;
413   Вызывает RootActor->ForEachComponent<UDisplayClusterICVFXCameraComponent>(false, [this, RootActor, &SortedICVFXCameras](UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent) { BindBlueprintCompiledDelegate(ICVFXCameraComponent->GetClass()); FDisplayClusterDetailsListItemRef ICVFXCameraListItemRef = MakeShared<FDisplayClusterDetailsListItem>(RootActor, ICVFXCameraComponent); SortedICVFXCameras.Add(ICVFXCameraListItemRef); })
421   Вызывает SortedICVFXCameras.Sort(AlphabeticalSort)
422   Вызывает ObjectItemList.Append(SortedICVFXCameras)
426 Если (ObjectListView.IsValid())
428   Вызывает ObjectListView->RefreshList()
```

<a id="sym-807411"></a>

## SDisplayClusterDetailsDrawer::RefreshObjectList::__anon3682872e0302

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 399 · function

```
SDisplayClusterDetailsDrawer::RefreshObjectList::__anon3682872e0302(const FDisplayClusterDetailsListItemRef& A, const FDisplayClusterDetailsListItemRef& B)
```

Лямбда AST · строки 399–408

```
398 Захват лямбды — []
400 Если (A.IsValid() && B.IsValid())
402   Возвращает *A < *B
404 Иначе
406   Возвращает false
```

<a id="sym-807412"></a>

## SDisplayClusterDetailsDrawer::RefreshObjectList::__anon3682872e0402

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 414 · function

```
SDisplayClusterDetailsDrawer::RefreshObjectList::__anon3682872e0402(UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent)
```

Лямбда AST · строки 414–419

```
413 Захват лямбды — [this, RootActor, &SortedICVFXCameras]
415 Вызывает BindBlueprintCompiledDelegate(ICVFXCameraComponent->GetClass())
417 Объявляет — FDisplayClusterDetailsListItemRef ICVFXCameraListItemRef = MakeShared<FDisplayClusterDetailsListItem>(RootActor, ICVFXCameraComponent);
418 Вызывает SortedICVFXCameras.Add(ICVFXCameraListItemRef)
```

<a id="sym-807413"></a>

## SDisplayClusterDetailsDrawer::SetDetailsDataModelObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 432 · function

```
void SDisplayClusterDetailsDrawer::SetDetailsDataModelObjects(const TArray<UObject * > & Objects)
```

Передаёт управление DetailsDataModel->SetObjects с аргументами Objects. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает DetailsDataModel->SetObjects(Objects)
```

<a id="sym-807414"></a>

## SDisplayClusterDetailsDrawer::OnObjectsReplaced

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 437 · function

```
void SDisplayClusterDetailsDrawer::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 437–488

```
439 Объявляет — bool bNeedsFullRefresh = false;
440 Объявляет — bool bNeedsListRefresh = false;
442 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailsDataModel->GetObjects();
444 Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
446   Если (Pair.Key && Pair.Value)
448     Объявляет — FDisplayClusterDetailsListItemRef* FoundDetailsItemPtr = nullptr;
452     Записывает в FoundDetailsItemPtr значение ObjectItemList.FindByPredicate([&Pair](const FDisplayClusterDetailsListItemRef& DetailsItem) { return DetailsItem->Actor.GetEvenIfUnreachable() == Pair.Key || DetailsItem->Component.GetEvenIfUnreachable() == Pair.Key; })
457     Если (FoundDetailsItemPtr)
459       Объявляет — FDisplayClusterDetailsListItemRef FoundDetailsItem = *FoundDetailsItemPtr;
460       Если (FoundDetailsItem->Actor.GetEvenIfUnreachable() == Pair.Key)
462         Записывает в FoundDetailsItem->Actor значение Cast<AActor>(Pair.Value)
464       Иначе
464         Если (FoundDetailsItem->Component.GetEvenIfUnreachable() == Pair.Key)
466           Записывает в FoundDetailsItem->Component значение Cast<UActorComponent>(Pair.Value)
469       Записывает в bNeedsListRefresh значение true
472     Если (SelectedObjects.Contains(Pair.Key))
474       Записывает в bNeedsFullRefresh значение true
479 Если (bNeedsFullRefresh)
482   Записывает в bRefreshOnNextTick значение true
484 Иначе
484   Если (bNeedsListRefresh && ObjectListView)
486     Вызывает ObjectListView->RefreshList()
```

<a id="sym-807415"></a>

## SDisplayClusterDetailsDrawer::OnObjectsReplaced::__anon3682872e0502

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 453 · function

```
SDisplayClusterDetailsDrawer::OnObjectsReplaced::__anon3682872e0502(const FDisplayClusterDetailsListItemRef& DetailsItem)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [&Pair]
454 Возвращает DetailsItem->Actor.GetEvenIfUnreachable() == Pair.Key || DetailsItem->Component.GetEvenIfUnreachable() == Pair.Key
```

<a id="sym-807416"></a>

## SDisplayClusterDetailsDrawer::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 490 · function

```
void SDisplayClusterDetailsDrawer::OnLevelActorAdded(AActor * Actor)
```

AST · строки 490–507

```
493 Если (OperatorViewModel->HasRootActor())
495   Если (UWorld* World = OperatorViewModel->GetRootActor()->GetWorld())
497     Если (World == Actor->GetWorld())
499       Если (Actor->IsA<ADisplayClusterRootActor>() || Actor->IsA<APostProcessVolume>() || Actor->IsA<AColorCorrectRegion>())
502         Записывает в bRefreshOnNextTick значение true
```

<a id="sym-807417"></a>

## SDisplayClusterDetailsDrawer::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 509 · function

```
void SDisplayClusterDetailsDrawer::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 509–521

```
511 Объявляет — auto ContainsActorRef = [Actor](const FDisplayClusterDetailsListItemRef& DetailsItem) { return DetailsItem->Actor.GetEvenIfUnreachable() == Actor; };
516 Если (ObjectItemList.ContainsByPredicate(ContainsActorRef))
519   Записывает в bRefreshOnNextTick значение true
```

<a id="sym-807418"></a>

## SDisplayClusterDetailsDrawer::OnLevelActorDeleted::__anon3682872e0602

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 512 · function

```
SDisplayClusterDetailsDrawer::OnLevelActorDeleted::__anon3682872e0602(const FDisplayClusterDetailsListItemRef& DetailsItem)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [Actor]
513 Возвращает DetailsItem->Actor.GetEvenIfUnreachable() == Actor
```

<a id="sym-807419"></a>

## SDisplayClusterDetailsDrawer::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 523 · function

```
void SDisplayClusterDetailsDrawer::OnBlueprintCompiled(UBlueprint * Blueprint)
```

AST · строки 523–527

```
525 Объявляет — const bool bPreserveDrawerState = true;
526 Вызывает Refresh(bPreserveDrawerState)
```

<a id="sym-807420"></a>

## SDisplayClusterDetailsDrawer::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 529 · function

```
void SDisplayClusterDetailsDrawer::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

AST · строки 529–533

```
531 Объявляет — const bool bPreserveDrawerState = false;
532 Вызывает Refresh(bPreserveDrawerState)
```

<a id="sym-807421"></a>

## SDisplayClusterDetailsDrawer::OnDetailsDataModelGenerated

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 535 · function

```
void SDisplayClusterDetailsDrawer::OnDetailsDataModelGenerated()
```

AST · строки 535–541

```
537 Если (DetailsPanel.IsValid())
539   Вызывает DetailsPanel->Refresh()
```

<a id="sym-807422"></a>

## SDisplayClusterDetailsDrawer::OnListSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 543 · function

```
void SDisplayClusterDetailsDrawer::OnListSelectionChanged(TSharedRef<SDisplayClusterDetailsObjectList> SourceList,FDisplayClusterDetailsListItemRef SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 543–563

```
545 Если (SelectInfo != ESelectInfo::Direct)
547   Объявляет — TArray<FDisplayClusterDetailsListItemRef> SelectedObjects = SourceList->GetSelectedItems();
548   Объявляет — TArray<UObject*> ObjectsToColorGrade;
549   Перебор — for (const FDisplayClusterDetailsListItemRef& SelectedObject : SelectedObjects)
551     Если (SelectedObject->Component.IsValid())
553       Вызывает ObjectsToColorGrade.Add(SelectedObject->Component.Get())
555     Иначе
555       Если (SelectedObject->Actor.IsValid())
557         Вызывает ObjectsToColorGrade.Add(SelectedObject->Actor.Get())
561   Вызывает SetDetailsDataModelObjects(ObjectsToColorGrade)
```

<a id="sym-807423"></a>

## SDisplayClusterDetailsDrawer::DockInLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.cpp, строка 565 · function

```
FReply SDisplayClusterDetailsDrawer::DockInLayout()
```

AST · строки 565–569

```
567 Вызывает IDisplayClusterDetails::Get().GetDetailsDrawerSingleton().DockDetailsDrawer()
568 Возвращает FReply::Handled()
```

<a id="sym-807424"></a>

## SDisplayClusterDetailsDrawer::~SDisplayClusterDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 27 · prototype

```
SDisplayClusterDetailsDrawer::~SDisplayClusterDetailsDrawer()
```

[Разбор связанной реализации](symbols-0808.md#sym-807396)

<a id="sym-807425"></a>

## SDisplayClusterDetailsDrawer::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 29 · function

```
SDisplayClusterDetailsDrawer::SLATE_BEGIN_ARGS(SDisplayClusterDetailsDrawer)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-807426"></a>

## SDisplayClusterDetailsDrawer::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 31 · prototype

```
SDisplayClusterDetailsDrawer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-807427"></a>

## SDisplayClusterDetailsDrawer::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 36 · prototype

```
void SDisplayClusterDetailsDrawer::Refresh(bool bPreserveDrawerState=false)
```

[Разбор связанной реализации](symbols-0808.md#sym-807399)

Комментарий исходника

```
Refreshes the drawer's UI to match the current state of the level and active root actor, optionally preserving UI state
```

<a id="sym-807428"></a>

## SDisplayClusterDetailsDrawer::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 39 · prototype

```
void SDisplayClusterDetailsDrawer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0808.md#sym-807400)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-807429"></a>

## SDisplayClusterDetailsDrawer::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 43 · prototype

```
void SDisplayClusterDetailsDrawer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0808.md#sym-807401)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-807430"></a>

## SDisplayClusterDetailsDrawer::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 44 · prototype

```
void SDisplayClusterDetailsDrawer::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0808.md#sym-807402)

<a id="sym-807431"></a>

## SDisplayClusterDetailsDrawer::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 48 · prototype

```
FDisplayClusterDetailsDrawerState SDisplayClusterDetailsDrawer::GetDrawerState() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807403)

Комментарий исходника

```
Gets the state of the drawer UI
```

<a id="sym-807432"></a>

## SDisplayClusterDetailsDrawer::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 51 · prototype

```
void SDisplayClusterDetailsDrawer::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807404)

Комментарий исходника

```
Sets the state of the drawer UI
```

<a id="sym-807433"></a>

## SDisplayClusterDetailsDrawer::SetDrawerStateToDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 54 · prototype

```
void SDisplayClusterDetailsDrawer::SetDrawerStateToDefault()
```

[Разбор связанной реализации](symbols-0808.md#sym-807406)

Комментарий исходника

```
Sets the state of the drawer UI to its default value, which is to have the nDisplay stage actor selected
```

<a id="sym-807434"></a>

## SDisplayClusterDetailsDrawer::CreateDockInLayoutButton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 58 · prototype

```
TSharedRef<SWidget> SDisplayClusterDetailsDrawer::CreateDockInLayoutButton()
```

[Разбор связанной реализации](symbols-0808.md#sym-807407)

Комментарий исходника

```
Creates the button used to dock the drawer in the operator panel
```

<a id="sym-807435"></a>

## SDisplayClusterDetailsDrawer::BindBlueprintCompiledDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 61 · prototype

```
void SDisplayClusterDetailsDrawer::BindBlueprintCompiledDelegate(const UClass * Class)
```

[Разбор связанной реализации](symbols-0808.md#sym-807408)

Комментарий исходника

```
Binds a callback to the BlueprintCompiled delegate of the specified class
```

<a id="sym-807436"></a>

## SDisplayClusterDetailsDrawer::UnbindBlueprintCompiledDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 64 · prototype

```
void SDisplayClusterDetailsDrawer::UnbindBlueprintCompiledDelegate(const UClass * Class)
```

[Разбор связанной реализации](symbols-0808.md#sym-807409)

Комментарий исходника

```
Unbinds a callback to the BlueprintCompiled delegate of the specified class
```

<a id="sym-807437"></a>

## SDisplayClusterDetailsDrawer::RefreshObjectList

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 67 · prototype

```
void SDisplayClusterDetailsDrawer::RefreshObjectList()
```

[Разбор связанной реализации](symbols-0808.md#sym-807410)

Комментарий исходника

```
Refreshes the object list, filling it with the current editable objects from the root actor and world
```

<a id="sym-807438"></a>

## SDisplayClusterDetailsDrawer::SetDetailsDataModelObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 70 · prototype

```
void SDisplayClusterDetailsDrawer::SetDetailsDataModelObjects(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0808.md#sym-807413)

Комментарий исходника

```
Updates the details data model with the specified list of objects
```

<a id="sym-807439"></a>

## SDisplayClusterDetailsDrawer::OnObjectsReplaced

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 73 · prototype

```
void SDisplayClusterDetailsDrawer::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0808.md#sym-807414)

Комментарий исходника

```
Raised when the editor replaces any UObjects with new instantiations, usually when actors have been recompiled from blueprints
```

<a id="sym-807440"></a>

## SDisplayClusterDetailsDrawer::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 76 · prototype

```
void SDisplayClusterDetailsDrawer::OnLevelActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807416)

Комментарий исходника

```
Raised when an actor is added to the current level
```

<a id="sym-807441"></a>

## SDisplayClusterDetailsDrawer::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 79 · prototype

```
void SDisplayClusterDetailsDrawer::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807417)

Комментарий исходника

```
Raised when an actor has been deleted from the currnent level
```

<a id="sym-807442"></a>

## SDisplayClusterDetailsDrawer::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 82 · prototype

```
void SDisplayClusterDetailsDrawer::OnBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0808.md#sym-807419)

Комментарий исходника

```
Raised when the specified blueprint has been recompiled
```

<a id="sym-807443"></a>

## SDisplayClusterDetailsDrawer::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 85 · prototype

```
void SDisplayClusterDetailsDrawer::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807420)

Комментарий исходника

```
Raised when the user has changed the active root actor selected in the nDisplay operator panel
```

<a id="sym-807444"></a>

## SDisplayClusterDetailsDrawer::OnDetailsDataModelGenerated

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 88 · prototype

```
void SDisplayClusterDetailsDrawer::OnDetailsDataModelGenerated()
```

[Разбор связанной реализации](symbols-0808.md#sym-807421)

Комментарий исходника

```
Raised when the details data model has been generated
```

<a id="sym-807445"></a>

## SDisplayClusterDetailsDrawer::OnListSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 91 · prototype

```
void SDisplayClusterDetailsDrawer::OnListSelectionChanged(TSharedRef<SDisplayClusterDetailsObjectList> SourceList,FDisplayClusterDetailsListItemRef SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0808.md#sym-807422)

Комментарий исходника

```
Raised when the user has selected a new item in any of the drawer's list views
```

<a id="sym-807446"></a>

## SDisplayClusterDetailsDrawer::DockInLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/Drawer/SDisplayClusterDetailsDrawer.h, строка 94 · prototype

```
FReply SDisplayClusterDetailsDrawer::DockInLayout()
```

[Разбор связанной реализации](symbols-0808.md#sym-807423)

Комментарий исходника

```
Raised when the "Dock in Layout" button has been clicked
```

<a id="sym-807447"></a>

## FDisplayClusterDetailsListItem::operator <

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 16 · function

```
bool FDisplayClusterDetailsListItem::operator <(const FDisplayClusterDetailsListItem & Other) const
```

AST · строки 16–40

```
18 Объявляет — FString ThisName = TEXT("");
19 Объявляет — FString OtherName = TEXT("");
21 Если (Component.IsValid())
23   Записывает в ThisName значение Component->GetName()
25 Иначе
25   Если (Actor.IsValid())
27     Записывает в ThisName значение Actor->GetActorLabel()
30 Если (Other.Component.IsValid())
32   Записывает в OtherName значение Other.Component->GetName()
34 Иначе
34   Если (Other.Actor.IsValid())
36     Записывает в OtherName значение Other.Actor->GetActorLabel()
39 Возвращает ThisName < OtherName
```

<a id="sym-807448"></a>

## SDetailsListItemRow::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 51 · function

```
SDetailsListItemRow::SLATE_BEGIN_ARGS(SDetailsListItemRow)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-807449"></a>

## SDetailsListItemRow::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 52 · function

```
SDetailsListItemRow::SLATE_END_ARGS()
```

Границы Ctags · строки 52–62

```
56 Записывает в ListItem значение InListItem
58 Вызывает SMultiColumnTableRow<FDisplayClusterDetailsListItemRef>::Construct( SMultiColumnTableRow<FDisplayClusterDetailsListItemRef>::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) , InOwnerTable)
```

<a id="sym-807450"></a>

## SDetailsListItemRow::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 64 · function

```
TSharedRef<SWidget> SDetailsListItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 64–96

```
66 Если (ColumnName == DisplayClusterDetailsObjectListColumnNames::ItemLabel)
68   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6, 1)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SDetailsListItemRow::GetItemIcon) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SDetailsListItemRow::GetItemLabel) ]
95 Возвращает SNullWidget::NullWidget
```

<a id="sym-807451"></a>

## SDetailsListItemRow::GetItemLabel

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 99 · function

```
FText SDetailsListItemRow::GetItemLabel() const
```

AST · строки 99–116

```
101 Объявляет — FString ItemName = TEXT("");
103 Если (ListItem.IsValid())
105   Если (ListItem->Component.IsValid())
107     Записывает в ItemName значение ListItem->Component->GetName()
109   Иначе
109     Если (ListItem->Actor.IsValid())
111       Записывает в ItemName значение ListItem->Actor->GetActorLabel()
115 Возвращает FText::FromString(*ItemName)
```

<a id="sym-807452"></a>

## SDetailsListItemRow::GetItemIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 118 · function

```
const FSlateBrush * SDetailsListItemRow::GetItemIcon() const
```

AST · строки 118–133

```
120 Если (ListItem.IsValid())
122   Если (ListItem->Component.IsValid())
124     Возвращает FSlateIconFinder::FindIconBrushForClass(ListItem->Component->GetClass(), TEXT("SCS.Component"))
126   Иначе
126     Если (ListItem->Actor.IsValid())
128       Возвращает FClassIconFinder::FindIconForActor(ListItem->Actor)
132 Возвращает nullptr
```

<a id="sym-807453"></a>

## SDisplayClusterDetailsObjectList::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 139 · function

```
void SDisplayClusterDetailsObjectList::Construct(const FArguments & InArgs)
```

AST · строки 139–167

```
141 Записывает в OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
143 Вызывает RefreshList()
145 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ListView, SListView<FDisplayClusterDetailsListItemRef>) .ListItemsSource(InArgs._DetailsItemsSource) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SDisplayClusterDetailsObjectList::GenerateListItemRow) .OnSelectionChanged(this, &SDisplayClusterDetailsObjectList::OnSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(DisplayClusterDetailsObjectListColumnNames::ItemLabel) .FillWidth(1.0f) ) ] ]
```

<a id="sym-807454"></a>

## SDisplayClusterDetailsObjectList::RefreshList

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 169 · function

```
void SDisplayClusterDetailsObjectList::RefreshList()
```

AST · строки 169–175

```
171 Если (ListView.IsValid())
173   Вызывает ListView->RebuildList()
```

<a id="sym-807455"></a>

## SDisplayClusterDetailsObjectList::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 177 · function

```
TArray<FDisplayClusterDetailsListItemRef> SDisplayClusterDetailsObjectList::GetSelectedItems()
```

Возвращает результат ListView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает ListView->GetSelectedItems()
```

<a id="sym-807456"></a>

## SDisplayClusterDetailsObjectList::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 182 · function

```
void SDisplayClusterDetailsObjectList::SetSelectedItems(const TArray<FDisplayClusterDetailsListItemRef> & InSelectedItems)
```

AST · строки 182–186

```
184 Вызывает ListView->ClearSelection()
185 Вызывает ListView->SetItemSelection(InSelectedItems, true)
```

<a id="sym-807457"></a>

## SDisplayClusterDetailsObjectList::GenerateListItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 188 · function

```
TSharedRef<ITableRow> SDisplayClusterDetailsObjectList::GenerateListItemRow(FDisplayClusterDetailsListItemRef Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SDetailsListItemRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает SNew(SDetailsListItemRow, OwnerTable, Item)
```

<a id="sym-807458"></a>

## SDisplayClusterDetailsObjectList::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.cpp, строка 193 · function

```
void SDisplayClusterDetailsObjectList::OnSelectionChanged(FDisplayClusterDetailsListItemRef SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 193–196

```
195 Вызывает OnSelectionChangedDelegate.ExecuteIfBound(SharedThis<SDisplayClusterDetailsObjectList>(this), SelectedItem, SelectInfo)
```

<a id="sym-807459"></a>

## FDisplayClusterDetailsListItem::FDisplayClusterDetailsListItem

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 27 · function

```
FDisplayClusterDetailsListItem::FDisplayClusterDetailsListItem(AActor * InActor,UActorComponent * InComponent=nullptr)
```

AST · строки 27–30

```
28 Инициализирует — : Actor(InActor) , Component(InComponent)
30 Пустое тело функции.
```

<a id="sym-807460"></a>

## FDisplayClusterDetailsListItem::operator <

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 33 · prototype

```
bool FDisplayClusterDetailsListItem::operator <(const FDisplayClusterDetailsListItem & Other) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807447)

Комментарий исходника

```
Less than operator overload that compares list items alphabetically by their display names
```

<a id="sym-807461"></a>

## SDisplayClusterDetailsObjectList::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 42 · prototype

```
SDisplayClusterDetailsObjectList::DECLARE_DELEGATE_ThreeParams(FOnSelectionChanged,TSharedRef<SDisplayClusterDetailsObjectList>,FDisplayClusterDetailsListItemRef,ESelectInfo::Type)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TSharedRef<SDisplayClusterDetailsObjectList>,FDisplayClusterDetailsListItemRef,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-807462"></a>

## SDisplayClusterDetailsObjectList::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 45 · function

```
SDisplayClusterDetailsObjectList::SLATE_BEGIN_ARGS(SDisplayClusterDetailsObjectList)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-807463"></a>

## SDisplayClusterDetailsObjectList::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 46 · prototype

```
SDisplayClusterDetailsObjectList::SLATE_ARGUMENT(const TArray<FDisplayClusterDetailsListItemRef> *,DetailsItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-807464"></a>

## SDisplayClusterDetailsObjectList::RefreshList

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 53 · prototype

```
void SDisplayClusterDetailsObjectList::RefreshList()
```

[Разбор связанной реализации](symbols-0808.md#sym-807454)

Комментарий исходника

```
Refreshes the list, updating the UI to reflect the current state of the source items list
```

<a id="sym-807465"></a>

## SDisplayClusterDetailsObjectList::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 56 · prototype

```
TArray<FDisplayClusterDetailsListItemRef> SDisplayClusterDetailsObjectList::GetSelectedItems()
```

[Разбор связанной реализации](symbols-0808.md#sym-807455)

Комментарий исходника

```
Gets a list of currently selected items
```

<a id="sym-807466"></a>

## SDisplayClusterDetailsObjectList::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 59 · prototype

```
void SDisplayClusterDetailsObjectList::SetSelectedItems(const TArray<FDisplayClusterDetailsListItemRef> & InSelectedItems)
```

[Разбор связанной реализации](symbols-0808.md#sym-807456)

Комментарий исходника

```
Selects the specified list of items
```

<a id="sym-807467"></a>

## SDisplayClusterDetailsObjectList::GenerateListItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 63 · prototype

```
TSharedRef<ITableRow> SDisplayClusterDetailsObjectList::GenerateListItemRow(FDisplayClusterDetailsListItemRef Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0808.md#sym-807457)

Комментарий исходника

```
Generates the table row widget for the specified list item
```

<a id="sym-807468"></a>

## SDisplayClusterDetailsObjectList::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsObjectList.h, строка 66 · prototype

```
void SDisplayClusterDetailsObjectList::OnSelectionChanged(FDisplayClusterDetailsListItemRef SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0808.md#sym-807458)

Комментарий исходника

```
Raised when the internal list view's selection has changed
```

<a id="sym-807469"></a>

## SDetailsSectionView::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 23 · function

```
SDetailsSectionView::SLATE_BEGIN_ARGS(SDetailsSectionView)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-807470"></a>

## SDetailsSectionView::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 24 · function

```
SDetailsSectionView::SLATE_END_ARGS()
```

Границы Ctags · строки 24–48

```
28 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2, 4) [ SAssignNew(HeaderBox, SBox) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2, 0) [ SAssignNew(DetailView, SColorGradingDetailView) .PropertyRowGeneratorSource(PropertyRowGenerator) .OnFilterDetailTreeNode(this, &SDetailsSectionView::FilterDetailTreeNode) ] ]
```

<a id="sym-807471"></a>

## SDetailsSectionView::FillDetailsSection

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 51 · function

```
void SDetailsSectionView::FillDetailsSection(const TArray<TWeakObjectPtr<UObject>> & Objects,const FDisplayClusterDetailsDataModel::FDetailsSection & InDetailsSection)
```

AST · строки 51–67

```
53 Записывает в DetailsSection значение &InDetailsSection
56 Если (SelectedSubsectionIndex == INDEX_NONE && DetailsSection->Subsections.Num())
58   Записывает в SelectedSubsectionIndex значение 0
61 Вызывает HeaderBox->SetContent(CreateHeader())
63 Если (DetailView.IsValid())
65   Вызывает DetailView->Refresh()
```

<a id="sym-807472"></a>

## SDetailsSectionView::EmptyDetailsSection

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 70 · function

```
void SDetailsSectionView::EmptyDetailsSection()
```

AST · строки 70–84

```
72 Записывает в DetailsSection значение nullptr
73 Записывает в SelectedSubsectionIndex значение INDEX_NONE
75 Если (HeaderBox.IsValid())
77   Вызывает HeaderBox->SetContent(SNullWidget::NullWidget)
80 Если (DetailView.IsValid())
82   Вызывает DetailView->Refresh()
```

<a id="sym-807473"></a>

## SDetailsSectionView::GetSelectedSubsectionIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 87 · function

```
int32 SDetailsSectionView::GetSelectedSubsectionIndex() const
```

AST · строки 87–90

```
89 Возвращает SelectedSubsectionIndex
```

<a id="sym-807474"></a>

## SDetailsSectionView::SetSelectedSubsectionIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 93 · function

```
void SDetailsSectionView::SetSelectedSubsectionIndex(int32 InSubsectionIndex)
```

AST · строки 93–100

```
95 Если (DetailsSection)
97   Записывает в SelectedSubsectionIndex значение InSubsectionIndex
98   Вызывает DetailView->Refresh()
```

<a id="sym-807475"></a>

## SDetailsSectionView::CreateHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 103 · function

```
TSharedRef<SWidget> SDetailsSectionView::CreateHeader()
```

AST · строки 103–154

```
105 Если (DetailsSection)
108   Если (DetailsSection->DisplayName.IsEmpty() && !DetailsSection->EditConditionPropertyHandle.IsValid() && DetailsSection->Subsections.Num() == 0)
110     Возвращает SNullWidget::NullWidget
113   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
115   Если (DetailsSection->EditConditionPropertyHandle.IsValid() && DetailsSection->EditConditionPropertyHandle->IsValidHandle())
117     Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ DetailsSection->EditConditionPropertyHandle->CreatePropertyValueWidget(false) ]
126   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(6, 0, 0, 0) [ SNew(STextBlock) .Text(DetailsSection->DisplayName) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ]
136   Если (DetailsSection->Subsections.Num())
138     Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ CreateSubsectionToolBar() ]
146   Возвращает SNew(SBox) .HeightOverride(18) [ HorizontalBox ]
153 Возвращает SNullWidget::NullWidget
```

<a id="sym-807476"></a>

## SDetailsSectionView::CreateSubsectionToolBar

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 156 · function

```
TSharedRef<SWidget> SDetailsSectionView::CreateSubsectionToolBar()
```

AST · строки 156–184

```
158 Если (DetailsSection && DetailsSection->Subsections.Num())
160   Объявляет — TSharedRef<SHorizontalBox> ToolBarBox = SNew(SHorizontalBox);
162   Цикл — for (int32 Index = 0; Index < DetailsSection->Subsections.Num(); ++Index)
164     Операция — ToolBarBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked(this, &SDetailsSectionView::IsSubsectionSelected, Index) .OnCheckStateChanged(this, &SDetailsSectionView::OnSelectedSubsectionCheckedChanged, Index) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(DetailsSection->Subsections[Index].DisplayName) ] ]
180   Возвращает ToolBarBox
183 Возвращает SNullWidget::NullWidget
```

<a id="sym-807477"></a>

## SDetailsSectionView::IsSubsectionSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 186 · function

```
ECheckBoxState SDetailsSectionView::IsSubsectionSelected(int32 SubsectionIndex) const
```

AST · строки 186–189

```
188 Возвращает SelectedSubsectionIndex == SubsectionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-807478"></a>

## SDetailsSectionView::OnSelectedSubsectionCheckedChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 191 · function

```
void SDetailsSectionView::OnSelectedSubsectionCheckedChanged(ECheckBoxState CheckBoxState,int32 SubsectionIndex)
```

AST · строки 191–197

```
193 Если (CheckBoxState == ECheckBoxState::Checked)
195   Вызывает SetSelectedSubsectionIndex(SubsectionIndex)
```

<a id="sym-807479"></a>

## SDetailsSectionView::FilterDetailTreeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 200 · function

```
bool SDetailsSectionView::FilterDetailTreeNode(const TSharedRef<IDetailTreeNode> & InDetailTreeNode)
```

AST · строки 200–224

```
202 Если (DetailsSection)
206   Если (InDetailTreeNode->GetNodeType() == EDetailNodeType::Category)
208     Если (DetailsSection->Subsections.Num() && SelectedSubsectionIndex > INDEX_NONE)
210       Возвращает DetailsSection->Subsections[SelectedSubsectionIndex].Categories.Contains(InDetailTreeNode->GetNodeName())
212     Иначе
214       Возвращает DetailsSection->Categories.Contains(InDetailTreeNode->GetNodeName())
217   Иначе
219     Возвращает true
223 Возвращает false
```

<a id="sym-807480"></a>

## SDisplayClusterDetailsPanel::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 237 · function

```
void SDisplayClusterDetailsPanel::Construct(const FArguments & InArgs)
```

AST · строки 237–256

```
239 Записывает в DetailsDataModel значение InArgs._DetailsDataModelSource
241 Операция — ChildSlot [ SAssignNew(Splitter, SSplitter) .PhysicalSplitterHandleSize(2.0f) ]
247 Вызывает DetailsSectionViews.AddDefaulted(MaxNumDetailsSections)
248 Цикл — for (int32 Index = 0; Index < MaxNumDetailsSections; ++Index)
250   Операция — Splitter->AddSlot() [ SAssignNew(DetailsSectionViews[Index], SDetailsSectionView, DetailsDataModel->GetPropertyRowGenerator()) .Visibility(this, &SDisplayClusterDetailsPanel::GetDetailsSectionVisibility, Index) ]
```

<a id="sym-807481"></a>

## SDisplayClusterDetailsPanel::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 258 · function

```
void SDisplayClusterDetailsPanel::Refresh()
```

Передаёт управление FillDetailsSections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает FillDetailsSections()
```

<a id="sym-807482"></a>

## SDisplayClusterDetailsPanel::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 263 · function

```
void SDisplayClusterDetailsPanel::GetDrawerState(FDisplayClusterDetailsDrawerState & OutDrawerState)
```

AST · строки 263–269

```
265 Цикл — for (int32 Index = 0; Index < DetailsSectionViews.Num(); ++Index)
267   Вызывает OutDrawerState.SelectedDetailsSubsections.Add(DetailsSectionViews[Index]->GetSelectedSubsectionIndex())
```

<a id="sym-807483"></a>

## SDisplayClusterDetailsPanel::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 271 · function

```
void SDisplayClusterDetailsPanel::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

AST · строки 271–284

```
273 Если (DetailsDataModel.IsValid())
275   Если (InDrawerState.SelectedDetailsSubsections.Num() == DetailsDataModel->DetailsSections.Num())
277     Объявляет — const int32 NumDetailsSections = FMath::Min(DetailsDataModel->DetailsSections.Num(), MaxNumDetailsSections);
278     Цикл — for (int32 Index = 0; Index < NumDetailsSections; ++Index)
280       Вызывает DetailsSectionViews[Index]->SetSelectedSubsectionIndex(InDrawerState.SelectedDetailsSubsections[Index])
```

<a id="sym-807484"></a>

## SDisplayClusterDetailsPanel::FillDetailsSections

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 286 · function

```
void SDisplayClusterDetailsPanel::FillDetailsSections()
```

AST · строки 286–324

```
288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDisplayClusterDetailsPanel::FillDetailsSections)
290 Объявляет — TSharedPtr<SColorPicker> ExistingColorPicker = GetColorPicker();
291 Если (ExistingColorPicker.IsValid())
302   Вызывает DestroyColorPicker()
303   Вызывает ExistingColorPicker.Reset()
306 Если (DetailsDataModel.IsValid())
308   Объявляет — TArray<TWeakObjectPtr<UObject>> Objects = DetailsDataModel->GetObjects();
310   Цикл — for (int32 Index = 0; Index < MaxNumDetailsSections; ++Index)
312     Если (Index < DetailsDataModel->DetailsSections.Num())
314       Объявляет — const FDisplayClusterDetailsDataModel::FDetailsSection& DetailsSection = DetailsDataModel->DetailsSections[Index];
316       Вызывает DetailsSectionViews[Index]->FillDetailsSection(Objects, DetailsSection)
318     Иначе
320       Вызывает DetailsSectionViews[Index]->EmptyDetailsSection()
```

<a id="sym-807485"></a>

## SDisplayClusterDetailsPanel::GetDetailsSectionVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.cpp, строка 326 · function

```
EVisibility SDisplayClusterDetailsPanel::GetDetailsSectionVisibility(int32 SectionIndex) const
```

AST · строки 326–335

```
328 Если (DetailsDataModel.IsValid())
330   Объявляет — const int32 NumSections = FMath::Min(DetailsDataModel->DetailsSections.Num(), MaxNumDetailsSections);
331   Возвращает SectionIndex < NumSections ? EVisibility::Visible : EVisibility::Collapsed
334 Возвращает EVisibility::Collapsed
```

<a id="sym-807486"></a>

## SDisplayClusterDetailsPanel::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 22 · function

```
SDisplayClusterDetailsPanel::SLATE_BEGIN_ARGS(SDisplayClusterDetailsPanel)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-807487"></a>

## SDisplayClusterDetailsPanel::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 23 · prototype

```
SDisplayClusterDetailsPanel::SLATE_ARGUMENT(TSharedPtr<FDisplayClusterDetailsDataModel>,DetailsDataModelSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-807488"></a>

## SDisplayClusterDetailsPanel::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 29 · prototype

```
void SDisplayClusterDetailsPanel::Refresh()
```

[Разбор связанной реализации](symbols-0808.md#sym-807481)

Комментарий исходника

```
Refreshes the details panel to reflect the current state of the details data model
```

<a id="sym-807489"></a>

## SDisplayClusterDetailsPanel::GetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 32 · prototype

```
void SDisplayClusterDetailsPanel::GetDrawerState(FDisplayClusterDetailsDrawerState & OutDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807482)

Комментарий исходника

```
Adds the state of the details panel to the specified drawer state
```

<a id="sym-807490"></a>

## SDisplayClusterDetailsPanel::SetDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 35 · prototype

```
void SDisplayClusterDetailsPanel::SetDrawerState(const FDisplayClusterDetailsDrawerState & InDrawerState)
```

[Разбор связанной реализации](symbols-0808.md#sym-807483)

Комментарий исходника

```
Sets the state of the details panel from the specified drawer state
```

<a id="sym-807491"></a>

## SDisplayClusterDetailsPanel::FillDetailsSections

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 39 · prototype

```
void SDisplayClusterDetailsPanel::FillDetailsSections()
```

[Разбор связанной реализации](symbols-0808.md#sym-807484)

Комментарий исходника

```
Fills the details sections based on the current state of the details data model
```

<a id="sym-807492"></a>

## SDisplayClusterDetailsPanel::GetDetailsSectionVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Private/SDisplayClusterDetailsPanel.h, строка 42 · prototype

```
EVisibility SDisplayClusterDetailsPanel::GetDetailsSectionVisibility(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807485)

Комментарий исходника

```
Gets the visibility state of the specified details section
```

<a id="sym-807493"></a>

## IDisplayClusterDetails::~IDisplayClusterDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetails.h, строка 20 · prototype

```
IDisplayClusterDetails::~IDisplayClusterDetails()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807494"></a>

## IDisplayClusterDetails::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetails.h, строка 28 · function

```
IDisplayClusterDetails & IDisplayClusterDetails::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterDetails>(ModuleName)
```

<a id="sym-807495"></a>

## IDisplayClusterDetails::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetails.h, строка 38 · function

```
bool IDisplayClusterDetails::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-807496"></a>

## IDisplayClusterDetails::GetDetailsDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetails.h, строка 44 · prototype

```
IDisplayClusterDetailsDrawerSingleton & IDisplayClusterDetails::GetDetailsDrawerSingleton() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807497"></a>

## IDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetailsDrawerSingleton.h, строка 12 · prototype

```
void IDisplayClusterDetailsDrawerSingleton::DockDetailsDrawer()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807498"></a>

## IDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/Public/IDisplayClusterDetailsDrawerSingleton.h, строка 15 · prototype

```
void IDisplayClusterDetailsDrawerSingleton::RefreshDetailsDrawers(bool bPreserveDrawerState)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-807499"></a>

## UDisplayClusterEditorEngine::Init

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 18 · function

```
void UDisplayClusterEditorEngine::Init(IEngineLoop * InEngineLoop)
```

AST · строки 18–45

```
20 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, VeryVerbose, "UDisplayClusterEditorEngine::Init")
23 Записывает в DisplayClusterModule значение static_cast<IPDisplayCluster*>(&IDisplayCluster::Get())
24 Если (!DisplayClusterModule)
26   Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Error, "Couldn't initialize DisplayCluster module")
27   Завершает вызов без значения
31 Объявляет — const bool bResult = DisplayClusterModule->Init(EDisplayClusterOperationMode::Editor);
32 Если (!bResult)
34   Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Error, "An error occured during DisplayCluster initialization")
35   Завершает вызов без значения
38 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Log, "DisplayCluster module has been initialized")
41 Записывает в BeginPIEDelegate значение FEditorDelegates::BeginPIE.AddUObject(this, &UDisplayClusterEditorEngine::OnBeginPIE)
42 Записывает в EndPIEDelegate значение FEditorDelegates::EndPIE.AddUObject(this, &UDisplayClusterEditorEngine::OnEndPIE)
44 Возвращает Super::Init(InEngineLoop)
```

<a id="sym-807500"></a>

## UDisplayClusterEditorEngine::PreExit

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 47 · function

```
void UDisplayClusterEditorEngine::PreExit()
```

AST · строки 47–52

```
49 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, VeryVerbose, "UDisplayClusterEditorEngine::PreExit")
51 Вызывает Super::PreExit()
```

<a id="sym-807501"></a>

## UDisplayClusterEditorEngine::FindDisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 54 · function

```
ADisplayClusterRootActor * UDisplayClusterEditorEngine::FindDisplayClusterRootActor(UWorld * InWorld)
```

AST · строки 54–73

```
56 Если (InWorld && InWorld->PersistentLevel)
58   Перебор — for (AActor* const Actor : InWorld->PersistentLevel->Actors)
60     Если (IsValid(Actor))
62       Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(Actor);
63       Если (RootActor)
65         Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Log, "Found root actor - %ls", *RootActor->GetName())
66         Возвращает RootActor
72 Возвращает nullptr
```

<a id="sym-807502"></a>

## UDisplayClusterEditorEngine::StartPlayInEditorSession

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 75 · function

```
void UDisplayClusterEditorEngine::StartPlayInEditorSession(FRequestPlaySessionParams & InRequestParams)
```

AST · строки 75–150

```
77 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, VeryVerbose, "UDisplayClusterEditorEngine::StartPlayInEditorSession")
80 Записывает в SessionFrameCounter значение 0
83 Объявляет — UWorld* EditorWorldPreDup = GetEditorWorldContext().World();
85 Если (DisplayClusterModule)
88   Объявляет — ADisplayClusterRootActor* RootActor = FindDisplayClusterRootActor(EditorWorldPreDup);
89   Если (!RootActor && EditorWorldPreDup)
92     Объявляет — const TArray<ULevelStreaming*>& StreamingLevels = EditorWorldPreDup->GetStreamingLevels();
93     Перебор — for (const ULevelStreaming* const StreamingLevel : StreamingLevels)
95       Если (StreamingLevel && StreamingLevel->GetLevelStreamingState() == ELevelStreamingState::LoadedVisible)
98         Объявляет — const TSoftObjectPtr<UWorld>& SubWorldAsset = StreamingLevel->GetWorldAsset();
99         Записывает в RootActor значение FindDisplayClusterRootActor(SubWorldAsset.Get())
102       Если (RootActor)
104         Выходит из ближайшего цикла или switch — break;
110   Если (RootActor)
113     Объявляет — UDisplayClusterConfigurationData* ConfigData = DuplicateObject<UDisplayClusterConfigurationData>(RootActor->GetConfigData(), this);
116     Если (ConfigData)
118       Если (DisplayClusterModule->StartSession(ConfigData, ConfigData->Cluster->PrimaryNode.Id))
120         Записывает в bIsNDisplayPIE значение true
122       Иначе
124         Вызывает DisplayClusterModule->EndSession()
125         Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Error, "An error occurred during DisplayCluster session start")
128     Иначе
130       Вызывает UE_LOGF(LogDisplayClusterEditorEngine, Error, "Couldn't load config data")
136 Вызывает Super::StartPlayInEditorSession(InRequestParams)
139 Если (bIsNDisplayPIE)
141   Перебор — for (FWorldContext const& Context : GEngine->GetWorldContexts())
143     Если (Context.WorldType == EWorldType::PIE && Context.World())
145       Вызывает DisplayClusterModule->StartScene(Context.World())
146       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-807503"></a>

## UDisplayClusterEditorEngine::LoadMap

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 152 · function

```
bool UDisplayClusterEditorEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

AST · строки 152–174

```
154 Если (bIsNDisplayPIE)
157   Вызывает DisplayClusterModule->EndScene()
160   Если (!Super::LoadMap(WorldContext, URL, Pending, Error))
162     Возвращает false
166   Вызывает DisplayClusterModule->StartScene(WorldContext.World())
168 Иначе
170   Возвращает Super::LoadMap(WorldContext, URL, Pending, Error)
173 Возвращает true
```

<a id="sym-807504"></a>

## UDisplayClusterEditorEngine::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 176 · function

```
void UDisplayClusterEditorEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

AST · строки 176–192

```
179 Если (DisplayClusterModule && bIsActivePIE && bIsNDisplayPIE)
181   Вызывает DisplayClusterModule->StartFrame(SessionFrameCounter)
182   Вызывает DisplayClusterModule->PreTick(DeltaSeconds)
183   Вызывает DisplayClusterModule->Tick(DeltaSeconds)
184   Вызывает DisplayClusterModule->PostTick(DeltaSeconds)
185   Вызывает DisplayClusterModule->EndFrame(SessionFrameCounter)
188 Вызывает Super::Tick(DeltaSeconds, bIdleMode)
191 Операция — ++SessionFrameCounter
```

<a id="sym-807505"></a>

## UDisplayClusterEditorEngine::OnBeginPIE

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 194 · function

```
void UDisplayClusterEditorEngine::OnBeginPIE(const bool bSimulate)
```

AST · строки 194–199

```
196 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, VeryVerbose, "UDisplayClusterEditorEngine::OnBeginPIE")
198 Записывает в bIsActivePIE значение true
```

<a id="sym-807506"></a>

## UDisplayClusterEditorEngine::OnEndPIE

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorEngine.cpp, строка 201 · function

```
void UDisplayClusterEditorEngine::OnEndPIE(const bool bSimulate)
```

AST · строки 201–215

```
203 Вызывает UE_LOGF(LogDisplayClusterEditorEngine, VeryVerbose, "UDisplayClusterEditorEngine::OnEndPIE")
205 Если (bIsNDisplayPIE)
208   Вызывает DisplayClusterModule->EndScene()
209   Вызывает DisplayClusterModule->EndSession()
213 Записывает в bIsActivePIE значение false
214 Записывает в bIsNDisplayPIE значение false
```

<a id="sym-807507"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-807508"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterEditorEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-807509"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-807510"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterEditorEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-807511"></a>

## FDisplayClusterEditorModule::FDisplayClusterEditorModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 13 · function

```
FDisplayClusterEditorModule::FDisplayClusterEditorModule()
```

AST · строки 13–18

```
14 Инициализирует — : Container(TEXT("Project")) , Category(TEXT("Plugins")) , Section(TEXT("nDisplay"))
17 Пустое тело функции.
```

<a id="sym-807512"></a>

## FDisplayClusterEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 20 · function

```
void FDisplayClusterEditorModule::StartupModule()
```

Передаёт управление RegisterSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает RegisterSettings()
```

<a id="sym-807513"></a>

## FDisplayClusterEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 25 · function

```
void FDisplayClusterEditorModule::ShutdownModule()
```

AST · строки 25–31

```
27 Если (UObjectInitialized())
29   Вызывает UnregisterSettings()
```

<a id="sym-807514"></a>

## FDisplayClusterEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 34 · function

```
void FDisplayClusterEditorModule::RegisterSettings()
```

AST · строки 34–45

```
36 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
38   Вызывает SettingsModule->RegisterSettings( Container, Category, Section, LOCTEXT("RuntimeSettingsName", "nDisplay"), LOCTEXT("RuntimeSettingsDescription", "Configure nDisplay"), GetMutableDefault<UDisplayClusterEditorSettings>() )
```

<a id="sym-807515"></a>

## FDisplayClusterEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 47 · function

```
void FDisplayClusterEditorModule::UnregisterSettings()
```

AST · строки 47–53

```
49 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
51   Вызывает SettingsModule->UnregisterSettings(Container, Category, Section)
```

<a id="sym-807516"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.cpp, строка 55 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterEditorModule,DisplayClusterEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-807517"></a>

## FDisplayClusterEditorModule::FDisplayClusterEditorModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.h, строка 15 · prototype

```
FDisplayClusterEditorModule::FDisplayClusterEditorModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807511)

<a id="sym-807518"></a>

## FDisplayClusterEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.h, строка 19 · prototype

```
void FDisplayClusterEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807512)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-807519"></a>

## FDisplayClusterEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.h, строка 20 · prototype

```
void FDisplayClusterEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807513)

<a id="sym-807520"></a>

## FDisplayClusterEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.h, строка 23 · prototype

```
void FDisplayClusterEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0808.md#sym-807514)

<a id="sym-807521"></a>

## FDisplayClusterEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/DisplayClusterEditorModule.h, строка 24 · prototype

```
void FDisplayClusterEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0808.md#sym-807515)

<a id="sym-807522"></a>

## UDisplayClusterEditorSettings::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/Settings/DisplayClusterEditorSettings.cpp, строка 21 · function

```
void UDisplayClusterEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–120

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
25 Вызывает SaveConfig()
27 Если (PropertyChangedEvent.Property != nullptr)
29   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
31   Объявляет — const FString DefaultEnginePath = FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("DefaultEngine.ini"));
32   Объявляет — const FString DefaultGamePath = FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("DefaultGame.ini"));
33   Объявляет — const FString DefaultInputPath = FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("DefaultInput.ini"));
37   Объявляет — const FString* ConfigFiles[] = { &DefaultEnginePath, &DefaultGamePath, &DefaultInputPath };
39   Перебор — for (const FString* ConfigFile : ConfigFiles)
41     Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(**ConfigFile))
43       Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(**ConfigFile, false)
48   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterEditorSettings, bEnabled))
54     Объявляет — const UClass* const Class2Set = bEnabled ? UDisplayClusterGameEngine::StaticClass() : UGameEngine::StaticClass();
55     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("GameEngine"), *Class2Set->GetPathName(), DefaultEnginePath)
60     Объявляет — const UClass* const Class2Set = bEnabled ? UDisplayClusterEditorEngine::StaticClass() : UUnrealEdEngine::StaticClass();
61     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("UnrealEdEngine"), *Class2Set->GetPathName(), DefaultEnginePath)
67     Объявляет — const UClass* const Class2Set = bEnabled ? UDisplayClusterViewportClient::StaticClass() : UGameViewportClient::StaticClass();
68     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("GameViewportClientClassName"), *Class2Set->GetPathName(), DefaultEnginePath)
73     Вызывает GConfig->SetBool(TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("bAllowHighDPIInGameMode"), true, DefaultEnginePath)
74     Вызывает GConfig->SetBool(TEXT("/Script/Engine.UserInterfaceSettings"), TEXT("bAllowHighDpiWhenUnattended"), true, DefaultEnginePath)
77     Вызывает GConfig->Flush(true, DefaultEnginePath)
78     Вызывает GConfig->LoadFile(DefaultEnginePath)
82     Если (UGeneralProjectSettings* GeneralProjectSettings = GetMutableDefault<UGeneralProjectSettings>())
84       Записывает в GeneralProjectSettings->bUseBorderlessWindow значение bEnabled
85       Вызывает GeneralProjectSettings->SaveConfig()
86       Вызывает GeneralProjectSettings->TryUpdateDefaultConfigFile()
90     Если (UInputSettings* InputSettings = GetMutableDefault<UInputSettings>())
92       Объявляет — UClass* const Class2Set = bEnabled ? UDisplayClusterPlayerInput::StaticClass() : UEnhancedPlayerInput::StaticClass();
93       Вызывает InputSettings->SetDefaultPlayerInputClass(Class2Set)
94       Вызывает InputSettings->SaveConfig()
95       Вызывает InputSettings->TryUpdateDefaultConfigFile()
98   Иначе
98     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterEditorSettings, bClusterReplicationEnabled))
100       Если (bClusterReplicationEnabled)
102         Объявляет — FJsonSerializableArray NetDriverDefinitions;
103         Вызывает NetDriverDefinitions.Add(TEXT("(DefName=GameNetDriver,DriverClassName=/Script/DisplayClusterReplication.DisplayClusterNetDriver,DriverClassNameFallback=/Script/OnlineSubsystemUtils.IpNetDriver)"))
104         Вызывает NetDriverDefinitions.Add(TEXT("(DefName=DemoNetDriver,DriverClassName=/Script/Engine.DemoNetDriver,DriverClassNameFallback=/Script/Engine.DemoNetDriver)"))
106         Вызывает GConfig->SetArray(TEXT("/Script/Engine.GameEngine"), TEXT("+NetDriverDefinitions"), NetDriverDefinitions, DefaultEnginePath)
107         Вызывает GConfig->SetString(TEXT("/Script/DisplayClusterReplication.DisplayClusterNetDriver"), TEXT("NetConnectionClassName"), TEXT("DisplayClusterReplication.DisplayClusterNetConnection"), DefaultEnginePath)
109       Иначе
111         Вызывает GConfig->RemoveKey(TEXT("/Script/Engine.GameEngine"), TEXT("!NetDriverDefinitions"), DefaultEnginePath)
112         Вызывает GConfig->RemoveKey(TEXT("/Script/Engine.GameEngine"), TEXT("+NetDriverDefinitions"), DefaultEnginePath)
113         Вызывает GConfig->RemoveKey(TEXT("/Script/DisplayClusterReplication.DisplayClusterNetDriver"), TEXT("NetConnectionClassName"), DefaultEnginePath)
116       Вызывает GConfig->Flush(true, DefaultEnginePath)
117       Вызывает GConfig->LoadFile(DefaultEnginePath)
```

<a id="sym-807523"></a>

## UDisplayClusterEditorSettings::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Private/Settings/DisplayClusterEditorSettings.h, строка 19 · prototype

```
void UDisplayClusterEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807522)

<a id="sym-807524"></a>

## UDisplayClusterEditorEngine::Init

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 23 · prototype

```
void UDisplayClusterEditorEngine::Init(IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-0808.md#sym-807499)

<a id="sym-807525"></a>

## UDisplayClusterEditorEngine::PreExit

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 24 · prototype

```
void UDisplayClusterEditorEngine::PreExit()
```

[Разбор связанной реализации](symbols-0808.md#sym-807500)

<a id="sym-807526"></a>

## UDisplayClusterEditorEngine::StartPlayInEditorSession

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 25 · prototype

```
void UDisplayClusterEditorEngine::StartPlayInEditorSession(FRequestPlaySessionParams & InRequestParams)
```

[Разбор связанной реализации](symbols-0808.md#sym-807502)

<a id="sym-807527"></a>

## UDisplayClusterEditorEngine::LoadMap

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 26 · prototype

```
bool UDisplayClusterEditorEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

[Разбор связанной реализации](symbols-0808.md#sym-807503)

<a id="sym-807528"></a>

## UDisplayClusterEditorEngine::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 27 · prototype

```
void UDisplayClusterEditorEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

[Разбор связанной реализации](symbols-0808.md#sym-807504)

<a id="sym-807529"></a>

## UDisplayClusterEditorEngine::FindDisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 30 · prototype

```
ADisplayClusterRootActor * UDisplayClusterEditorEngine::FindDisplayClusterRootActor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0808.md#sym-807501)

<a id="sym-807530"></a>

## UDisplayClusterEditorEngine::OnBeginPIE

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 38 · prototype

```
void UDisplayClusterEditorEngine::OnBeginPIE(const bool bSimulate)
```

[Разбор связанной реализации](symbols-0808.md#sym-807505)

<a id="sym-807531"></a>

## UDisplayClusterEditorEngine::OnEndPIE

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/DisplayClusterEditorEngine.h, строка 42 · prototype

```
void UDisplayClusterEditorEngine::OnEndPIE(const bool bSimulate)
```

[Разбор связанной реализации](symbols-0808.md#sym-807506)

<a id="sym-807532"></a>

## IDisplayClusterEditor::~IDisplayClusterEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/Public/IDisplayClusterEditor.h, строка 16 · prototype

```
IDisplayClusterEditor::~IDisplayClusterEditor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-807533"></a>

## FDisplayClusterFillDerivedDataCacheModule::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheModule.cpp, строка 18 · function

```
FDisplayClusterFillDerivedDataCacheModule & FDisplayClusterFillDerivedDataCacheModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::GetModuleChecked<FDisplayClusterFillDerivedDataCacheModule>("DisplayClusterFillDerivedDataCacheModule")
```

<a id="sym-807534"></a>

## FDisplayClusterFillDerivedDataCacheModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheModule.cpp, строка 23 · function

```
void FDisplayClusterFillDerivedDataCacheModule::StartupModule()
```

Передаёт управление FCoreDelegates::OnFEngineLoopInitComplete.AddRaw с аргументами this, &FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete)
```

<a id="sym-807535"></a>

## FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheModule.cpp, строка 28 · function

```
void FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete()
```

AST · строки 28–40

```
30 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Build");
32 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LevelEditorAutomation");
34 Вызывает Section.AddMenuEntry( "FillDerivedDataCache", LOCTEXT("FillDerivedDataCache", "Fill Derived Data Cache (Prepare all Shaders)"), LOCTEXT("FillDerivedDataCacheTooltip", "Prepare all shaders and preprocess Nanite and other heavy data ahead of time for all assets in this project for all checked platforms in Project Settings > Supported Platforms. \nThis is useful to avoid shader compilation and pop-in when opening a level or running PIE/Standalone. \nNote that this operation can take a very long time to complete and can take up a lot of disk space, depending on the size of your project."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FDisplayClusterFillDerivedDataCacheModule::CreateAsyncTaskWorker)))
```

<a id="sym-807536"></a>

## FDisplayClusterFillDerivedDataCacheModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheModule.cpp, строка 42 · function

```
void FDisplayClusterFillDerivedDataCacheModule::ShutdownModule()
```

AST · строки 42–52

```
44 Вызывает UToolMenus::UnregisterOwner(this)
45 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
47 Если (AsyncTaskWorker)
49   Вызывает AsyncTaskWorker->CancelTask()
50   Записывает в AsyncTaskWorker значение nullptr
```

<a id="sym-807537"></a>

## FDisplayClusterFillDerivedDataCacheModule::CreateAsyncTaskWorker

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheModule.cpp, строка 54 · function

```
void FDisplayClusterFillDerivedDataCacheModule::CreateAsyncTaskWorker()
```

AST · строки 54–61

```
56 Если (AsyncTaskWorker)
58   Вызывает AsyncTaskWorker->CancelTask()
60 Записывает в AsyncTaskWorker значение MakeUnique<FDisplayClusterFillDerivedDataCacheWorker>()
```

<a id="sym-807538"></a>

## FDisplayClusterFillDerivedDataCacheWorker::FDisplayClusterFillDerivedDataCacheWorker

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 32 · function

```
FDisplayClusterFillDerivedDataCacheWorker::FDisplayClusterFillDerivedDataCacheWorker()
```

AST · строки 32–61

```
34 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
35 Записывает в NotificationConfig.bCanCancel значение true
36 Записывает в NotificationConfig.TitleText значение EnumeratingAssetsTitle
37 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
38 Записывает в NotificationConfig.bKeepOpenOnSuccess значение true
39 Записывает в NotificationConfig.ExpireDuration значение 1.0f
40 Записывает в NotificationConfig.ProgressText значение FText::Format(EnumeratingAssetsProgressFormat, FText::AsNumber(0))
41 Записывает в ProgressNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
43 Вызывает verify(FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
45 Записывает в CurrentExecutableName значение FPlatformProcess::ExecutablePath()
46 Объявляет — const FString ProjectPath = FPaths::SetExtension( FPaths::Combine(FPaths::ProjectDir(), FApp::GetProjectName()),".uproject");
48 Записывает в Arguments значение FString::Printf(TEXT("\"%s\" %s"), *ProjectPath, *GetDdcCommandletParams())
50 Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "Running commandlet: %ls %ls", *CurrentExecutableName, *Arguments)
52 Объявляет — uint32 ProcessID;
53 Объявляет — const bool bLaunchDetached = true;
54 Объявляет — const bool bLaunchHidden = false;
55 Объявляет — const bool bLaunchReallyHidden = false;
56 Записывает в ProcessHandle значение FPlatformProcess::CreateProc( *CurrentExecutableName, *Arguments, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, 0, nullptr, WritePipe)
60 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FDisplayClusterFillDerivedDataCacheWorker")))
```

<a id="sym-807539"></a>

## FDisplayClusterFillDerivedDataCacheWorker::~FDisplayClusterFillDerivedDataCacheWorker

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 63 · function

```
FDisplayClusterFillDerivedDataCacheWorker::~FDisplayClusterFillDerivedDataCacheWorker()
```

AST · строки 63–71

```
65 Если (Thread)
67   Объявляет — constexpr bool bShouldWait = true;
68   Вызывает Thread->Kill( bShouldWait )
69   Записывает в Thread значение nullptr
```

<a id="sym-807540"></a>

## FDisplayClusterFillDerivedDataCacheWorker::CancelTask

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 73 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::CancelTask()
```

AST · строки 73–78

```
75 Записывает в bWasCancelled значение true
76 Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
77 Вызывает CompleteCommandletAndShowNotification()
```

<a id="sym-807541"></a>

## FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 80 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification()
```

AST · строки 80–119

```
82 Если (bWasCancelled)
84   Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "#### Commandlet Process Cancelled ####")
85   Вызывает ProgressNotification->SetComplete( LOCTEXT("ToastCommandletCancelled", "Commandlet Process Cancelled"), FText(), false)
89   Вызывает ProgressNotification->SetKeepOpenOnFailure(false)
90   Завершает вызов без значения
93 Вызывает FPlatformProcess::GetProcReturnCode(ProcessHandle, &ResultCode)
94 Объявляет — const bool bFinishedWithFailures = ResultCode != 0;
96 Объявляет — FAsyncNotificationStateData NotificationStateData;
97 Записывает в NotificationStateData.ProgressText значение FText()
98 Записывает в NotificationStateData.TitleText значение LOCTEXT("ToastCommandletSuccess", "Commandlet Finished Without Error!")
99 Записывает в NotificationStateData.State значение EAsyncTaskNotificationState::Success
101 Если (bFinishedWithFailures)
103   Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Error, "#### Commandlet Finished With Errors ####")
104   Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Error, "%ls %ls", *CurrentExecutableName, *Arguments)
105   Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Error, "Return Code: %i", ResultCode)
107   Записывает в NotificationStateData.TitleText значение LOCTEXT("ToastCommandletFailure", "Commandlet Finished With Error(s)")
108   Записывает в NotificationStateData.ProgressText значение FText::Format(LOCTEXT("ReturnCodeFormat", "Return Code: {0}"), FText::AsNumber(ResultCode))
109   Записывает в NotificationStateData.State значение EAsyncTaskNotificationState::Failure
110   Записывает в NotificationStateData.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
111   Записывает в NotificationStateData.HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
113 Иначе
115   Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "#### Commandlet Finished Without Error ####")
118 Вызывает ProgressNotification->SetNotificationState(NotificationStateData)
```

<a id="sym-807542"></a>

## FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification::__anon074b6ea00102

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 110 · function

```
FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification::__anon074b6ea00102()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-807543"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForEnumerationCount

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 121 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForEnumerationCount(const FString & LogString)
```

AST · строки 121–135

```
123 Объявляет — FRegexMatcher EnumerationCountRegex(EnumeratingAssetsPattern, *LogString);
124 Цикл с условием — while (EnumerationCountRegex.FindNext())
126   Вызывает ProgressNotification->SetTitleText(EnumeratingAssetsTitle)
128   Если (const int32 EnumerationCount = FCString::Atoi(*EnumerationCountRegex.GetCaptureGroup(1)); EnumerationCount > 0)
130     Вызывает ProgressNotification->SetProgressText( FText::Format(EnumeratingAssetsProgressFormat, FText::AsNumber(EnumerationCount)) )
```

<a id="sym-807544"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForLoadingProgress

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 137 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForLoadingProgress(const FString & LogString)
```

AST · строки 137–158

```
139 Объявляет — FRegexMatcher LoadingProgressRegex(LoadingProgressPattern, *LogString);
140 Цикл с условием — while (LoadingProgressRegex.FindNext())
142   Вызывает ProgressNotification->SetTitleText(LoadingAssetsTitle)
144   Если (LoadingTotal > INDEX_NONE)
146     Если (const int32 LoadingProgress = FCString::Atoi(*LoadingProgressRegex.GetCaptureGroup(1)); LoadingProgress > 0)
148       Вызывает ProgressNotification->SetProgressText( FText::Format(GenericProgressFormat, FText::AsNumber(LoadingProgress), FText::AsNumber(LoadingTotal), FText::AsNumber(FMath::FloorToInt((float)LoadingProgress / (float)LoadingTotal * 100)) ) )
```

<a id="sym-807545"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForCompilationProgress

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 160 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForCompilationProgress(const FString & LogString)
```

AST · строки 160–188

```
162 Объявляет — FRegexMatcher CompileProgressRegex(CompileProgressPattern, *LogString);
163 Цикл с условием — while (CompileProgressRegex.FindNext())
165   Записывает в AssetsWaitingToCompile значение FCString::Atoi(*CompileProgressRegex.GetCaptureGroup(1))
166   Если (CompileTotal == INDEX_NONE && AssetsWaitingToCompile > 0)
168     Записывает в CompileTotal значение AssetsWaitingToCompile
171   Если (CompileTotal > 0)
173     Вызывает ProgressNotification->SetTitleText(CompilingAssetsTitle)
175     Если (const int32 Progress = CompileTotal - AssetsWaitingToCompile; Progress > -1)
177       Вызывает ProgressNotification->SetProgressText( FText::Format( GenericProgressFormat, FText::AsNumber(Progress), FText::AsNumber(CompileTotal), FText::AsNumber(FMath::FloorToInt((float)Progress / (float)CompileTotal * 100)) ) )
```

<a id="sym-807546"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetDdcCommandletParams

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 190 · function

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetDdcCommandletParams() const
```

AST · строки 190–193

```
192 Возвращает FString::Printf(TEXT("-run=DerivedDataCache %s -fill -DDC=CreateInstalledProjectPak"), *GetTargetPlatformParams())
```

<a id="sym-807547"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetTargetPlatformParams

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 195 · function

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetTargetPlatformParams() const
```

AST · строки 195–222

```
197 Объявляет — TArray<FString> SupportedPlatforms;
198 Объявляет — FProjectStatus ProjectStatus;
200 Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus))
202   Перебор — for (const FDataDrivenPlatformInfo* DDPI : FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly))
204     Если (ProjectStatus.IsTargetPlatformSupported(DDPI->IniPlatformName))
206       Объявляет — const FString PlatformName = DDPI->IniPlatformName.ToString();
207       Вызывает SupportedPlatforms.Add(PlatformName)
211       Вызывает SupportedPlatforms.Add(PlatformName + "Editor")
216 Если (SupportedPlatforms.Num() > 0)
218   Возвращает FString::Printf(TEXT("-TargetPlatform=%s"), *FString::Join(SupportedPlatforms, TEXT("+")))
221 Возвращает FString()
```

<a id="sym-807548"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetLastWholeLogBlock

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 224 · function

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetLastWholeLogBlock(const FString & LogString)
```

AST · строки 224–243

```
226 Объявляет — FString CumulativeString = LastPartialLogLine + LogString;
229 Объявляет — const int32 IndexOfLastNewLine = CumulativeString.Find(TEXT("\n"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
231 Если (IndexOfLastNewLine > INDEX_NONE)
233   Записывает в LastPartialLogLine значение CumulativeString.RightChop(IndexOfLastNewLine).TrimStartAndEnd()
235   Возвращает CumulativeString.Left(IndexOfLastNewLine).TrimStartAndEnd()
239 Записывает в LastPartialLogLine значение CumulativeString
242 Возвращает FString()
```

<a id="sym-807549"></a>

## FDisplayClusterFillDerivedDataCacheWorker::ReadCommandletOutputAndUpdateEditorNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Private/DisplayClusterFillDerivedDataCacheWorker.cpp, строка 245 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::ReadCommandletOutputAndUpdateEditorNotification()
```

AST с фрагментами · строки 245–306

```
247 Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcessHandle))
249   Если (ProgressNotification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel)
251     Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "----------CANCEL BUTTON PRESSED----------")
252     Вызывает CancelTask()
253     Выходит из ближайшего цикла или switch — break;
256   Объявляет — const FString LogString = FPlatformProcess::ReadPipe(ReadPipe);
257   Если (LogString.TrimStartAndEnd().IsEmpty())
259     Переходит к следующей итерации — continue;
262   Объявляет — const FString LastWholeLogBlock = GetLastWholeLogBlock(LogString);
263   Если (LastWholeLogBlock.TrimStartAndEnd().IsEmpty())
265     Переходит к следующей итерации — continue;
268   Объявляет — TArray<FString> EachLineInLogBlock;
269   Вызывает LastWholeLogBlock.ParseIntoArray(EachLineInLogBlock, TEXT("\n"), true)
271   Перебор — for (const FString& Line : EachLineInLogBlock)
273     Если (Line.TrimStartAndEnd().IsEmpty())
275       Переходит к следующей итерации — continue;
278     Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "Commandlet Output: %ls", *Line)
280     Если (LoadingTotal == INDEX_NONE)
283       Объявляет — FRegexMatcher LoadingTotalRegex(LoadingTotalPattern, *Line);
285       Цикл с условием — while (LoadingTotalRegex.FindNext())
287         Записывает в LoadingTotal значение FCString::Atoi(*LoadingTotalRegex.GetCaptureGroup(1))
292     Вызывает RegexParseForEnumerationCount(Line)
295     Вызывает RegexParseForLoadingProgress(Line)
298     Вызывает RegexParseForCompilationProgress(Line)
301   Вызывает FPlatformProcess::Sleep(0.5f)
304 Вызывает UE_LOGF(LogDisplayClusterFillDerivedDataCache, Display, "----------PROC NOT RUNNING----------")
305 Вызывает CompleteCommandletAndShowNotification()
```

<a id="sym-807550"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDisplayClusterFillDerivedDataCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-807551"></a>

## FDisplayClusterFillDerivedDataCacheModule::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheModule.h, строка 12 · prototype

```
FDisplayClusterFillDerivedDataCacheModule & FDisplayClusterFillDerivedDataCacheModule::Get()
```

[Разбор связанной реализации](symbols-0808.md#sym-807533)

<a id="sym-807552"></a>

## FDisplayClusterFillDerivedDataCacheModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheModule.h, строка 15 · prototype

```
void FDisplayClusterFillDerivedDataCacheModule::StartupModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807534)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-807553"></a>

## FDisplayClusterFillDerivedDataCacheModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheModule.h, строка 16 · prototype

```
void FDisplayClusterFillDerivedDataCacheModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807536)

<a id="sym-807554"></a>

## FDisplayClusterFillDerivedDataCacheModule::CreateAsyncTaskWorker

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheModule.h, строка 21 · prototype

```
void FDisplayClusterFillDerivedDataCacheModule::CreateAsyncTaskWorker()
```

[Разбор связанной реализации](symbols-0808.md#sym-807537)

<a id="sym-807555"></a>

## FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheModule.h, строка 26 · prototype

```
void FDisplayClusterFillDerivedDataCacheModule::OnFEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0808.md#sym-807535)

<a id="sym-807556"></a>

## FDisplayClusterFillDerivedDataCacheWorker::FDisplayClusterFillDerivedDataCacheWorker

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 20 · prototype

```
FDisplayClusterFillDerivedDataCacheWorker::FDisplayClusterFillDerivedDataCacheWorker()
```

[Разбор связанной реализации](symbols-0808.md#sym-807538)

<a id="sym-807557"></a>

## FDisplayClusterFillDerivedDataCacheWorker::Run

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 25 · function

```
uint32 FDisplayClusterFillDerivedDataCacheWorker::Run()
```

AST · строки 25–29

```
27 Вызывает ReadCommandletOutputAndUpdateEditorNotification()
28 Возвращает 0
```

<a id="sym-807558"></a>

## FDisplayClusterFillDerivedDataCacheWorker::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 30 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::Stop()
```

Передаёт управление CancelTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает CancelTask()
```

<a id="sym-807559"></a>

## FDisplayClusterFillDerivedDataCacheWorker::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 37 · function

```
void FDisplayClusterFillDerivedDataCacheWorker::Tick()
```

Передаёт управление ReadCommandletOutputAndUpdateEditorNotification без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает ReadCommandletOutputAndUpdateEditorNotification()
```

<a id="sym-807560"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetSingleThreadInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 41 · function

```
FSingleThreadRunnable * FDisplayClusterFillDerivedDataCacheWorker::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 41–44

```
43 Возвращает this
```

<a id="sym-807561"></a>

## FDisplayClusterFillDerivedDataCacheWorker::CancelTask

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 47 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::CancelTask()
```

[Разбор связанной реализации](symbols-0808.md#sym-807540)

<a id="sym-807562"></a>

## FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 48 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::CompleteCommandletAndShowNotification()
```

[Разбор связанной реализации](symbols-0808.md#sym-807541)

<a id="sym-807563"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForEnumerationCount

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 52 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForEnumerationCount(const FString & LogString)
```

[Разбор связанной реализации](symbols-0808.md#sym-807543)

<a id="sym-807564"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForLoadingProgress

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 53 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForLoadingProgress(const FString & LogString)
```

[Разбор связанной реализации](symbols-0808.md#sym-807544)

<a id="sym-807565"></a>

## FDisplayClusterFillDerivedDataCacheWorker::RegexParseForCompilationProgress

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 54 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::RegexParseForCompilationProgress(const FString & LogString)
```

[Разбор связанной реализации](symbols-0808.md#sym-807545)

<a id="sym-807566"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetDdcCommandletParams

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 56 · prototype

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetDdcCommandletParams() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807546)

<a id="sym-807567"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetTargetPlatformParams

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 57 · prototype

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetTargetPlatformParams() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807547)

<a id="sym-807568"></a>

## FDisplayClusterFillDerivedDataCacheWorker::GetLastWholeLogBlock

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 59 · prototype

```
FString FDisplayClusterFillDerivedDataCacheWorker::GetLastWholeLogBlock(const FString & LogString)
```

[Разбор связанной реализации](symbols-0808.md#sym-807548)

<a id="sym-807569"></a>

## FDisplayClusterFillDerivedDataCacheWorker::ReadCommandletOutputAndUpdateEditorNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/Public/DisplayClusterFillDerivedDataCacheWorker.h, строка 61 · prototype

```
void FDisplayClusterFillDerivedDataCacheWorker::ReadCommandletOutputAndUpdateEditorNotification()
```

[Разбор связанной реализации](symbols-0808.md#sym-807549)

<a id="sym-807570"></a>

## FDisplayClusterLightCardActorDetails::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FDisplayClusterLightCardActorDetails::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FDisplayClusterLightCardActorDetails>()
```

<a id="sym-807571"></a>

## FDisplayClusterLightCardActorDetails::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.cpp, строка 19 · function

```
void FDisplayClusterLightCardActorDetails::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

AST · строки 19–119

```
23 Объявляет — TSharedRef<IPropertyHandle> LightCardComponentPropertyHandle = InLayoutBuilder.GetProperty(TEXT("LightCardComponent"));
24 Вызывает check(LightCardComponentPropertyHandle->IsValidHandle())
26 Объявляет — TSharedPtr<IPropertyHandle> TranslucencySortPriorityPropertyHandle = LightCardComponentPropertyHandle->GetChildHandle(TEXT("TranslucencySortPriority"));
27 Вызывает check(TranslucencySortPriorityPropertyHandle->IsValidHandle())
29 Вызывает InLayoutBuilder .EditCategory(TEXT("Rendering")) .AddProperty(TranslucencySortPriorityPropertyHandle)
36 Объявляет — const TSharedRef<IPropertyHandle> ExtenderNameToComponentMapHandle = InLayoutBuilder.GetProperty(ADisplayClusterLightCardActor::GetExtenderNameToComponentMapMemberName());
37 Вызывает ExtenderNameToComponentMapHandle->MarkHiddenByCustomization()
39 Объявляет — TArray<const void*> RawDatas;
40 Вызывает ExtenderNameToComponentMapHandle->AccessRawData(RawDatas)
42 Если (!RawDatas.IsEmpty())
45   Объявляет — TArray<FName> NativeCategories;
46   Вызывает InLayoutBuilder.GetCategoryNames(NativeCategories)
48   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
49   Объявляет — const TArray<IDisplayClusterLightCardActorExtender*> Extenders = ModularFeatures.GetModularFeatureImplementations<IDisplayClusterLightCardActorExtender>(IDisplayClusterLightCardActorExtender::ModularFeatureName);
51   Объявляет — FName Category;
52   Объявляет — bool bShouldShowSubcategories = false;
53   Объявляет — TArray<UObject*> Components;
54   Объявляет — TArray<FName> ExtenderCategories;
56   Перебор — for (const void* RawData : RawDatas)
58     Объявляет — TMap<FName, TObjectPtr<UActorComponent>>* ExtenderNameToComponentMapPtr = (TMap<FName, TObjectPtr<UActorComponent>>*)(RawData);
59     Вызывает check(ExtenderNameToComponentMapPtr)
61     Перебор — for (const TTuple<FName, TObjectPtr<UActorComponent>>& ExtenderNameToComponentPair : *ExtenderNameToComponentMapPtr)
63       Если (!ensureMsgf(ExtenderNameToComponentPair.Value, TEXT("Trying to display component for Extender %s, but component is invalid."), *ExtenderNameToComponentPair.Key.ToString()))
65         Переходит к следующей итерации — continue;
68       Объявляет — IDisplayClusterLightCardActorExtender* const* ExtenderPtr = Algo::FindByPredicate(Extenders, [ExtenderNameToComponentPair](const IDisplayClusterLightCardActorExtender* Extender) { return Extender->GetExtenderName() == ExtenderNameToComponentPair.Key; });
74       Если (!ensureMsgf(ExtenderPtr, TEXT("Cannot find Extender %s expected to exist for component %s."), *ExtenderNameToComponentPair.Key.ToString(), *ExtenderNameToComponentPair.Value->GetName()))
76         Переходит к следующей итерации — continue;
79       Записывает в bShouldShowSubcategories значение (*ExtenderPtr)->ShouldShowSubcategories()
80       Вызывает Components.Add(ExtenderNameToComponentPair.Value)
82       Записывает в Category значение (*ExtenderPtr)->GetCategory()
83       Если (!NativeCategories.Contains(Category))
85         Вызывает ExtenderCategories.AddUnique(Category)
90   Объявляет — FAddPropertyParams AddPropertyParams;
91   Вызывает AddPropertyParams.CreateCategoryNodes(bShouldShowSubcategories)
92   Вызывает AddPropertyParams.HideRootObjectNode(true)
94   Вызывает InLayoutBuilder .EditCategory(Category) .AddExternalObjects(Components, EPropertyLocation::Default, AddPropertyParams)
99   Вызывает InLayoutBuilder.SortCategories([ExtenderCategories](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { int32 NativeCategorySortOrder = 1; int32 ExtenderCategorySortOrder = CategoryMap.Num(); for (const TTuple<FName, IDetailCategoryBuilder*>& CategoryPair : CategoryMap) { if (ExtenderCategories.Contains(CategoryPair.Key)) { CategoryPair.Value->SetSortOrder(ExtenderCategorySortOrder); ExtenderCategorySortOrder--; } else { CategoryPair.Value->SetSortOrder(NativeCategorySortOrder); NativeCategorySortOrder++; } } })
```

<a id="sym-807572"></a>

## FDisplayClusterLightCardActorDetails::CustomizeDetails::__anon8fdaa94e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.cpp, строка 70 · function

```
FDisplayClusterLightCardActorDetails::CustomizeDetails::__anon8fdaa94e0102(const IDisplayClusterLightCardActorExtender* Extender)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [ExtenderNameToComponentPair]
71 Возвращает Extender->GetExtenderName() == ExtenderNameToComponentPair.Key
```

<a id="sym-807573"></a>

## FDisplayClusterLightCardActorDetails::CustomizeDetails::__anon8fdaa94e0202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.cpp, строка 100 · function

```
FDisplayClusterLightCardActorDetails::CustomizeDetails::__anon8fdaa94e0202(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 100–116

```
99 Захват лямбды — [ExtenderCategories]
101 Объявляет — int32 NativeCategorySortOrder = 1;
102 Объявляет — int32 ExtenderCategorySortOrder = CategoryMap.Num();
103 Перебор — for (const TTuple<FName, IDetailCategoryBuilder*>& CategoryPair : CategoryMap)
105   Если (ExtenderCategories.Contains(CategoryPair.Key))
107     Вызывает CategoryPair.Value->SetSortOrder(ExtenderCategorySortOrder)
108     Операция — ExtenderCategorySortOrder--
110   Иначе
112     Вызывает CategoryPair.Value->SetSortOrder(NativeCategorySortOrder)
113     Операция — NativeCategorySortOrder++
```

<a id="sym-807574"></a>

## FDisplayClusterLightCardActorDetails::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.h, строка 11 · prototype

```
TSharedRef<IDetailCustomization> FDisplayClusterLightCardActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0808.md#sym-807570)

<a id="sym-807575"></a>

## FDisplayClusterLightCardActorDetails::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DetailCustomizations/DisplayClusterLightCardActorDetails.h, строка 14 · prototype

```
void FDisplayClusterLightCardActorDetails::CustomizeDetails(IDetailLayoutBuilder & InLayoutBuilder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807571)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-807576"></a>

## FDisplayClusterLightCardEditor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 68 · function

```
TSharedRef<IDisplayClusterOperatorApp> FDisplayClusterLightCardEditor::MakeInstance(TSharedRef<IDisplayClusterOperatorViewModel> InViewModel)
```

AST · строки 68–74

```
71 Объявляет — TSharedRef<FDisplayClusterLightCardEditor> Instance = MakeShared<FDisplayClusterLightCardEditor>();
72 Вызывает Instance->Initialize(InViewModel)
73 Возвращает Instance
```

<a id="sym-807577"></a>

## FDisplayClusterLightCardEditor::~FDisplayClusterLightCardEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 76 · function

```
FDisplayClusterLightCardEditor::~FDisplayClusterLightCardEditor()
```

AST · строки 76–96

```
78 Вызывает UnregisterTabSpawners()
80 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActiveRootActorChanged().Remove(ActiveRootActorChangedHandle)
81 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActorsSelectedExternally().Remove(ActorsSelectedExternallyHandle)
82 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
84 Если (GEngine != nullptr)
86   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
87   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
90 Если (OnObjectTransactedHandle.IsValid())
92   Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
95 Вызывает RemoveCompileDelegates()
```

<a id="sym-807578"></a>

## FDisplayClusterLightCardEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 98 · function

```
void FDisplayClusterLightCardEditor::PostUndo(bool bSuccess)
```

AST · строки 98–102

```
100 Вызывает FEditorUndoClient::PostUndo(bSuccess)
101 Вызывает RefreshLabels()
```

<a id="sym-807579"></a>

## FDisplayClusterLightCardEditor::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 104 · function

```
void FDisplayClusterLightCardEditor::PostRedo(bool bSuccess)
```

AST · строки 104–108

```
106 Вызывает FEditorUndoClient::PostRedo(bSuccess)
107 Вызывает RefreshLabels()
```

<a id="sym-807580"></a>

## FDisplayClusterLightCardEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 110 · function

```
void FDisplayClusterLightCardEditor::Initialize(TSharedRef<IDisplayClusterOperatorViewModel> InViewModel)
```

AST · строки 110–136

```
112 Записывает в OperatorViewModel значение InViewModel
114 Записывает в ActiveRootActorChangedHandle значение InViewModel->OnActiveRootActorChanged().AddSP(this, &FDisplayClusterLightCardEditor::OnActiveRootActorChanged)
115 Записывает в ActorsSelectedExternallyHandle значение InViewModel->OnActorsSelectedExternally().AddSP(this, &FDisplayClusterLightCardEditor::OnActorsSelectedExternally)
116 Если (GEngine != nullptr)
118   Вызывает GEngine->OnLevelActorAdded().AddSP(this, &FDisplayClusterLightCardEditor::OnLevelActorAdded)
119   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &FDisplayClusterLightCardEditor::OnLevelActorDeleted)
122 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &FDisplayClusterLightCardEditor::OnObjectTransacted)
124 Вызывает BindCommands()
125 Вызывает RegisterTabSpawners()
126 Вызывает RegisterToolbarExtensions()
127 Вызывает RegisterMenuExtensions()
129 Вызывает BindCompileDelegates()
131 Вызывает RefreshLabels()
133 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-807581"></a>

## FDisplayClusterLightCardEditor::FindAllManagedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 138 · function

```
TArray<AActor * > FDisplayClusterLightCardEditor::FindAllManagedActors() const
```

AST · строки 138–174

```
140 Объявляет — TArray<AActor*> ManagedActors;
141 Если (ActiveRootActor.IsValid())
144   Объявляет — TSet<ADisplayClusterLightCardActor*> RootActorLightCardActors;
145   Вызывает UDisplayClusterBlueprintLib::FindLightCardsForRootActor(ActiveRootActor.Get(), RootActorLightCardActors)
149   Объявляет — TSet<ADisplayClusterChromakeyCardActor*> ChromakeyCardActors;
150   Вызывает UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor(ActiveRootActor.Get(), ChromakeyCardActors)
151   Вызывает RootActorLightCardActors.Append(reinterpret_cast<TSet<ADisplayClusterLightCardActor*>&>(ChromakeyCardActors))
154   Перебор — for (ADisplayClusterLightCardActor* LightCardActor : RootActorLightCardActors)
156     Вызывает ManagedActors.Add(LightCardActor)
160   Если (UWorld* World = ActiveRootActor->GetWorld())
162     Перебор — for (const TWeakObjectPtr<AActor> WeakActor : TActorRange<AActor>(World))
164       Если (WeakActor.IsValid() && !WeakActor->IsA<ADisplayClusterLightCardActor>() && UE::DisplayClusterLightCardEditorUtils::IsManagedActor(WeakActor.Get()))
167         Вызывает ManagedActors.Add(WeakActor.Get())
173 Возвращает ManagedActors
```

<a id="sym-807582"></a>

## FDisplayClusterLightCardEditor::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 176 · function

```
void FDisplayClusterLightCardEditor::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

AST · строки 176–193

```
178 Если (LightCardOutliner)
180   Вызывает LightCardOutliner->SelectActors(ActorsToSelect)
183 Если (ActorsToSelect.Num() > 0)
185   Записывает в SelectedActors значение FObjectEditorUtils::GetTypedWeakObjectPtrs<AActor>(static_cast<TArray<UObject*>>(ActorsToSelect))
187 Иначе
189   Вызывает SelectedActors.Empty()
192 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->ShowDetailsForObjects(*reinterpret_cast<const TArray<UObject*>*>(&ActorsToSelect))
```

<a id="sym-807583"></a>

## FDisplayClusterLightCardEditor::SelectActorProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 195 · function

```
void FDisplayClusterLightCardEditor::SelectActorProxies(const TArray<AActor * > & ActorsToSelect)
```

AST · строки 195–201

```
197 Если (ViewportView)
199   Вызывает ViewportView->GetLightCardEditorViewportClient()->SelectActors(ActorsToSelect)
```

<a id="sym-807584"></a>

## FDisplayClusterLightCardEditor::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 203 · function

```
void FDisplayClusterLightCardEditor::GetSelectedActors(TArray<AActor * > & OutSelectedActors)
```

AST · строки 203–206

```
205 Записывает в OutSelectedActors значение GetSelectedActorsAs<AActor>()
```

<a id="sym-807585"></a>

## FDisplayClusterLightCardEditor::CenterActorInView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 208 · function

```
void FDisplayClusterLightCardEditor::CenterActorInView(AActor * Actor)
```

AST · строки 208–215

```
210 Вызывает check(Actor)
211 Если (ViewportView)
213   Вызывает ViewportView->GetLightCardEditorViewportClient()->CenterActorInView(Actor)
```

<a id="sym-807586"></a>

## FDisplayClusterLightCardEditor::SpawnActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 217 · function

```
AActor * FDisplayClusterLightCardEditor::SpawnActor(TSubclassOf<AActor> InActorClass,const FName & InActorName,const UDisplayClusterLightCardTemplate * InTemplate,ULevel * InLevel,bool bIsPreview)
```

AST · строки 217–273

```
220 Если (!ActiveRootActor.IsValid())
222   Возвращает nullptr
225 Объявляет — const UClass* ClassToUse = InTemplate ? InTemplate->GetClass() : InActorClass.Get();
227 Объявляет — FScopedTransaction Transaction(LOCTEXT("SpawnActorTransactionMessage", "Spawn Actor"));
229 Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
231 Объявляет — FDisplayClusterLightCardEditorHelper::FSpawnActorArgs SpawnArgs;
233 Объявляет — FString ActorNameStr = InActorName.IsNone() ? ClassToUse->GetDisplayNameText().ToString() : InActorName.ToString();
234 Вызывает ActorNameStr.RemoveSpacesInline()
236 Записывает в SpawnArgs.ActorClass значение InActorClass
237 Записывает в SpawnArgs.ActorName значение *ActorNameStr
238 Записывает в SpawnArgs.RootActor значение ActiveRootActor.Get()
239 Записывает в SpawnArgs.Template значение InTemplate
240 Записывает в SpawnArgs.Level значение InLevel
241 Записывает в SpawnArgs.AddLightCardArgs.LabelConfiguration.bVisible значение Settings->bDisplayLightCardLabels
242 Записывает в SpawnArgs.AddLightCardArgs.LabelConfiguration.Scale значение Settings->LightCardLabelScale
243 Записывает в SpawnArgs.AddLightCardArgs.LabelConfiguration.LabelFlags значение Settings->LightCardLabelFlags
244 Записывает в SpawnArgs.AddLightCardArgs.LabelConfiguration.RootActor значение ActiveRootActor.Get()
246 Если (ViewportView.IsValid())
248   Записывает в SpawnArgs.ProjectionMode значение ViewportView->GetLightCardEditorViewportClient()->GetProjectionMode()
252 Объявляет — AActor* NewActor = FDisplayClusterLightCardEditorHelper::SpawnStageActor(MoveTemp(SpawnArgs));
253 Вызывает check(NewActor)
255 Вызывает RefreshPreviewStageActor(NewActor)
257 Если (!bIsPreview)
259   Если (InTemplate)
262     Объявляет — FDisplayClusterLightCardEditorRecentItem RecentlyPlacedItem;
263     Записывает в RecentlyPlacedItem.ObjectPath значение const_cast<UDisplayClusterLightCardTemplate*>(InTemplate)
264     Записывает в RecentlyPlacedItem.ItemType значение FDisplayClusterLightCardEditorRecentItem::Type_LightCardTemplate
266     Вызывает AddRecentlyPlacedItem(MoveTemp(RecentlyPlacedItem))
269   Вызывает SelectActors({ NewActor })
272 Возвращает NewActor
```

<a id="sym-807587"></a>

## FDisplayClusterLightCardEditor::SpawnActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 275 · function

```
AActor * FDisplayClusterLightCardEditor::SpawnActor(const UDisplayClusterLightCardTemplate * InTemplate,ULevel * InLevel,bool bIsPreview)
```

Возвращает результат SpawnActor с аргументами nullptr, NAME_None, InTemplate, InLevel, bIsPreview. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает SpawnActor(nullptr, NAME_None, InTemplate, InLevel, bIsPreview)
```

<a id="sym-807588"></a>

## FDisplayClusterLightCardEditor::AddNewLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 280 · function

```
ADisplayClusterLightCardActor * FDisplayClusterLightCardEditor::AddNewLightCard()
```

AST · строки 280–308

```
282 Вызывает check(ActiveRootActor.IsValid())
284 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewLightCardTransactionMessage", "Add New Light Card"));
286 Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
287 Объявляет — const UDisplayClusterLightCardTemplate* Template = Settings->DefaultLightCardTemplate.LoadSynchronous();
289 Если (ADisplayClusterLightCardActor* NewLightCard = SpawnActorAs<ADisplayClusterLightCardActor>(TEXT("LightCard"), Template))
291   Если (!Template)
294     Вызывает CenterActorInView(NewLightCard)
297   Объявляет — FDisplayClusterLightCardEditorRecentItem RecentlyPlacedItem;
298   Записывает в RecentlyPlacedItem.ObjectPath значение NewLightCard->GetClass()
299   Записывает в RecentlyPlacedItem.ItemType значение FDisplayClusterLightCardEditorRecentItem::Type_LightCard
301   Вызывает AddRecentlyPlacedItem(MoveTemp(RecentlyPlacedItem))
302   Вызывает SelectActors({NewLightCard})
304   Возвращает NewLightCard
307 Возвращает nullptr
```

<a id="sym-807589"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 310 · function

```
void FDisplayClusterLightCardEditor::AddExistingLightCard()
```

AST · строки 310–416

```
312 Объявляет — TSharedPtr<SWindow> PickerWindow;
313 Объявляет — TWeakObjectPtr<ADisplayClusterLightCardActor> SelectedActorPtr;
314 Объявляет — bool bFinished = false;
316 Объявляет — const TSharedRef<SWidget> ActorPicker = PropertyCustomizationHelpers::MakeActorPickerWithMenu( nullptr, false, FOnShouldFilterActor::CreateLambda([&](const AActor* const InActor) -> bool // ActorFilter { const bool IsAllowed = InActor != nullptr && !InActor->IsChildActor() && InActor->IsA<ADisplayClusterLightCardActor>() && !InActor->GetClass()->HasAnyClassFlags(CLASS_Interface) && !InActor->IsA<ADisplayClusterRootActor>(); return IsAllowed; }), FOnActorSelected::CreateLambda([&](AActor* InActor) -> void // OnSet { SelectedActorPtr = Cast<ADisplayClusterLightCardActor>(InActor); }), FSimpleDelegate::CreateLambda([&]() -> void // OnClose { }), FSimpleDelegate::CreateLambda([&]() -> void // OnUseSelected { if (ADisplayClusterLightCardActor* Selection = Cast<ADisplayClusterLightCardActor>(GEditor->GetSelectedActors()->GetTop(ADisplayClusterLightCardActor::StaticClass()))) { SelectedActorPtr = Selection; } }));
341 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("AddExistingLightCard", "Select an existing Light Card actor")) .ClientSize(FVector2D(500, 525)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SWizard) .FinishButtonText(LOCTEXT("FinishAddingExistingLightCard", "Add Actor")) .OnCanceled(FSimpleDelegate::CreateLambda([&]() { if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } })) .OnFinished(FSimpleDelegate::CreateLambda([&]() { bFinished = true; if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } })) .CanFinish(TAttribute<bool>::CreateLambda([&]() { return SelectedActorPtr.IsValid(); })) .ShowPageList(false) +SWizard::Page() .CanShow(true) [ SNew(SBorder) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ ActorPicker ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) .Padding(0.f, 8.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Text_Lambda([&] { const FString Result = FString::Printf(TEXT("Selected Actor: %s"), SelectedActorPtr.IsValid() ? *SelectedActorPtr->GetActorLabel() : TEXT("")); return FText::FromString(Result); }) ] ] ] ] ]
405 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
406 Если (bFinished && SelectedActorPtr.IsValid())
408   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddExistingLightCardTransactionMessage", "Add Existing Light Card"));
410   Объявляет — TArray<ADisplayClusterLightCardActor*> LightCards { SelectedActorPtr.Get() };
411   Вызывает AddLightCardsToActor(LightCards)
414 Вызывает PickerWindow.Reset()
415 Вызывает SelectedActorPtr.Reset()
```

<a id="sym-807590"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 320 · function

```
bool FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080102(const AActor* const InActor)
```

Лямбда AST · строки 320–325

```
319 Захват лямбды — [&]
321 Объявляет — const bool IsAllowed = InActor != nullptr && !InActor->IsChildActor() && InActor->IsA<ADisplayClusterLightCardActor>() && !InActor->GetClass()->HasAnyClassFlags(CLASS_Interface) && !InActor->IsA<ADisplayClusterRootActor>();
324 Возвращает IsAllowed
```

<a id="sym-807591"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 327 · function

```
void FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080202(AActor* InActor)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&]
328 Записывает в SelectedActorPtr значение Cast<ADisplayClusterLightCardActor>(InActor)
```

<a id="sym-807592"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 331 · function

```
void FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080302()
```

Лямбда AST · строки 331–332

```
330 Захват лямбды — [&]
331 Пустое тело функции.
```

<a id="sym-807593"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 334 · function

```
void FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080402()
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — [&]
335 Если (ADisplayClusterLightCardActor* Selection = Cast<ADisplayClusterLightCardActor>(GEditor->GetSelectedActors()->GetTop(ADisplayClusterLightCardActor::StaticClass())))
337   Записывает в SelectedActorPtr значение Selection
```

<a id="sym-807594"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 352 · function

```
FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080502()
```

Лямбда AST · строки 352–357

```
351 Захват лямбды — [&]
353 Если (PickerWindow.IsValid())
355   Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-807595"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 359 · function

```
FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080602()
```

Лямбда AST · строки 359–365

```
358 Захват лямбды — [&]
360 Записывает в bFinished значение true
361 Если (PickerWindow.IsValid())
363   Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-807596"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 367 · function

```
FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080702()
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&]
368 Возвращает SelectedActorPtr.IsValid()
```

<a id="sym-807597"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 394 · function

```
FDisplayClusterLightCardEditor::AddExistingLightCard::__anon015f4c080802
```

Лямбда AST · строки 394–398

```
393 Захват лямбды — [&]
395 Объявляет — const FString Result = FString::Printf(TEXT("Selected Actor: %s"), SelectedActorPtr.IsValid() ? *SelectedActorPtr->GetActorLabel() : TEXT(""));
397 Возвращает FText::FromString(Result)
```

<a id="sym-807598"></a>

## FDisplayClusterLightCardEditor::AddNewFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 418 · function

```
ADisplayClusterLightCardActor * FDisplayClusterLightCardEditor::AddNewFlag()
```

AST · строки 418–449

```
420 Вызывает check(ActiveRootActor.IsValid())
422 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewFlagTransactionMessage", "Add New Flag"));
424 Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
425 Объявляет — const UDisplayClusterLightCardTemplate* Template = Settings->DefaultFlagTemplate.LoadSynchronous();
427 Если (ADisplayClusterLightCardActor* NewLightCard = SpawnActorAs<ADisplayClusterLightCardActor>(TEXT("Flag"), Template))
429   Если (!Template)
431     Записывает в NewLightCard->Color значение FLinearColor(0.f, 0.f, 0.f)
434     Вызывает CenterActorInView(NewLightCard)
437   Вызывает NewLightCard->SetIsLightCardFlag(true)
439   Объявляет — FDisplayClusterLightCardEditorRecentItem RecentlyPlacedItem;
440   Записывает в RecentlyPlacedItem.ObjectPath значение NewLightCard->GetClass()
441   Записывает в RecentlyPlacedItem.ItemType значение FDisplayClusterLightCardEditorRecentItem::Type_Flag
443   Вызывает AddRecentlyPlacedItem(MoveTemp(RecentlyPlacedItem))
444   Вызывает SelectActors({NewLightCard})
445   Возвращает NewLightCard
448 Возвращает nullptr
```

<a id="sym-807599"></a>

## FDisplayClusterLightCardEditor::AddNewDynamic

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 451 · function

```
AActor * FDisplayClusterLightCardEditor::AddNewDynamic(UClass * InClass)
```

AST · строки 451–471

```
453 Вызывает check(ActiveRootActor.IsValid())
455 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewActorMessage", "Add New Actor"));
457 Если (AActor* NewActor = SpawnActor(InClass))
459   Вызывает CenterActorInView(NewActor)
461   Объявляет — FDisplayClusterLightCardEditorRecentItem RecentlyPlacedItem;
462   Записывает в RecentlyPlacedItem.ObjectPath значение NewActor->GetClass()
463   Записывает в RecentlyPlacedItem.ItemType значение FDisplayClusterLightCardEditorRecentItem::Type_Dynamic
465   Вызывает AddRecentlyPlacedItem(MoveTemp(RecentlyPlacedItem))
466   Вызывает SelectActors({NewActor})
467   Возвращает NewActor
470 Возвращает nullptr
```

<a id="sym-807600"></a>

## FDisplayClusterLightCardEditor::AddLightCardsToActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 473 · function

```
void FDisplayClusterLightCardEditor::AddLightCardsToActor(const TArray<ADisplayClusterLightCardActor * > & LightCards)
```

AST · строки 473–491

```
475 Если (ActiveRootActor.IsValid())
477   Объявляет — FDisplayClusterLightCardEditorHelper::FAddLightCardArgs AddLightCardArgs;
478   Записывает в AddLightCardArgs.LabelConfiguration.bVisible значение ShouldShowLightCardLabels()
479   Записывает в AddLightCardArgs.LabelConfiguration.Scale значение *GetLightCardLabelScale()
480   Записывает в AddLightCardArgs.LabelConfiguration.LabelFlags значение GetLightCardLabelFlags()
481   Записывает в AddLightCardArgs.LabelConfiguration.RootActor значение ActiveRootActor.Get()
483   Вызывает FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor(LightCards, ActiveRootActor.Get(), MoveTemp(AddLightCardArgs))
485   Перебор — for (ADisplayClusterLightCardActor* LightCard : LightCards)
487     Вызывает check(LightCard)
488     Вызывает RefreshPreviewStageActor(LightCard)
```

<a id="sym-807601"></a>

## FDisplayClusterLightCardEditor::CanAddNewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 493 · function

```
bool FDisplayClusterLightCardEditor::CanAddNewActor() const
```

Возвращает результат CanAddNewActor с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает CanAddNewActor(nullptr)
```

<a id="sym-807602"></a>

## FDisplayClusterLightCardEditor::CanAddNewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 498 · function

```
bool FDisplayClusterLightCardEditor::CanAddNewActor(UClass * InClass) const
```

AST · строки 498–509

```
500 Объявляет — bool bClassAllowed = true;
501 Если (InClass && InClass->IsChildOf(ADisplayClusterChromakeyCardActor::StaticClass()))
504   Записывает в bClassAllowed значение !ViewportView.IsValid() || ViewportView->GetLightCardEditorViewportClient()->GetProjectionMode() != EDisplayClusterMeshProjectionType::UV
508 Возвращает bClassAllowed && ActiveRootActor.IsValid() && ActiveRootActor->GetWorld() != nullptr
```

<a id="sym-807603"></a>

## FDisplayClusterLightCardEditor::CutSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 511 · function

```
void FDisplayClusterLightCardEditor::CutSelectedActors()
```

Передаёт управление CopySelectedActors с аргументами /* bShouldCut */ true. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает CopySelectedActors(/* bShouldCut */ true)
```

<a id="sym-807604"></a>

## FDisplayClusterLightCardEditor::CanCutSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 516 · function

```
bool FDisplayClusterLightCardEditor::CanCutSelectedActors()
```

AST · строки 516–525

```
518 Если (LightCardOutliner.IsValid() && LightCardOutliner->CanCutSelectedFolder())
521   Возвращает true
524 Возвращает CanCopySelectedActors() && CanRemoveSelectedActors()
```

<a id="sym-807605"></a>

## FDisplayClusterLightCardEditor::CopySelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 527 · function

```
void FDisplayClusterLightCardEditor::CopySelectedActors(bool bShouldCut)
```

AST · строки 527–586

```
529 Объявляет — const FText TransactionText = bShouldCut ? LOCTEXT("CutItemsTransactionMessage", "Cut Selected Items") : LOCTEXT("CopyItemsTransactionMessage", "Copy Selected Items");
530 Объявляет — FScopedTransaction Transaction(TransactionText);
532 Если (DoOutlinerFoldersNeedEditorDelegates())
535   Если (bShouldCut)
537     Вызывает FEditorDelegates::OnEditCutActorsBegin.Broadcast()
538     Вызывает FEditorDelegates::OnEditCutActorsEnd.Broadcast()
540   Иначе
542     Вызывает FEditorDelegates::OnEditCopyActorsBegin.Broadcast()
543     Вызывает FEditorDelegates::OnEditCopyActorsEnd.Broadcast()
546   Завершает вызов без значения
549 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
551 Объявляет — const bool bNoteSelectionChange = false;
552 Объявляет — const bool bDeselectBSPSurfs = true;
553 Объявляет — const bool bWarnAboutManyActors = false;
554 Вызывает GEditor->SelectNone(bNoteSelectionChange, bDeselectBSPSurfs, bWarnAboutManyActors)
556 Перебор — for (const TWeakObjectPtr<AActor>& LightCard : SelectedActors)
558   Объявляет — const bool bInSelected = true;
559   Объявляет — const bool bNotify = false;
560   Объявляет — const bool bSelectEvenIfHidden = true;
561   Вызывает GEditor->SelectActor(LightCard.Get(), bInSelected, bNotify, bSelectEvenIfHidden)
564 Объявляет — const bool bIsMove = false;
565 Объявляет — const bool bWarnAboutReferences = false;
567 Если (bShouldCut)
569   Вызывает FEditorDelegates::OnEditCutActorsBegin.Broadcast()
571 Иначе
573   Вызывает FEditorDelegates::OnEditCopyActorsBegin.Broadcast()
576 Вызывает GEditor->CopySelectedActorsToClipboard(EditorWorld, bShouldCut, bIsMove, bWarnAboutReferences)
578 Если (bShouldCut)
580   Вызывает FEditorDelegates::OnEditCutActorsEnd.Broadcast()
582 Иначе
584   Вызывает FEditorDelegates::OnEditCopyActorsEnd.Broadcast()
```

<a id="sym-807606"></a>

## FDisplayClusterLightCardEditor::CanCopySelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 588 · function

```
bool FDisplayClusterLightCardEditor::CanCopySelectedActors() const
```

AST · строки 588–597

```
590 Если (LightCardOutliner.IsValid() && LightCardOutliner->CanCopySelectedFolder())
593   Возвращает true
596 Возвращает SelectedActors.Num() > 0
```

<a id="sym-807607"></a>

## FDisplayClusterLightCardEditor::PasteActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 599 · function

```
TArray<AActor * > FDisplayClusterLightCardEditor::PasteActors()
```

AST · строки 599–639

```
601 Если (DoOutlinerFoldersNeedEditorDelegates() && LightCardOutliner->CanPasteSelectedFolder())
604   Вызывает FEditorDelegates::OnEditPasteActorsBegin.Broadcast()
605   Вызывает FEditorDelegates::OnEditPasteActorsEnd.Broadcast()
606   Возвращает {}
609 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
611 Вызывает FEditorDelegates::OnEditPasteActorsBegin.Broadcast()
612 Вызывает GEditor->PasteSelectedActorsFromClipboard(EditorWorld, LOCTEXT("PasteItemsTransactionMessage", "Paste Items"), EPasteTo::PT_OriginalLocation)
613 Вызывает FEditorDelegates::OnEditPasteActorsEnd.Broadcast()
615 Объявляет — TArray<AActor*> PastedActors;
616 Объявляет — TArray<ADisplayClusterLightCardActor*> PastedLightCards;
617 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
619   Если (AActor* Actor = Cast<AActor>(*It))
621     Если (!Actor->Implements<UDisplayClusterStageActor>())
623       Переходит к следующей итерации — continue;
626     Вызывает PastedActors.Add(Actor)
628     Если (ADisplayClusterLightCardActor* LightCard = Cast<ADisplayClusterLightCardActor>(Actor))
630       Вызывает PastedLightCards.Add(LightCard)
635 Вызывает AddLightCardsToActor(PastedLightCards)
636 Вызывает SelectActors(PastedActors)
638 Возвращает PastedActors
```

<a id="sym-807608"></a>

## FDisplayClusterLightCardEditor::CanPasteActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 641 · function

```
bool FDisplayClusterLightCardEditor::CanPasteActors() const
```

AST · строки 641–651

```
643 Если (LightCardOutliner.IsValid() && LightCardOutliner->CanPasteSelectedFolder())
646   Возвращает true
649 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
650 Возвращает GEditor->CanPasteSelectedActorsFromClipboard(EditorWorld)
```

<a id="sym-807609"></a>

## FDisplayClusterLightCardEditor::DuplicateSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 653 · function

```
void FDisplayClusterLightCardEditor::DuplicateSelectedActors()
```

AST · строки 653–697

```
655 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateItemsTransactionMessage", "Duplicate Selected Items"));
657 Если (DoOutlinerFoldersNeedEditorDelegates())
660   Вызывает FEditorDelegates::OnDuplicateActorsBegin.Broadcast()
661   Вызывает FEditorDelegates::OnDuplicateActorsEnd.Broadcast()
662   Завершает вызов без значения
665 Вызывает FEditorDelegates::OnDuplicateActorsBegin.Broadcast()
667 Объявляет — const UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
669 Объявляет — TArray<AActor*> NewActors;
670 Объявляет — TArray<ADisplayClusterLightCardActor*> DuplicatedLightCards;
671 Вызывает GUnrealEd->DuplicateActors(GetSelectedActorsAs<AActor>(), NewActors, EditorWorld->GetCurrentLevel(), FVector())
673 Перебор — for (AActor* Actor : NewActors)
675   Если (!Actor->Implements<UDisplayClusterStageActor>())
677     Переходит к следующей итерации — continue;
680   Объявляет — IDisplayClusterStageActor* StageActor = CastChecked<IDisplayClusterStageActor>(Actor);
683   Объявляет — const float AngleOffset = FMath::RadiansToDegrees(10.0f / FMath::Max(StageActor->GetDistanceFromCenter(), 1.0f));
684   Вызывает StageActor->SetLatitude(StageActor->GetLatitude() - AngleOffset)
685   Вызывает StageActor->SetLongitude(StageActor->GetLongitude() + AngleOffset)
687   Если (ADisplayClusterLightCardActor* LightCard = Cast<ADisplayClusterLightCardActor>(Actor))
689     Вызывает DuplicatedLightCards.Add(LightCard)
693 Вызывает FEditorDelegates::OnDuplicateActorsEnd.Broadcast()
695 Вызывает AddLightCardsToActor(DuplicatedLightCards)
696 Вызывает SelectActors(NewActors)
```

<a id="sym-807610"></a>

## FDisplayClusterLightCardEditor::CanDuplicateSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 699 · function

```
bool FDisplayClusterLightCardEditor::CanDuplicateSelectedActors() const
```

Возвращает результат CanCopySelectedActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает CanCopySelectedActors()
```

<a id="sym-807611"></a>

## FDisplayClusterLightCardEditor::RenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 704 · function

```
void FDisplayClusterLightCardEditor::RenameSelectedItem()
```

AST · строки 704–710

```
706 Если (LightCardOutliner.IsValid())
708   Возвращает LightCardOutliner->RenameSelectedItem()
```

<a id="sym-807612"></a>

## FDisplayClusterLightCardEditor::CanRenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 712 · function

```
bool FDisplayClusterLightCardEditor::CanRenameSelectedItem() const
```

AST · строки 712–720

```
714 Если (LightCardOutliner.IsValid())
716   Возвращает LightCardOutliner->CanRenameSelectedItem()
719 Возвращает false
```

<a id="sym-807613"></a>

## FDisplayClusterLightCardEditor::RemoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 722 · function

```
void FDisplayClusterLightCardEditor::RemoveSelectedActors(bool bDeleteLightCardActor)
```

Передаёт управление RemoveActors с аргументами SelectedActors, bDeleteLightCardActor. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает RemoveActors(SelectedActors, bDeleteLightCardActor)
```

<a id="sym-807614"></a>

## FDisplayClusterLightCardEditor::RemoveActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 727 · function

```
void FDisplayClusterLightCardEditor::RemoveActors(const TArray<TWeakObjectPtr<AActor>> & InActorsToRemove,bool bDeleteActors)
```

AST · строки 727–822

```
730 Если (DoOutlinerFoldersNeedEditorDelegates())
733   Вызывает FEditorDelegates::OnDeleteActorsBegin.Broadcast()
734   Вызывает FEditorDelegates::OnDeleteActorsEnd.Broadcast()
735   Завершает вызов без значения
738 Если (InActorsToRemove.Num() == 0)
740   Завершает вызов без значения
743 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveItemsTransactionMessage", "Remove Item(s)"));
745 Объявляет — USelection* EdSelectionManager = GEditor->GetSelectedActors();
746 Объявляет — UWorld* WorldToUse = nullptr;
748 Если (bDeleteActors)
750   Вызывает EdSelectionManager->BeginBatchSelectOperation()
751   Вызывает EdSelectionManager->Modify()
752   Вызывает EdSelectionManager->DeselectAll()
755 Если (ActiveRootActor.IsValid())
757   Объявляет — UDisplayClusterConfigurationData* ConfigData = ActiveRootActor->GetConfigData();
758   Вызывает ConfigData->Modify()
760   Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& RootActorLightCards = ConfigData->StageSettings.Lightcard.ShowOnlyList;
762   Перебор — for (const TWeakObjectPtr<AActor>& Actor : InActorsToRemove)
764     Если (ADisplayClusterLightCardActor* LightCard = Cast<ADisplayClusterLightCardActor>(Actor.Get()))
766       Вызывает RootActorLightCards.Actors.RemoveAll([&](const TSoftObjectPtr<AActor>& InActor) { return InActor.Get() == LightCard; })
771       Вызывает LightCard->RemoveFromRootActor()
773       Если (!bDeleteActors)
777         Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
778         Объявляет — TArray<FName> LightCardLayerNames = LightCard->Layers;
779         Перебор — for (const FName& LightCardLayerName : LightCardLayerNames)
781           Если (RootActorLightCards.ActorLayers.ContainsByPredicate([&](const FActorLayer& LightCardLayer) { return LightCardLayer.Name == LightCardLayerName; }))
786             Вызывает LayersSubsystem->RemoveActorFromLayer(LightCard, LightCardLayerName)
790         Объявляет — FDisplayClusterLabelConfiguration LabelArgs;
792         Записывает в LabelArgs.bVisible значение false
793         Записывает в LabelArgs.Scale значение *GetLightCardLabelScale()
794         Записывает в LabelArgs.RootActor значение ActiveRootActor.Get()
795         Записывает в LabelArgs.LabelFlags значение GetLightCardLabelFlags()
797         Вызывает LightCard->ShowLightCardLabel(MoveTemp(LabelArgs))
801     Если (bDeleteActors)
803       Записывает в WorldToUse значение Actor->GetWorld()
804       Вызывает GEditor->SelectActor(Actor.Get(), /*bSelect =*/true, /*bNotifyForActor =*/false, /*bSelectEvenIfHidden =*/true)
809 Если (bDeleteActors)
811   Вызывает EdSelectionManager->EndBatchSelectOperation()
813   Если (WorldToUse)
815     Вызывает FEditorDelegates::OnDeleteActorsBegin.Broadcast()
816     Вызывает GEditor->edactDeleteSelected(WorldToUse)
817     Вызывает FEditorDelegates::OnDeleteActorsEnd.Broadcast()
821 Вызывает RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::StageActor)
```

<a id="sym-807615"></a>

## FDisplayClusterLightCardEditor::RemoveActors::__anon015f4c080902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 767 · function

```
FDisplayClusterLightCardEditor::RemoveActors::__anon015f4c080902(const TSoftObjectPtr<AActor>& InActor)
```

Лямбда AST · строки 767–769

```
766 Захват лямбды — [&]
768 Возвращает InActor.Get() == LightCard
```

<a id="sym-807616"></a>

## FDisplayClusterLightCardEditor::RemoveActors::__anon015f4c080a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 782 · function

```
FDisplayClusterLightCardEditor::RemoveActors::__anon015f4c080a02(const FActorLayer& LightCardLayer)
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — [&]
783 Возвращает LightCardLayer.Name == LightCardLayerName
```

<a id="sym-807617"></a>

## FDisplayClusterLightCardEditor::CanRemoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 824 · function

```
bool FDisplayClusterLightCardEditor::CanRemoveSelectedActors() const
```

AST · строки 824–841

```
826 Если (LightCardOutliner.IsValid() && LightCardOutliner->CanDeleteSelectedFolder())
829   Возвращает true
832 Перебор — for (const TWeakObjectPtr<AActor>& Actor : SelectedActors)
834   Если (Actor.IsValid())
836     Возвращает true
840 Возвращает false
```

<a id="sym-807618"></a>

## FDisplayClusterLightCardEditor::CanRemoveSelectedLightCardFromActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 843 · function

```
bool FDisplayClusterLightCardEditor::CanRemoveSelectedLightCardFromActor() const
```

AST · строки 843–854

```
845 Перебор — for (const TWeakObjectPtr<AActor>& Actor : SelectedActors)
847   Если (Actor.IsValid() && Actor->IsA<ADisplayClusterLightCardActor>())
849     Возвращает true
853 Возвращает false
```

<a id="sym-807619"></a>

## FDisplayClusterLightCardEditor::CreateLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 856 · function

```
void FDisplayClusterLightCardEditor::CreateLightCardTemplate()
```

AST · строки 856–917

```
858 Объявляет — TArray<ADisplayClusterLightCardActor*> SelectedLightCardActors = GetSelectedActorsAs<ADisplayClusterLightCardActor>();
860 Вызывает check(SelectedLightCardActors.Num() == 1)
861 Объявляет — const ADisplayClusterLightCardActor* LightCardActor = SelectedLightCardActors[0];
863 Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
864 Объявляет — FString DefaultPath = Settings->LightCardTemplateDefaultPath.Path;
865 Если (DefaultPath.IsEmpty())
867   Записывает в DefaultPath значение TEXT("/Game")
870 Объявляет — FString DefaultAssetName = LightCardActor->GetActorLabel();
871 Вызывает DefaultAssetName.RemoveSpacesInline()
872 Если (!DefaultAssetName.EndsWith(TEXT("Template")))
874   Обновляет DefaultAssetName операцией += с TEXT("Template")
877 Объявляет — FString PackageName;
878 Объявляет — bool FilenameValid = false;
879 Цикл с условием — while (!FilenameValid)
881   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
883   Записывает в SaveAssetDialogConfig.DefaultPath значение MoveTemp(DefaultPath)
884   Записывает в SaveAssetDialogConfig.DefaultAssetName значение MoveTemp(DefaultAssetName)
885   Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UDisplayClusterLightCardTemplate::StaticClass()->GetClassPathName())
886   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
887   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
890   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
891   Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
893   Если (SaveObjectPath.IsEmpty())
895     Завершает вызов без значения
898   Записывает в PackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
900   Объявляет — FText OutError;
901   Записывает в FilenameValid значение FFileHelper::IsFilenameValidForSaving(PackageName, OutError)
904 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
905 Объявляет — UPackage* AssetPackage = CreatePackage(*PackageName);
906 Вызывает check(AssetPackage)
908 Объявляет — const EObjectFlags Flags = RF_Public | RF_Standalone;
909 Объявляет — UDisplayClusterLightCardTemplate* Template = NewObject<UDisplayClusterLightCardTemplate>(AssetPackage, FName(*NewAssetName), Flags);
910 Записывает в Template->LightCardActor значение CastChecked<ADisplayClusterLightCardActor>(StaticDuplicateObject(LightCardActor, Template))
912 Вызывает FAssetRegistryModule::AssetCreated(Template)
914 Вызывает AssetPackage->MarkPackageDirty()
916 Вызывает FEditorFileUtils::PromptForCheckoutAndSave({AssetPackage}, true, false)
```

<a id="sym-807620"></a>

## FDisplayClusterLightCardEditor::CanCreateLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 919 · function

```
bool FDisplayClusterLightCardEditor::CanCreateLightCardTemplate() const
```

AST · строки 919–923

```
921 Объявляет — const TArray<ADisplayClusterLightCardActor*> SelectedLightCards = GetSelectedActorsAs<ADisplayClusterLightCardActor>();
922 Возвращает SelectedLightCards.Num() == 1
```

<a id="sym-807621"></a>

## FDisplayClusterLightCardEditor::ToggleLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 925 · function

```
void FDisplayClusterLightCardEditor::ToggleLightCardLabels()
```

AST · строки 925–928

```
927 Вызывает ShowLightCardLabels(!ShouldShowLightCardLabels())
```

<a id="sym-807622"></a>

## FDisplayClusterLightCardEditor::ShowLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 930 · function

```
void FDisplayClusterLightCardEditor::ShowLightCardLabels(bool bVisible)
```

AST · строки 930–950

```
932 Если (!GetActiveRootActor().IsValid())
934   Завершает вызов без значения
937 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleLightCardLabelsTransactionMessage", "Toggle Light Card Labels"), !GIsTransacting);
939 Объявляет — IDisplayClusterLightCardEditor& LightCardEditorModule = FModuleManager::GetModuleChecked<IDisplayClusterLightCardEditor>(IDisplayClusterLightCardEditor::ModuleName);
941 Объявляет — IDisplayClusterLightCardEditor::FLabelArgs Args;
942 Записывает в Args.bVisible значение bVisible
943 Записывает в Args.LabelFlags значение GetLightCardLabelFlags()
944 Записывает в Args.Scale значение *GetLightCardLabelScale()
945 Записывает в Args.RootActor значение GetActiveRootActor().Get()
947 Вызывает LightCardEditorModule.ShowLabels(MoveTemp(Args))
949 Вызывает RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::StageActor)
```

<a id="sym-807623"></a>

## FDisplayClusterLightCardEditor::ShouldShowLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 952 · function

```
bool FDisplayClusterLightCardEditor::ShouldShowLightCardLabels() const
```

AST · строки 952–955

```
954 Возвращает GetDefault<UDisplayClusterLightCardEditorProjectSettings>()->bDisplayLightCardLabels
```

<a id="sym-807624"></a>

## FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 957 · function

```
void FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag(EDisplayClusterLabelFlags InFlag)
```

AST · строки 957–960

```
959 Вызывает SaveLightCardLabelFlags(GetLightCardLabelFlags() ^ InFlag)
```

<a id="sym-807625"></a>

## FDisplayClusterLightCardEditor::SaveLightCardLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 962 · function

```
void FDisplayClusterLightCardEditor::SaveLightCardLabelFlags(EDisplayClusterLabelFlags InFlags)
```

AST · строки 962–966

```
964 Записывает в GetMutableDefault<UDisplayClusterLightCardEditorProjectSettings>()->LightCardLabelFlags значение InFlags
965 Вызывает ShowLightCardLabels(ShouldShowLightCardLabels())
```

<a id="sym-807626"></a>

## FDisplayClusterLightCardEditor::LightCardLabelHasFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 968 · function

```
bool FDisplayClusterLightCardEditor::LightCardLabelHasFlag(EDisplayClusterLabelFlags FlagToCheck) const
```

AST · строки 968–971

```
970 Возвращает EnumHasAnyFlags(GetLightCardLabelFlags(), FlagToCheck)
```

<a id="sym-807627"></a>

## FDisplayClusterLightCardEditor::LightCardLabelDoesNotHaveFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 973 · function

```
bool FDisplayClusterLightCardEditor::LightCardLabelDoesNotHaveFlag(EDisplayClusterLabelFlags FlagToCheck) const
```

AST · строки 973–976

```
975 Возвращает !LightCardLabelHasFlag(FlagToCheck)
```

<a id="sym-807628"></a>

## FDisplayClusterLightCardEditor::GetLightCardLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 978 · function

```
EDisplayClusterLabelFlags FDisplayClusterLightCardEditor::GetLightCardLabelFlags() const
```

AST · строки 978–981

```
980 Возвращает GetDefault<UDisplayClusterLightCardEditorProjectSettings>()->LightCardLabelFlags
```

<a id="sym-807629"></a>

## FDisplayClusterLightCardEditor::GetLightCardLabelScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 983 · function

```
TOptional<float> FDisplayClusterLightCardEditor::GetLightCardLabelScale() const
```

AST · строки 983–986

```
985 Возвращает GetDefault<UDisplayClusterLightCardEditorProjectSettings>()->LightCardLabelScale
```

<a id="sym-807630"></a>

## FDisplayClusterLightCardEditor::SetLightCardLabelScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 988 · function

```
void FDisplayClusterLightCardEditor::SetLightCardLabelScale(float NewValue)
```

AST · строки 988–1006

```
990 Если (!GetActiveRootActor().IsValid())
992   Завершает вызов без значения
995 Объявляет — FScopedTransaction Transaction(LOCTEXT("ScaleLightCardLabelsTransactionMessage", "Scale Light Card Labels"), !GIsTransacting);
997 Объявляет — IDisplayClusterLightCardEditor& LightCardEditorModule = FModuleManager::GetModuleChecked<IDisplayClusterLightCardEditor>(IDisplayClusterLightCardEditor::ModuleName);
999 Объявляет — IDisplayClusterLightCardEditor::FLabelArgs Args;
1000 Записывает в Args.bVisible значение ShouldShowLightCardLabels()
1001 Записывает в Args.Scale значение NewValue
1002 Записывает в Args.LabelFlags значение GetLightCardLabelFlags()
1003 Записывает в Args.RootActor значение GetActiveRootActor().Get()
1005 Вызывает LightCardEditorModule.ShowLabels(MoveTemp(Args))
```

<a id="sym-807631"></a>

## FDisplayClusterLightCardEditor::ShowIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1008 · function

```
void FDisplayClusterLightCardEditor::ShowIcons(bool bVisible)
```

AST · строки 1008–1014

```
1010 Объявляет — UDisplayClusterLightCardEditorSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorSettings>();
1011 Записывает в Settings->bDisplayIcons значение bVisible
1012 Вызывает Settings->PostEditChange()
1013 Вызывает Settings->SaveConfig()
```

<a id="sym-807632"></a>

## FDisplayClusterLightCardEditor::ShouldShowIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1016 · function

```
bool FDisplayClusterLightCardEditor::ShouldShowIcons() const
```

AST · строки 1016–1019

```
1018 Возвращает GetDefault<UDisplayClusterLightCardEditorSettings>()->bDisplayIcons
```

<a id="sym-807633"></a>

## FDisplayClusterLightCardEditor::GetIconScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1021 · function

```
TOptional<float> FDisplayClusterLightCardEditor::GetIconScale() const
```

AST · строки 1021–1024

```
1023 Возвращает GetDefault<UDisplayClusterLightCardEditorSettings>()->IconScale
```

<a id="sym-807634"></a>

## FDisplayClusterLightCardEditor::SetIconScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1026 · function

```
void FDisplayClusterLightCardEditor::SetIconScale(float NewValue)
```

AST · строки 1026–1032

```
1028 Объявляет — UDisplayClusterLightCardEditorSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorSettings>();
1029 Записывает в Settings->IconScale значение NewValue
1030 Вызывает Settings->PostEditChange()
1031 Вызывает Settings->SaveConfig()
```

<a id="sym-807635"></a>

## FDisplayClusterLightCardEditor::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1034 · function

```
void FDisplayClusterLightCardEditor::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

AST · строки 1034–1061

```
1036 Если (NewRootActor == ActiveRootActor.GetEvenIfUnreachable())
1038   Завершает вызов без значения
1041 Вызывает RemoveCompileDelegates()
1044 Записывает в ActiveRootActor значение NewRootActor
1045 Если (LightCardOutliner)
1047   Вызывает LightCardOutliner->SetRootActor(NewRootActor)
1050 Если (ViewportView)
1052   Вызывает ViewportView->SetRootActor(NewRootActor)
1055 Вызывает BindCompileDelegates()
1057 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
1058 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FDisplayClusterLightCardEditor::OnActorPropertyChanged)
1060 Вызывает RefreshLabels()
```

<a id="sym-807636"></a>

## FDisplayClusterLightCardEditor::OnActorsSelectedExternally

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1063 · function

```
void FDisplayClusterLightCardEditor::OnActorsSelectedExternally(const TArray<AActor * > & Actors,bool bShouldSelect)
```

AST · строки 1063–1086

```
1065 Если (!OperatorViewModel.IsValid())
1067   Завершает вызов без значения
1070 Если (bShouldSelect)
1072   Вызывает LightCardOutliner->SelectActors(Actors)
1074 Иначе
1076   Объявляет — TArray<AActor*> NewActors;
1077   Вызывает LightCardOutliner->GetSelectedActors(NewActors)
1079   Перебор — for (AActor* Actor : Actors)
1081     Вызывает NewActors.Remove(Actor)
1084   Вызывает LightCardOutliner->SelectActors(NewActors)
```

<a id="sym-807637"></a>

## FDisplayClusterLightCardEditor::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1088 · function

```
void FDisplayClusterLightCardEditor::RegisterTabSpawners()
```

AST · строки 1088–1108

```
1090 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().AddStatic(&FDisplayClusterLightCardEditor::RegisterLayoutExtension)
1092 Вызывает check(OperatorViewModel.IsValid())
1093 Объявляет — const TSharedRef<FWorkspaceItem> AppMenuGroup = OperatorViewModel.Pin()->GetWorkspaceMenuGroup().ToSharedRef();
1095 Объявляет — const TSharedPtr<FTabManager> TabManager = OperatorViewModel.Pin()->GetTabManager();
1097 Вызывает TabManager->RegisterTabSpawner(ViewportTabName, FOnSpawnTab::CreateSP(this, &FDisplayClusterLightCardEditor::SpawnViewportTab)) .SetDisplayName(LOCTEXT("ViewportTab_DisplayName", "Viewport")) .SetTooltipText(LOCTEXT("ViewportTab_Tooltip", "Light Card Editor Viewport")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Viewports"))
1103 Вызывает TabManager->RegisterTabSpawner(OutlinerTabName, FOnSpawnTab::CreateSP(this, &FDisplayClusterLightCardEditor::SpawnOutlinerTab)) .SetDisplayName(LOCTEXT("OutlinerTab_DisplayName", "Outliner")) .SetTooltipText(LOCTEXT("OutlinerTab_Tooltip", "Light Card Editor Outliner")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
```

<a id="sym-807638"></a>

## FDisplayClusterLightCardEditor::UnregisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1110 · function

```
void FDisplayClusterLightCardEditor::UnregisterTabSpawners()
```

AST · строки 1110–1120

```
1112 Если (OperatorViewModel.IsValid())
1114   Если (const TSharedPtr<FTabManager> OperatorPanelTabManager = OperatorViewModel.Pin()->GetTabManager())
1116     Вызывает OperatorPanelTabManager->UnregisterTabSpawner(ViewportTabName)
1117     Вызывает OperatorPanelTabManager->UnregisterTabSpawner(OutlinerTabName)
```

<a id="sym-807639"></a>

## FDisplayClusterLightCardEditor::RegisterLayoutExtension

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1122 · function

```
void FDisplayClusterLightCardEditor::RegisterLayoutExtension(FLayoutExtender & InExtender)
```

AST · строки 1122–1129

```
1124 Объявляет — const FTabManager::FTab ViewportTab(FTabId(ViewportTabName, ETabIdFlags::SaveLayout), ETabState::OpenedTab);
1125 Вызывает InExtender.ExtendStack(IDisplayClusterOperator::Get().GetPrimaryOperatorExtensionId(), ELayoutExtensionPosition::After, ViewportTab)
1127 Объявляет — FTabManager::FTab OutlinerTab(FTabId(OutlinerTabName, ETabIdFlags::SaveLayout), ETabState::OpenedTab);
1128 Вызывает InExtender.ExtendLayout(IDisplayClusterOperator::Get().GetDetailsTabId(), ELayoutExtensionPosition::Above, OutlinerTab)
```

<a id="sym-807640"></a>

## FDisplayClusterLightCardEditor::SpawnViewportTab

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1131 · function

```
TSharedRef<SDockTab> FDisplayClusterLightCardEditor::SpawnViewportTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 1131–1152

```
1133 Объявляет — TSharedRef<SWidget> ViewportWidget = CreateViewportWidget();
1135 Если (ViewportView.IsValid())
1137   Если (const TSharedPtr<FEditorViewportClient>& ViewportClient = ViewportView->GetViewportClient())
1139     Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
1142       Вызывает ModeTools->SetSupportsViewportITF(false)
1147 Возвращает SNew(SDockTab) .TabRole(ETabRole::DocumentTab) [ ViewportWidget ]
```

<a id="sym-807641"></a>

## FDisplayClusterLightCardEditor::SpawnOutlinerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1154 · function

```
TSharedRef<SDockTab> FDisplayClusterLightCardEditor::SpawnOutlinerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 1154–1161

```
1156 Возвращает SNew(SDockTab) .TabRole(ETabRole::DocumentTab) [ CreateLightCardOutlinerWidget() ]
```

<a id="sym-807642"></a>

## FDisplayClusterLightCardEditor::CreateLightCardOutlinerWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1163 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateLightCardOutlinerWidget()
```

AST · строки 1163–1166

```
1165 Возвращает SAssignNew(LightCardOutliner, SDisplayClusterLightCardOutliner, SharedThis(this), CommandList)
```

<a id="sym-807643"></a>

## FDisplayClusterLightCardEditor::CreateViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1168 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateViewportWidget()
```

AST · строки 1168–1171

```
1170 Возвращает SAssignNew(ViewportView, SDisplayClusterLightCardEditorViewport, SharedThis(this), CommandList)
```

<a id="sym-807644"></a>

## FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1173 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu()
```

AST · строки 1173–1357

```
1175 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1177 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
1178 Вызывает MenuBuilder.BeginSection("PlaceActors", LOCTEXT("PlaceActorsMenuHeader", "Place Actors"))
1180 Объявляет — FSlateIcon LightCardIcon = FSlateIconFinder::FindIconForClass(ADisplayClusterLightCardActor::StaticClass());
1181 Объявляет — FSlateIcon FlagIcon = FSlateIconFinder::FindIcon(TEXT("ClassIcon.DisplayClusterLightCardActor.Flag"));
1182 Объявляет — FSlateIcon UVLightCardIcon = FSlateIconFinder::FindIcon(TEXT("ClassIcon.DisplayClusterLightCardActor.UVLightCard"));
1184 Объявляет — bool bIsUVMode = false;
1185 Если (ViewportView.IsValid())
1187   Записывает в bIsUVMode значение ViewportView->GetLightCardEditorViewportClient()->GetProjectionMode() == EDisplayClusterMeshProjectionType::UV
1190 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().AddNewFlag, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FlagIcon)
1192 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().AddNewLightCard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), bIsUVMode ? UVLightCardIcon : LightCardIcon)
1195 Объявляет — TSet<UClass*> StageActorClasses = UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses();
1196 Перебор — for (UClass* Class : StageActorClasses)
1198   Если (Class == ADisplayClusterLightCardActor::StaticClass())
1201     Переходит к следующей итерации — continue;
1204   Объявляет — FText Label = Class->GetDisplayNameText();
1205   Объявляет — FSlateIcon StageActorIcon = FSlateIconFinder::FindIconForClass(Class);
1206   Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("AddStageActorHeader", "Add a stage actor to the scene"), StageActorIcon, FUIAction(FExecuteAction::CreateSPLambda(this, [this, Class]() { AddNewDynamic(Class); }), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor, Class)))
1214 Если (CanAddNewActor())
1216   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AllTemplatesLabel", "All Templates"), LOCTEXT("AllTemplatesTooltip", "Select a template"), FNewMenuDelegate::CreateSP(this, &FDisplayClusterLightCardEditor::GenerateTemplateSubMenu), false, FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), TEXT("DisplayClusterLightCardEditor.Template")), true)
1224 Вызывает MenuBuilder.EndSection()
1225 Вызывает MenuBuilder.BeginSection("Favorites", LOCTEXT("FavoritesMenuHeader", "Favorites"))
1227 Объявляет — TArray<UDisplayClusterLightCardTemplate*> LightCardTemplates = UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates(/*bFavoritesOnly*/ true);
1230 Вызывает TemplateBrushes.Empty()
1232 Перебор — for (UDisplayClusterLightCardTemplate* Template : LightCardTemplates)
1235   Если (Template->LightCardActor != nullptr && Template->LightCardActor->Texture.Get() != nullptr)
1237     Объявляет — TSharedPtr<FSlateBrush> SlateBrush = MakeShared<FSlateBrush>();
1239     Вызывает SlateBrush->SetResourceObject(Template->LightCardActor->Texture.Get())
1240     Записывает в SlateBrush->ImageSize значение FVector2D(16.f, 16.f)
1241     Вызывает TemplateBrushes.Add(Template, SlateBrush)
1244   Объявляет — TWeakObjectPtr<UDisplayClusterLightCardTemplate> TemplateWeakPtr = MakeWeakObjectPtr(Template);
1246   Объявляет — const TSharedPtr<SWidget> TemplateWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(16.f) .WidthOverride(16.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FDisplayClusterLightCardEditor::GetLightCardTemplateIcon, TemplateWeakPtr) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(Template->GetName())) ];
1269   Объявляет — FMenuEntryParams EntryParams;
1270   Записывает в EntryParams.EntryWidget значение TemplateWidget
1271   Записывает в EntryParams.LabelOverride значение FText::FromString(Template->GetName())
1272   Записывает в EntryParams.ToolTipOverride значение LOCTEXT("FavoriteEntryTooltip", "Spawn this favorite")
1273   Записывает в EntryParams.DirectActions.ExecuteAction значение FExecuteAction::CreateLambda([this, TemplateWeakPtr]() { if (TemplateWeakPtr.IsValid()) { SpawnActor(TemplateWeakPtr.Get()); } })
1280   Записывает в EntryParams.DirectActions.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor)
1282   Вызывает MenuBuilder.AddMenuEntry(EntryParams)
1285 Вызывает MenuBuilder.EndSection()
1287 Вызывает CleanupRecentlyPlacedItems()
1289 Вызывает MenuBuilder.BeginSection("RecentlyPlaced", LOCTEXT("RecentlyPlacedMenuHeader", "Recently Placed"))
1291 Объявляет — const UDisplayClusterLightCardEditorSettings* Settings = GetDefault<UDisplayClusterLightCardEditorSettings>();
1292 Перебор — for (const FDisplayClusterLightCardEditorRecentItem& RecentlyPlacedItem : Settings->RecentlyPlacedItems)
1294   Объявляет — TWeakObjectPtr<UObject> ObjectWeakPtr = MakeWeakObjectPtr(RecentlyPlacedItem.ObjectPath.LoadSynchronous());
1295   Вызывает check(ObjectWeakPtr.IsValid())
1297   Объявляет — const TSharedPtr<SWidget> RecentItemWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(16.f) .WidthOverride(16.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(RecentlyPlacedItem.GetSlateBrush()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(RecentlyPlacedItem.GetItemDisplayName()) ];
1320   Объявляет — FMenuEntryParams EntryParams;
1321   Записывает в EntryParams.EntryWidget значение RecentItemWidget
1322   Записывает в EntryParams.LabelOverride значение FText::FromString(ObjectWeakPtr->GetName())
1323   Записывает в EntryParams.ToolTipOverride значение LOCTEXT("RecentItemEntryTooltip", "Spawn this recently placed item")
1324   Записывает в EntryParams.DirectActions.ExecuteAction значение FExecuteAction::CreateLambda([this, RecentlyPlacedItem, ObjectWeakPtr]() { if (ObjectWeakPtr.IsValid()) { if (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_LightCard) { AddNewLightCard(); } else if (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_Flag) { AddNewFlag(); } else if (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_LightCardTemplate) { if (const UDisplayClusterLightCardTemplate* Template = Cast<UDisplayClusterLightCardTemplate>(ObjectWeakPtr.Get())) { SpawnActor(Template); } } else if (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_Dynamic) { AddNewDynamic(Cast<UClass>(ObjectWeakPtr.Get())); } } })
1349   Записывает в EntryParams.DirectActions.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor, Cast<UClass>(ObjectWeakPtr.Get()))
1351   Вызывает MenuBuilder.AddMenuEntry(EntryParams)
1354 Вызывает MenuBuilder.EndSection()
1356 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-807645"></a>

## FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1208 · function

```
FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080b02()
```

Лямбда AST · строки 1208–1210

```
1207 Захват лямбды — [this, Class]
1209 Вызывает AddNewDynamic(Class)
```

<a id="sym-807646"></a>

## FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080c02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1274 · function

```
FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080c02()
```

Лямбда AST · строки 1274–1279

```
1273 Захват лямбды — [this, TemplateWeakPtr]
1275 Если (TemplateWeakPtr.IsValid())
1277   Вызывает SpawnActor(TemplateWeakPtr.Get())
```

<a id="sym-807647"></a>

## FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080d02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1325 · function

```
FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu::__anon015f4c080d02()
```

Лямбда AST · строки 1325–1348

```
1324 Захват лямбды — [this, RecentlyPlacedItem, ObjectWeakPtr]
1326 Если (ObjectWeakPtr.IsValid())
1328   Если (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_LightCard)
1330     Вызывает AddNewLightCard()
1332   Иначе
1332     Если (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_Flag)
1334       Вызывает AddNewFlag()
1336     Иначе
1336       Если (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_LightCardTemplate)
1338         Если (const UDisplayClusterLightCardTemplate* Template = Cast<UDisplayClusterLightCardTemplate>(ObjectWeakPtr.Get()))
1340           Вызывает SpawnActor(Template)
1343       Иначе
1343         Если (RecentlyPlacedItem.ItemType == FDisplayClusterLightCardEditorRecentItem::Type_Dynamic)
1345           Вызывает AddNewDynamic(Cast<UClass>(ObjectWeakPtr.Get()))
```

<a id="sym-807648"></a>

## FDisplayClusterLightCardEditor::GetLightCardTemplateIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1359 · function

```
const FSlateBrush * FDisplayClusterLightCardEditor::GetLightCardTemplateIcon(const TWeakObjectPtr<UDisplayClusterLightCardTemplate> InTemplate) const
```

AST · строки 1359–1372

```
1361 Если (!InTemplate.IsValid())
1363   Возвращает nullptr
1366 Если (const TSharedPtr<FSlateBrush>* Brush = TemplateBrushes.Find(InTemplate))
1368   Возвращает (*Brush).Get()
1371 Возвращает FSlateIconFinder::FindIconBrushForClass(InTemplate->GetClass())
```

<a id="sym-807649"></a>

## FDisplayClusterLightCardEditor::GenerateTemplateSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1374 · function

```
void FDisplayClusterLightCardEditor::GenerateTemplateSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1374–1381

```
1376 Вызывает InMenuBuilder.BeginSection("Templates", LOCTEXT("TemplatesMenuHeader", "Templates"))
1378 Вызывает InMenuBuilder.AddWidget(CreateLightCardTemplateWidget(), FText::GetEmpty(), true)
1380 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-807650"></a>

## FDisplayClusterLightCardEditor::GenerateLabelsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1383 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::GenerateLabelsMenu()
```

AST · строки 1383–1463

```
1385 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1387 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
1389 Вызывает MenuBuilder.BeginSection("Labels", LOCTEXT("LabelsMenuHeader", "Labels"))
1391 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().ToggleLightCardLabels)
1392 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().ToggleLabelsVisibleInEditor)
1393 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().ToggleLabelsHiddenInGame)
1395 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SBox) .MinDesiredWidth(64) [ SNew(SNumericEntryBox<float>) .Value(this, &FDisplayClusterLightCardEditor::GetLightCardLabelScale) .OnValueChanged(this, &FDisplayClusterLightCardEditor::SetLightCardLabelScale) .MinValue(0) .MaxValue(FLT_MAX) .MinSliderValue(0) .MaxSliderValue(10) .AllowSpin(true) ] ] ] ], LOCTEXT("LightCardLabelScale_Label", "Label Scale"))
1424 Вызывает MenuBuilder.EndSection()
1426 Вызывает MenuBuilder.BeginSection("Icons", LOCTEXT("IconsMenuHeader", "Icons"))
1428 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().ToggleIconVisibility, NAME_None, LOCTEXT("IconVisibilityLabel", "Actor Icons"))
1431 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SBox) .MinDesiredWidth(64) [ SNew(SNumericEntryBox<float>) .Value(this, &FDisplayClusterLightCardEditor::GetIconScale) .OnValueChanged(this, &FDisplayClusterLightCardEditor::SetIconScale) .MinValue(0) .MaxValue(FLT_MAX) .MinSliderValue(0) .MaxSliderValue(4) .AllowSpin(true) ] ] ] ], LOCTEXT("LightCardIconScale_Label", "Icon Scale"))
1460 Вызывает MenuBuilder.EndSection()
1462 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-807651"></a>

## SFrustumItemWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1477 · function

```
SFrustumItemWidget::SLATE_BEGIN_ARGS(SFrustumItemWidget)
```

AST · строки 1477–1477

```
1477 Пустое тело функции.
```

<a id="sym-807652"></a>

## SFrustumItemWidget::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1478 · function

```
SFrustumItemWidget::SLATE_ATTRIBUTE(FString,Selection)
```

Границы Ctags · строки 1478–1520

```
1483 Объявляет — static FText UnderFrustumText = LOCTEXT("UnderFrustumText", "Under Frustum");
1484 Объявляет — static FText OverFrustumText = LOCTEXT("OverFrustumText", "Over Frustum");
1485 Объявляет — static FText NoFrustumText = LOCTEXT("NoBlendModeSelectedText", "Blend Mode");
1487 Записывает в Selection значение InArgs._Selection
1488 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this]() { const FString CurrentSelection = Selection.Get(); const FString BrushName = CurrentSelection == UE::LightCardEditorFrustumTypes::OverFrustumString ? "DisplayClusterLightCardEditor.FrustumOnTop" : "DisplayClusterLightCardEditor.FrustumUnderneath"; return FDisplayClusterLightCardEditorStyle::Get().GetBrush(*BrushName); }) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SBox) .MinDesiredWidth(90.f) // Keeps the widget from resizing on different selections [ SNew(STextBlock).Text_Lambda([this]() { const FString CurrentSelection = Selection.Get(); const FText Text = CurrentSelection == UE::LightCardEditorFrustumTypes::OverFrustumString ? OverFrustumText : CurrentSelection == UE::LightCardEditorFrustumTypes::UnderFrustumString ? UnderFrustumText : NoFrustumText; return Text; }) ] ] ]
```

<a id="sym-807653"></a>

## SFrustumItemWidget::SLATE_ATTRIBUTE::__anon015f4c080e02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1497 · function

```
SFrustumItemWidget::SLATE_ATTRIBUTE::__anon015f4c080e02()
```

Лямбда AST · строки 1497–1502

```
1496 Захват лямбды — [this]
1498 Объявляет — const FString CurrentSelection = Selection.Get();
1499 Объявляет — const FString BrushName = CurrentSelection == UE::LightCardEditorFrustumTypes::OverFrustumString ? "DisplayClusterLightCardEditor.FrustumOnTop" : "DisplayClusterLightCardEditor.FrustumUnderneath";
1501 Возвращает FDisplayClusterLightCardEditorStyle::Get().GetBrush(*BrushName)
```

<a id="sym-807654"></a>

## SFrustumItemWidget::SLATE_ATTRIBUTE::__anon015f4c080f02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1511 · function

```
SFrustumItemWidget::SLATE_ATTRIBUTE::__anon015f4c080f02()
```

Лямбда AST · строки 1511–1516

```
1510 Захват лямбды — [this]
1512 Объявляет — const FString CurrentSelection = Selection.Get();
1513 Объявляет — const FText Text = CurrentSelection == UE::LightCardEditorFrustumTypes::OverFrustumString ? OverFrustumText : CurrentSelection == UE::LightCardEditorFrustumTypes::UnderFrustumString ? UnderFrustumText : NoFrustumText;
1515 Возвращает Text
```

<a id="sym-807655"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1526 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateFrustumWidget()
```

AST · строки 1526–1589

```
1528 Вызывает FrustumSelections.Add(MakeShared<FString>(UE::LightCardEditorFrustumTypes::OverFrustumString))
1529 Вызывает FrustumSelections.Add(MakeShared<FString>(UE::LightCardEditorFrustumTypes::UnderFrustumString))
1531 Объявляет — auto GetFrustumStringFromRootActor = [this]() { if (ActiveRootActor.IsValid()) { switch (ActiveRootActor->GetStageSettings().Lightcard.Blendingmode) { case EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over: { return UE::LightCardEditorFrustumTypes::OverFrustumString; } case EDisplayClusterConfigurationICVFX_LightcardRenderMode::Under: { return UE::LightCardEditorFrustumTypes::UnderFrustumString; } } } return FString(); };
1551 Возвращает SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&FrustumSelections) .ToolTipText(LOCTEXT("BlendModeTooltip", "Blending Mode: Specify how to render Light Cards in relation to the inner frustum.")) .IsEnabled_Lambda([this]() { return ActiveRootActor.IsValid(); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InItem, ESelectInfo::Type) { if (ActiveRootActor.IsValid()) { checkSlow(InItem.IsValid()); UDisplayClusterConfigurationData* ConfigData = ActiveRootActor->GetConfigData(); check(ConfigData); FScopedTransaction Transaction(LOCTEXT("SetBlendModeTransactionMessage", "Set Light Card Blend Mode"), !GIsTransacting); ActiveRootActor->Modify(); ConfigData->Modify(); if (*InItem == UE::LightCardEditorFrustumTypes::UnderFrustumString) { ConfigData->StageSettings.Lightcard.Blendingmode = EDisplayClusterConfigurationICVFX_LightcardRenderMode::Under; } else if (*InItem == UE::LightCardEditorFrustumTypes::OverFrustumString) { ConfigData->StageSettings.Lightcard.Blendingmode = EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over; } } }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(SFrustumItemWidget).Selection(*InItem.Get()); }) .Content() [ SNew(SFrustumItemWidget) .Selection_Lambda(GetFrustumStringFromRootActor) ]
```

<a id="sym-807656"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081002

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1532 · function

```
FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081002()
```

Лямбда AST · строки 1532–1549

```
1531 Захват лямбды — [this]
1533 Если (ActiveRootActor.IsValid())
1535   Выбор ветви — switch (ActiveRootActor->GetStageSettings().Lightcard.Blendingmode)
1537     Ветка EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over
1539       Возвращает UE::LightCardEditorFrustumTypes::OverFrustumString
1541     Ветка EDisplayClusterConfigurationICVFX_LightcardRenderMode::Under
1543       Возвращает UE::LightCardEditorFrustumTypes::UnderFrustumString
1548 Возвращает FString()
```

<a id="sym-807657"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1555 · function

```
FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081102()
```

Лямбда AST · строки 1555–1557

```
1554 Захват лямбды — [this]
1556 Возвращает ActiveRootActor.IsValid()
```

<a id="sym-807658"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1559 · function

```
FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081202(TSharedPtr<FString> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 1559–1579

```
1558 Захват лямбды — [this]
1560 Если (ActiveRootActor.IsValid())
1562   Вызывает checkSlow(InItem.IsValid())
1564   Объявляет — UDisplayClusterConfigurationData* ConfigData = ActiveRootActor->GetConfigData();
1565   Вызывает check(ConfigData)
1567   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendModeTransactionMessage", "Set Light Card Blend Mode"), !GIsTransacting);
1568   Вызывает ActiveRootActor->Modify()
1569   Вызывает ConfigData->Modify()
1570   Если (*InItem == UE::LightCardEditorFrustumTypes::UnderFrustumString)
1572     Записывает в ConfigData->StageSettings.Lightcard.Blendingmode значение EDisplayClusterConfigurationICVFX_LightcardRenderMode::Under
1574   Иначе
1574     Если (*InItem == UE::LightCardEditorFrustumTypes::OverFrustumString)
1576       Записывает в ConfigData->StageSettings.Lightcard.Blendingmode значение EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over
```

<a id="sym-807659"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1581 · function

```
FDisplayClusterLightCardEditor::CreateFrustumWidget::__anon015f4c081302(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 1581–1583

```
1580 Захват лямбды — []
1582 Возвращает SNew(SFrustumItemWidget).Selection(*InItem.Get())
```

<a id="sym-807660"></a>

## FDisplayClusterLightCardEditor::CreateLightCardTemplateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1591 · function

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateLightCardTemplateWidget()
```

AST · строки 1591–1596

```
1593 Возвращает SNew(SDisplayClusterLightCardTemplateList, SharedThis(this)) .HideHeader(true) .SpawnOnSelection(true)
```

<a id="sym-807661"></a>

## FDisplayClusterLightCardEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1598 · function

```
void FDisplayClusterLightCardEditor::BindCommands()
```

AST · строки 1598–1683

```
1600 Записывает в CommandList значение MakeShareable(new FUICommandList)
1602 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().AddNewLightCard, FExecuteAction::CreateSPLambda(this, [this]() { AddNewLightCard(); }), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor))
1610 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().AddNewFlag, FExecuteAction::CreateSPLambda(this, [this]() { AddNewFlag(); }), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor))
1618 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().AddExistingLightCard, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::AddExistingLightCard), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanAddNewActor))
1623 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().RemoveLightCard, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::RemoveSelectedActors, false), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanRemoveSelectedLightCardFromActor))
1628 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CutSelectedActors), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanCutSelectedActors))
1633 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CopySelectedActors, false), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanCopySelectedActors))
1638 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSPLambda(this, [this]() { PasteActors(); }), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanPasteActors))
1646 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::DuplicateSelectedActors), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanDuplicateSelectedActors))
1651 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::RenameSelectedItem), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanRenameSelectedItem))
1656 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::RemoveSelectedActors, true), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanRemoveSelectedActors))
1661 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().SaveLightCardTemplate, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CreateLightCardTemplate), FCanExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::CanCreateLightCardTemplate))
1666 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().ToggleLightCardLabels, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::ToggleLightCardLabels), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDisplayClusterLightCardEditor::ShouldShowLightCardLabels))
1672 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().ToggleLabelsVisibleInEditor, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag, EDisplayClusterLabelFlags::DisplayInEditor), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDisplayClusterLightCardEditor::LightCardLabelHasFlag, EDisplayClusterLabelFlags::DisplayInEditor))
1678 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().ToggleLabelsHiddenInGame, FExecuteAction::CreateSP(this, &FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag, EDisplayClusterLabelFlags::DisplayInGame), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDisplayClusterLightCardEditor::LightCardLabelDoesNotHaveFlag, EDisplayClusterLabelFlags::DisplayInGame))
```

<a id="sym-807662"></a>

## FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1605 · function

```
FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081402()
```

Лямбда AST · строки 1605–1607

```
1604 Захват лямбды — [this]
1606 Вызывает AddNewLightCard()
```

<a id="sym-807663"></a>

## FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1613 · function

```
FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081502()
```

Лямбда AST · строки 1613–1615

```
1612 Захват лямбды — [this]
1614 Вызывает AddNewFlag()
```

<a id="sym-807664"></a>

## FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1641 · function

```
FDisplayClusterLightCardEditor::BindCommands::__anon015f4c081602()
```

Лямбда AST · строки 1641–1643

```
1640 Захват лямбды — [this]
1642 Вызывает PasteActors()
```

<a id="sym-807665"></a>

## FDisplayClusterLightCardEditor::RegisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1685 · function

```
void FDisplayClusterLightCardEditor::RegisterToolbarExtensions()
```

AST · строки 1685–1692

```
1687 Объявляет — const TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
1688 Вызывает ToolbarExtender->AddToolBarExtension("General", EExtensionHook::After, nullptr, FToolBarExtensionDelegate::CreateSP(this, &FDisplayClusterLightCardEditor::ExtendToolbar))
1691 Вызывает IDisplayClusterOperator::Get().GetOperatorToolBarExtensibilityManager()->AddExtender(ToolbarExtender)
```

<a id="sym-807666"></a>

## FDisplayClusterLightCardEditor::RegisterMenuExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1694 · function

```
void FDisplayClusterLightCardEditor::RegisterMenuExtensions()
```

AST · строки 1694–1704

```
1696 Объявляет — const TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
1697 Вызывает ToolbarExtender->AddMenuExtension("FileOpen", EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateSP(this, &FDisplayClusterLightCardEditor::ExtendFileMenu))
1700 Вызывает ToolbarExtender->AddMenuExtension("EditHistory", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateSP(this, &FDisplayClusterLightCardEditor::ExtendEditMenu))
1703 Вызывает IDisplayClusterOperator::Get().GetOperatorMenuExtensibilityManager()->AddExtender(ToolbarExtender)
```

<a id="sym-807667"></a>

## FDisplayClusterLightCardEditor::ExtendToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1706 · function

```
void FDisplayClusterLightCardEditor::ExtendToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 1706–1732

```
1708 Вызывает ToolbarBuilder.AddSeparator()
1710 Объявляет — const FUIAction DefaultAction;
1711 Вызывает ToolbarBuilder.AddComboButton( DefaultAction, FOnGetContent::CreateSP(this, &FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu), TAttribute<FText>(), LOCTEXT("PlaceActors_ToolTip", "Place actors in the scene"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenAddContent.Background", NAME_None, "LevelEditor.OpenAddContent.Overlay"))
1719 Вызывает ToolbarBuilder.AddSeparator()
1721 Объявляет — const FUIAction DefaultAction;
1722 Вызывает ToolbarBuilder.AddComboButton( DefaultAction, FOnGetContent::CreateSP(this, &FDisplayClusterLightCardEditor::GenerateLabelsMenu), TAttribute<FText>(), LOCTEXT("Labels_ToolTip", "Configure options for labels"), FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.Labels"))
1729 Вызывает ToolbarBuilder.AddWidget(CreateFrustumWidget())
```

<a id="sym-807668"></a>

## FDisplayClusterLightCardEditor::ExtendFileMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1734 · function

```
void FDisplayClusterLightCardEditor::ExtendFileMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1734–1741

```
1736 Вызывает MenuBuilder.BeginSection("Import", LOCTEXT("ImportHeading", "Import"))
1737 Объявляет — const FSlateIcon LightCardIcon = FSlateIconFinder::FindIconForClass(ADisplayClusterLightCardActor::StaticClass());
1738 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().AddExistingLightCard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), LightCardIcon)
1740 Вызывает MenuBuilder.EndSection()
```

<a id="sym-807669"></a>

## FDisplayClusterLightCardEditor::ExtendEditMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1743 · function

```
void FDisplayClusterLightCardEditor::ExtendEditMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1743–1752

```
1745 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditHeading", "Edit"))
1746 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1747 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1748 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
1749 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1750 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1751 Вызывает MenuBuilder.EndSection()
```

<a id="sym-807670"></a>

## FDisplayClusterLightCardEditor::RefreshPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1754 · function

```
void FDisplayClusterLightCardEditor::RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType ProxyType)
```

AST · строки 1754–1773

```
1756 Вызывает RemoveCompileDelegates()
1758 Если (ADisplayClusterRootActor* RootActor = GetActiveRootActor().Get())
1760   Если (LightCardOutliner.IsValid())
1762     Вызывает LightCardOutliner->SetRootActor(RootActor)
1765   Если (ViewportView.IsValid())
1767     Объявляет — const bool bForce = true;
1768     Вызывает ViewportView->GetLightCardEditorViewportClient()->UpdatePreviewActor(RootActor, bForce, ProxyType)
1772 Вызывает BindCompileDelegates()
```

<a id="sym-807671"></a>

## FDisplayClusterLightCardEditor::RefreshPreviewStageActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1775 · function

```
void FDisplayClusterLightCardEditor::RefreshPreviewStageActor(AActor * Actor)
```

AST · строки 1775–1790

```
1777 Если (ADisplayClusterRootActor* RootActor = GetActiveRootActor().Get())
1779   Если (LightCardOutliner.IsValid())
1781     Вызывает LightCardOutliner->SetRootActor(RootActor)
1784   Если (ViewportView.IsValid())
1786     Вызывает ViewportView->GetLightCardEditorViewportClient()->UpdatePreviewActor(RootActor, /*bForce*/ true, EDisplayClusterLightCardEditorProxyType::StageActor, Actor)
```

<a id="sym-807672"></a>

## FDisplayClusterLightCardEditor::RefreshLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1792 · function

```
void FDisplayClusterLightCardEditor::RefreshLabels()
```

AST · строки 1792–1795

```
1794 Вызывает ShowLightCardLabels(ShouldShowLightCardLabels())
```

<a id="sym-807673"></a>

## FDisplayClusterLightCardEditor::IsOurObject

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1797 · function

```
bool FDisplayClusterLightCardEditor::IsOurObject(UObject * InObject,EDisplayClusterLightCardEditorProxyType & OutProxyType) const
```

AST · строки 1797–1852

```
1800 Объявляет — auto IsOurActor = [InObject] (UObject* ObjectToCompare) -> bool { if (ObjectToCompare) { if (InObject == ObjectToCompare) { return true; } if (const UObject* RootActorOuter = InObject->GetTypedOuter(ObjectToCompare->GetClass())) { return RootActorOuter == ObjectToCompare; } } return false; };
1818 Объявляет — EDisplayClusterLightCardEditorProxyType ProxyType = EDisplayClusterLightCardEditorProxyType::All;
1820 Объявляет — bool bIsOurActor = IsOurActor(GetActiveRootActor().Get());
1821 Если (!bIsOurActor)
1823   Если (LightCardOutliner.IsValid())
1825     Перебор — for (const TSharedPtr<SDisplayClusterLightCardOutliner::FStageActorTreeItem>& LightCard : LightCardOutliner->GetStageActorTreeItems())
1827       Если (LightCard.IsValid())
1829         Записывает в bIsOurActor значение IsOurActor(LightCard->Actor.Get())
1830         Если (bIsOurActor)
1832           Выходит из ближайшего цикла или switch — break;
1839   Если (!bIsOurActor && UE::DisplayClusterLightCardEditorUtils::IsManagedActor(Cast<AActor>(InObject)))
1841     Записывает в bIsOurActor значение true
1844   Если (bIsOurActor)
1846     Записывает в ProxyType значение EDisplayClusterLightCardEditorProxyType::StageActor
1850 Записывает в OutProxyType значение ProxyType
1851 Возвращает bIsOurActor
```

<a id="sym-807674"></a>

## FDisplayClusterLightCardEditor::IsOurObject::__anon015f4c081702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1801 · function

```
bool FDisplayClusterLightCardEditor::IsOurObject::__anon015f4c081702(UObject* ObjectToCompare)
```

Лямбда AST · строки 1801–1816

```
1800 Захват лямбды — [InObject]
1802 Если (ObjectToCompare)
1804   Если (InObject == ObjectToCompare)
1806     Возвращает true
1809   Если (const UObject* RootActorOuter = InObject->GetTypedOuter(ObjectToCompare->GetClass()))
1811     Возвращает RootActorOuter == ObjectToCompare
1815 Возвращает false
```

<a id="sym-807675"></a>

## FDisplayClusterLightCardEditor::BindCompileDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1854 · function

```
void FDisplayClusterLightCardEditor::BindCompileDelegates()
```

AST · строки 1854–1869

```
1856 Если (LightCardOutliner.IsValid())
1858   Перебор — for (const TSharedPtr<SDisplayClusterLightCardOutliner::FStageActorTreeItem>& LightCardActor : LightCardOutliner->GetStageActorTreeItems())
1860     Если (LightCardActor.IsValid() && LightCardActor->Actor.IsValid())
1862       Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(LightCardActor->Actor->GetClass()))
1864         Вызывает Blueprint->OnCompiled().AddSP(this, &FDisplayClusterLightCardEditor::OnBlueprintCompiled)
```

<a id="sym-807676"></a>

## FDisplayClusterLightCardEditor::RemoveCompileDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1871 · function

```
void FDisplayClusterLightCardEditor::RemoveCompileDelegates()
```

AST · строки 1871–1886

```
1873 Если (LightCardOutliner.IsValid())
1875   Перебор — for (const TSharedPtr<SDisplayClusterLightCardOutliner::FStageActorTreeItem>& LightCardActor : LightCardOutliner->GetStageActorTreeItems())
1877     Если (LightCardActor.IsValid() && LightCardActor->Actor.IsValid())
1879       Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(LightCardActor->Actor->GetClass()))
1881         Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-807677"></a>

## FDisplayClusterLightCardEditor::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1888 · function

```
void FDisplayClusterLightCardEditor::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1888–1958

```
1891 Объявляет — EDisplayClusterLightCardEditorProxyType ProxyType;
1895 Если (IsOurObject(ObjectBeingModified, ProxyType) && (!ViewportView.IsValid() || !ViewportView->GetLightCardEditorViewportClient()->HasCalledPostEditChangeProperty()))
1898   Объявляет — IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(ObjectBeingModified);
1900   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1901   Объявляет — const bool bComponentTransformPropertyChanged = PropertyName == USceneComponent::GetRelativeLocationPropertyName() || PropertyName == USceneComponent::GetRelativeRotationPropertyName() || PropertyName == USceneComponent::GetRelativeScale3DPropertyName();
1905   Объявляет — const bool bTransformationChanged = (bComponentTransformPropertyChanged || (StageActor && StageActor->GetPositionalPropertyNames().Contains(PropertyName)));
1908   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive || (bTransformationChanged && !ObjectBeingModified->IsA<ADisplayClusterRootActor>()))
1911     Если (bComponentTransformPropertyChanged && ObjectBeingModified->IsA<USceneComponent>())
1914       Завершает вызов без значения
1919     Если (ViewportView.IsValid())
1921       Если (AActor* Actor = Cast<AActor>(ObjectBeingModified))
1923         Вызывает ViewportView->GetLightCardEditorViewportClient()->UpdateProxyTransformFromLevelInstance(Actor)
1925       Иначе
1927         Вызывает ViewportView->GetLightCardEditorViewportClient()->UpdateProxyTransforms()
1931   Иначе
1933     Если (StageActor == nullptr)
1936       Записывает в StageActor значение Cast<IDisplayClusterStageActor>(ObjectBeingModified->GetTypedOuter(UDisplayClusterStageActor::StaticClass()))
1939     Если (AActor* Actor = Cast<AActor>(StageActor))
1942       Вызывает RefreshPreviewStageActor(Actor)
1944     Иначе
1944       Если (ObjectBeingModified->IsA<UActorComponent>() && CastChecked<UActorComponent>(ObjectBeingModified)->GetOwner() == GetActiveRootActor().Get())
1949         Вызывает RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::RootActor)
1951       Иначе
1954         Вызывает RefreshPreviewActors(ProxyType)
```

<a id="sym-807678"></a>

## FDisplayClusterLightCardEditor::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1960 · function

```
void FDisplayClusterLightCardEditor::OnLevelActorAdded(AActor * Actor)
```

AST · строки 1960–1970

```
1962 Если (Actor && UE::DisplayClusterLightCardEditorUtils::IsManagedActor(Actor))
1964   Объявляет — const UPackage* Package = Actor->GetPackage();
1965   Если (Package && !Package->HasAnyFlags(RF_Transient) /** Snapshots can create a temporary preview world which we need to avoid */)
1967     Вызывает RefreshPreviewStageActor(Actor)
```

<a id="sym-807679"></a>

## FDisplayClusterLightCardEditor::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1972 · function

```
void FDisplayClusterLightCardEditor::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 1972–1994

```
1974 Если (Actor && UE::DisplayClusterLightCardEditorUtils::IsManagedActor(Actor) && Actor->GetPackage() && !Actor->GetPackage()->HasAnyFlags(RF_Transient) /* Don't trigger if this is a proxy actor being destroyed */)
1977   Если (Actor->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
1981     Завершает вызов без значения
1984   Если (Actor->GetWorld())
1986     Вызывает Actor->GetWorld()->GetTimerManager().SetTimerForNextTick([this]() { // Schedule for next tick so available selections are properly updated once the // actor is fully deleted. RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::StageActor); })
```

<a id="sym-807680"></a>

## FDisplayClusterLightCardEditor::OnLevelActorDeleted::__anon015f4c081802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1987 · function

```
FDisplayClusterLightCardEditor::OnLevelActorDeleted::__anon015f4c081802()
```

Лямбда AST · строки 1987–1991

```
1986 Захват лямбды — [this]
1990 Вызывает RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::StageActor)
```

<a id="sym-807681"></a>

## FDisplayClusterLightCardEditor::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 1996 · function

```
void FDisplayClusterLightCardEditor::OnBlueprintCompiled(UBlueprint * Blueprint)
```

Передаёт управление RefreshPreviewActors с аргументами EDisplayClusterLightCardEditorProxyType::StageActor. Сам вызов записан как отдельная инструкция.

AST · строки 1996–2000

```
1999 Вызывает RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType::StageActor)
```

<a id="sym-807682"></a>

## FDisplayClusterLightCardEditor::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2002 · function

```
void FDisplayClusterLightCardEditor::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 2002–2036

```
2005 Если (TransactionObjectEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
2010   Вызывает RefreshPreviewActors()
2012 Иначе
2012   Если (AActor* Actor = Cast<AActor>(Object))
2014     Если (TransactionObjectEvent.GetEventType() == ETransactionObjectEventType::Finalized && TransactionObjectEvent.HasPropertyChanges() && ViewportView.IsValid() && GEditor && GEditor->Trans && UE::DisplayClusterLightCardEditorUtils::IsManagedActor(Actor))
2021       Объявляет — const int32 TransactionIndex = GEditor->Trans->FindTransactionIndex(TransactionObjectEvent.GetTransactionId());
2022       Если (const FTransaction* Transaction = GEditor->Trans->GetTransaction(TransactionIndex))
2024         Объявляет — const TOptional<FString> Namespace = FTextInspector::GetNamespace(Transaction->GetTitle());
2025         Если (Namespace.IsSet() && *Namespace == TEXT("LevelSnapshotsEditor"))
2027           Объявляет — const TOptional<FString> Key = FTextInspector::GetKey(Transaction->GetTitle());
2028           Если (Key.IsSet() && *Key == TEXT("ApplyToWorldKey"))
2030             Вызывает ViewportView->GetLightCardEditorViewportClient()->UpdateProxyTransformFromLevelInstance(Actor)
```

<a id="sym-807683"></a>

## FDisplayClusterLightCardEditor::AddRecentlyPlacedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2038 · function

```
void FDisplayClusterLightCardEditor::AddRecentlyPlacedItem(const FDisplayClusterLightCardEditorRecentItem & InItem)
```

AST · строки 2038–2057

```
2040 Объявляет — UDisplayClusterLightCardEditorSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorSettings>();
2042 Вызывает Settings->RecentlyPlacedItems.RemoveAll([&](const FDisplayClusterLightCardEditorRecentItem& Compare) { return Compare == InItem; })
2046 Вызывает Settings->RecentlyPlacedItems.Insert(InItem, 0)
2048 Объявляет — const int32 MaxRecentlyPlaced = 5;
2050 Если (Settings->RecentlyPlacedItems.Num() > MaxRecentlyPlaced)
2052   Вызывает Settings->RecentlyPlacedItems.RemoveAt(MaxRecentlyPlaced - 1, Settings->RecentlyPlacedItems.Num() - MaxRecentlyPlaced)
2055 Вызывает Settings->PostEditChange()
2056 Вызывает Settings->SaveConfig()
```

<a id="sym-807684"></a>

## FDisplayClusterLightCardEditor::AddRecentlyPlacedItem::__anon015f4c081902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2043 · function

```
FDisplayClusterLightCardEditor::AddRecentlyPlacedItem::__anon015f4c081902(const FDisplayClusterLightCardEditorRecentItem& Compare)
```

Лямбда AST · строки 2043–2045

```
2042 Захват лямбды — [&]
2044 Возвращает Compare == InItem
```

<a id="sym-807685"></a>

## FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2059 · function

```
void FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems()
```

AST · строки 2059–2069

```
2061 Объявляет — UDisplayClusterLightCardEditorSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorSettings>();
2062 Вызывает Settings->RecentlyPlacedItems.RemoveAll([&](const FDisplayClusterLightCardEditorRecentItem& Compare) { return !Compare.ObjectPath.LoadSynchronous(); })
2067 Вызывает Settings->PostEditChange()
2068 Вызывает Settings->SaveConfig()
```

<a id="sym-807686"></a>

## FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems::__anon015f4c081a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2063 · function

```
FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems::__anon015f4c081a02(const FDisplayClusterLightCardEditorRecentItem& Compare)
```

Лямбда AST · строки 2063–2065

```
2062 Захват лямбды — [&]
2064 Возвращает !Compare.ObjectPath.LoadSynchronous()
```

<a id="sym-807687"></a>

## FDisplayClusterLightCardEditor::DoOutlinerFoldersNeedEditorDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.cpp, строка 2071 · function

```
bool FDisplayClusterLightCardEditor::DoOutlinerFoldersNeedEditorDelegates() const
```

AST · строки 2071–2074

```
2073 Возвращает LightCardOutliner.IsValid() && SelectedActors.Num() == 0
```

<a id="sym-807688"></a>

## FDisplayClusterLightCardEditor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 44 · prototype

```
TSharedRef<IDisplayClusterOperatorApp> FDisplayClusterLightCardEditor::MakeInstance(TSharedRef<IDisplayClusterOperatorViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0808.md#sym-807576)

Комментарий исходника

```
Construct an instance of the light card editor
```

<a id="sym-807689"></a>

## FDisplayClusterLightCardEditor::~FDisplayClusterLightCardEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 46 · prototype

```
FDisplayClusterLightCardEditor::~FDisplayClusterLightCardEditor()
```

[Разбор связанной реализации](symbols-0808.md#sym-807577)

<a id="sym-807690"></a>

## FDisplayClusterLightCardEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 49 · prototype

```
void FDisplayClusterLightCardEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0808.md#sym-807578)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-807691"></a>

## FDisplayClusterLightCardEditor::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 50 · prototype

```
void FDisplayClusterLightCardEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0808.md#sym-807579)

<a id="sym-807692"></a>

## FDisplayClusterLightCardEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 54 · prototype

```
void FDisplayClusterLightCardEditor::Initialize(TSharedRef<IDisplayClusterOperatorViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0808.md#sym-807580)

Комментарий исходника

```
Initialize the light card editor instance
```

<a id="sym-807693"></a>

## FDisplayClusterLightCardEditor::GetCommandList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 57 · function

```
TSharedPtr<FUICommandList> FDisplayClusterLightCardEditor::GetCommandList() const
```

AST · строки 57–57

```
57 Возвращает CommandList
```

<a id="sym-807694"></a>

## FDisplayClusterLightCardEditor::GetActiveRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 60 · function

```
TWeakObjectPtr<ADisplayClusterRootActor> FDisplayClusterLightCardEditor::GetActiveRootActor() const
```

AST · строки 60–60

```
60 Возвращает ActiveRootActor
```

<a id="sym-807695"></a>

## FDisplayClusterLightCardEditor::FindAllManagedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 63 · prototype

```
TArray<AActor * > FDisplayClusterLightCardEditor::FindAllManagedActors() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807581)

Комментарий исходника

```
Iterate the world actors looking for all actors this editor is managing
```

<a id="sym-807696"></a>

## FDisplayClusterLightCardEditor::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 66 · prototype

```
void FDisplayClusterLightCardEditor::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-0808.md#sym-807582)

Комментарий исходника

```
Selects the specified actors in the outliner and details panel
```

<a id="sym-807697"></a>

## FDisplayClusterLightCardEditor::GetSelectedActorsAs

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 69 · function

```
TArray<T * > FDisplayClusterLightCardEditor::GetSelectedActorsAs() const
```

AST · строки 69–81

```
71 Объявляет — TArray<T*> OutArray;
72 Вызывает Algo::TransformIf(SelectedActors, OutArray, [](const TWeakObjectPtr<AActor>& InItem) { return InItem.IsValid() && InItem->IsA<T>(); }, [](const TWeakObjectPtr<AActor>& InItem) { return CastChecked<T>(InItem.Get()); })
80 Возвращает OutArray
```

<a id="sym-807698"></a>

## FDisplayClusterLightCardEditor::GetSelectedActorsAs::__anone29dd32d0102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 73 · function

```
FDisplayClusterLightCardEditor::GetSelectedActorsAs::__anone29dd32d0102(const TWeakObjectPtr<AActor>& InItem)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает InItem.IsValid() && InItem->IsA<T>()
```

<a id="sym-807699"></a>

## FDisplayClusterLightCardEditor::GetSelectedActorsAs::__anone29dd32d0202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 77 · function

```
FDisplayClusterLightCardEditor::GetSelectedActorsAs::__anone29dd32d0202(const TWeakObjectPtr<AActor>& InItem)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает CastChecked<T>(InItem.Get())
```

<a id="sym-807700"></a>

## FDisplayClusterLightCardEditor::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 84 · prototype

```
void FDisplayClusterLightCardEditor::GetSelectedActors(TArray<AActor * > & OutSelectedActors)
```

[Разбор связанной реализации](symbols-0808.md#sym-807584)

Комментарий исходника

```
Gets the actors that are selected in the outliner
```

<a id="sym-807701"></a>

## FDisplayClusterLightCardEditor::SelectActorProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 87 · prototype

```
void FDisplayClusterLightCardEditor::SelectActorProxies(const TArray<AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-0808.md#sym-807583)

Комментарий исходника

```
Selects the actor proxies that correspond to the specified actors
```

<a id="sym-807702"></a>

## FDisplayClusterLightCardEditor::CenterActorInView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 90 · prototype

```
void FDisplayClusterLightCardEditor::CenterActorInView(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807585)

Комментарий исходника

```
Places the given light card in the middle of the viewport
```

<a id="sym-807703"></a>

## FDisplayClusterLightCardEditor::SpawnActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 93 · prototype

```
AActor * FDisplayClusterLightCardEditor::SpawnActor(TSubclassOf<AActor> InActorClass,const FName & InActorName=NAME_None,const UDisplayClusterLightCardTemplate * InTemplate=nullptr,ULevel * InLevel=nullptr,bool bIsPreview=false)
```

[Разбор связанной реализации](symbols-0808.md#sym-807586)

Комментарий исходника

```
Spawns a new actor and adds it to the root actor if it is a light card
```

<a id="sym-807704"></a>

## FDisplayClusterLightCardEditor::SpawnActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 97 · prototype

```
AActor * FDisplayClusterLightCardEditor::SpawnActor(const UDisplayClusterLightCardTemplate * InTemplate,ULevel * InLevel=nullptr,bool bIsPreview=false)
```

[Разбор связанной реализации](symbols-0808.md#sym-807587)

Комментарий исходника

```
Spawn an actor from a template
```

<a id="sym-807705"></a>

## FDisplayClusterLightCardEditor::SpawnActorAs

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 100 · function

```
T * FDisplayClusterLightCardEditor::SpawnActorAs(const FName & InActorName=NAME_None,const UDisplayClusterLightCardTemplate * InTemplate=nullptr)
```

AST · строки 100–103

```
102 Возвращает Cast<T>(SpawnActor(T::StaticClass(), InActorName, InTemplate))
```

<a id="sym-807706"></a>

## FDisplayClusterLightCardEditor::AddNewLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 106 · prototype

```
ADisplayClusterLightCardActor * FDisplayClusterLightCardEditor::AddNewLightCard()
```

[Разбор связанной реализации](symbols-0808.md#sym-807588)

Комментарий исходника

```
Adds a new light card to the root actor and centers it in the viewport
```

<a id="sym-807707"></a>

## FDisplayClusterLightCardEditor::AddExistingLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 109 · prototype

```
void FDisplayClusterLightCardEditor::AddExistingLightCard()
```

[Разбор связанной реализации](symbols-0808.md#sym-807589)

Комментарий исходника

```
Select an existing Light Card from a menu
```

<a id="sym-807708"></a>

## FDisplayClusterLightCardEditor::AddNewFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 112 · prototype

```
ADisplayClusterLightCardActor * FDisplayClusterLightCardEditor::AddNewFlag()
```

[Разбор связанной реализации](symbols-0808.md#sym-807598)

Комментарий исходника

```
Adds a new light card configured as a flag
```

<a id="sym-807709"></a>

## FDisplayClusterLightCardEditor::AddNewDynamic

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 115 · prototype

```
AActor * FDisplayClusterLightCardEditor::AddNewDynamic(UClass * InClass)
```

[Разбор связанной реализации](symbols-0808.md#sym-807599)

Комментарий исходника

```
Add a new actor dynamically based on a class
```

<a id="sym-807710"></a>

## FDisplayClusterLightCardEditor::AddLightCardsToActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 118 · prototype

```
void FDisplayClusterLightCardEditor::AddLightCardsToActor(const TArray<ADisplayClusterLightCardActor * > & LightCards)
```

[Разбор связанной реализации](symbols-0808.md#sym-807600)

Комментарий исходника

```
Adds the given Light Card to the root actor
```

<a id="sym-807711"></a>

## FDisplayClusterLightCardEditor::CanAddNewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 121 · prototype

```
bool FDisplayClusterLightCardEditor::CanAddNewActor() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807601)

Комментарий исходника

```
If a Light Card can currently be added
```

<a id="sym-807712"></a>

## FDisplayClusterLightCardEditor::CanAddNewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 122 · prototype

```
bool FDisplayClusterLightCardEditor::CanAddNewActor(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807602)

<a id="sym-807713"></a>

## FDisplayClusterLightCardEditor::CutSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 125 · prototype

```
void FDisplayClusterLightCardEditor::CutSelectedActors()
```

[Разбор связанной реализации](symbols-0808.md#sym-807603)

Комментарий исходника

```
Copies any selected actors to the clipboard, and then deletes them
```

<a id="sym-807714"></a>

## FDisplayClusterLightCardEditor::CanCutSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 128 · prototype

```
bool FDisplayClusterLightCardEditor::CanCutSelectedActors()
```

[Разбор связанной реализации](symbols-0808.md#sym-807604)

Комментарий исходника

```
Determines if there are selected actors that can be cut
```

<a id="sym-807715"></a>

## FDisplayClusterLightCardEditor::CopySelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 131 · prototype

```
void FDisplayClusterLightCardEditor::CopySelectedActors(bool bShouldCut=false)
```

[Разбор связанной реализации](symbols-0808.md#sym-807605)

Комментарий исходника

```
Copies any selected actors to the clipboard
```

<a id="sym-807716"></a>

## FDisplayClusterLightCardEditor::CanCopySelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 134 · prototype

```
bool FDisplayClusterLightCardEditor::CanCopySelectedActors() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807606)

Комментарий исходника

```
Determines if there are selected actors that can be copied
```

<a id="sym-807717"></a>

## FDisplayClusterLightCardEditor::PasteActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 137 · prototype

```
TArray<AActor * > FDisplayClusterLightCardEditor::PasteActors()
```

[Разбор связанной реализации](symbols-0808.md#sym-807607)

Комментарий исходника

```
Pastes any actors in the clipboard to the current root actor
```

<a id="sym-807718"></a>

## FDisplayClusterLightCardEditor::CanPasteActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 140 · prototype

```
bool FDisplayClusterLightCardEditor::CanPasteActors() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807608)

Комментарий исходника

```
Determines if there are any actors that can be pasted from the clipboard
```

<a id="sym-807719"></a>

## FDisplayClusterLightCardEditor::DuplicateSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 143 · prototype

```
void FDisplayClusterLightCardEditor::DuplicateSelectedActors()
```

[Разбор связанной реализации](symbols-0808.md#sym-807609)

Комментарий исходника

```
Copies any selected actors to the clipboard and then pastes them
```

<a id="sym-807720"></a>

## FDisplayClusterLightCardEditor::CanDuplicateSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 146 · prototype

```
bool FDisplayClusterLightCardEditor::CanDuplicateSelectedActors() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807610)

Комментарий исходника

```
Determines if there are selected actors that can be duplicated
```

<a id="sym-807721"></a>

## FDisplayClusterLightCardEditor::RenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 149 · prototype

```
void FDisplayClusterLightCardEditor::RenameSelectedItem()
```

[Разбор связанной реализации](symbols-0808.md#sym-807611)

Комментарий исходника

```
Rename the selected item. Requires the outliner
```

<a id="sym-807722"></a>

## FDisplayClusterLightCardEditor::CanRenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 152 · prototype

```
bool FDisplayClusterLightCardEditor::CanRenameSelectedItem() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807612)

Комментарий исходника

```
If the selected item can be renamed
```

<a id="sym-807723"></a>

## FDisplayClusterLightCardEditor::RemoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 158 · prototype

```
void FDisplayClusterLightCardEditor::RemoveSelectedActors(bool bDeleteLightCardActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807613)

Комментарий исходника

```
Remove the light card from the actor
@param bDeleteLightCardActor Delete the actor from the level
```

<a id="sym-807724"></a>

## FDisplayClusterLightCardEditor::RemoveActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 165 · prototype

```
void FDisplayClusterLightCardEditor::RemoveActors(const TArray<TWeakObjectPtr<AActor>> & InActorsToRemove,bool bDeleteActors)
```

[Разбор связанной реализации](symbols-0808.md#sym-807614)

Комментарий исходника

```
Remove the given light cards from the actor
@param InActorsToRemove Actors which should be removed
@param bDeleteActors If the light cards should be deleted from the level
```

<a id="sym-807725"></a>

## FDisplayClusterLightCardEditor::CanRemoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 168 · prototype

```
bool FDisplayClusterLightCardEditor::CanRemoveSelectedActors() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807617)

Комментарий исходника

```
If the selected actors can be removed
```

<a id="sym-807726"></a>

## FDisplayClusterLightCardEditor::CanRemoveSelectedLightCardFromActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 171 · prototype

```
bool FDisplayClusterLightCardEditor::CanRemoveSelectedLightCardFromActor() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807618)

Комментарий исходника

```
If the selected light card can be removed from the actor
```

<a id="sym-807727"></a>

## FDisplayClusterLightCardEditor::CreateLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 174 · prototype

```
void FDisplayClusterLightCardEditor::CreateLightCardTemplate()
```

[Разбор связанной реализации](symbols-0808.md#sym-807619)

Комментарий исходника

```
Creates a template of the selected light card
```

<a id="sym-807728"></a>

## FDisplayClusterLightCardEditor::CanCreateLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 177 · prototype

```
bool FDisplayClusterLightCardEditor::CanCreateLightCardTemplate() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807620)

Комментарий исходника

```
Determines if there are selected light cards that can have templates created
```

<a id="sym-807729"></a>

## FDisplayClusterLightCardEditor::ToggleLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 180 · prototype

```
void FDisplayClusterLightCardEditor::ToggleLightCardLabels()
```

[Разбор связанной реализации](symbols-0808.md#sym-807621)

Комментарий исходника

```
Toggles the visible status of labels
```

<a id="sym-807730"></a>

## FDisplayClusterLightCardEditor::ShowLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 183 · prototype

```
void FDisplayClusterLightCardEditor::ShowLightCardLabels(bool bVisible)
```

[Разбор связанной реализации](symbols-0808.md#sym-807622)

Комментарий исходника

```
Display or hide labels for all included light cards
```

<a id="sym-807731"></a>

## FDisplayClusterLightCardEditor::ShouldShowLightCardLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 186 · prototype

```
bool FDisplayClusterLightCardEditor::ShouldShowLightCardLabels() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807623)

Комментарий исходника

```
If light card labels are currently toggled
```

<a id="sym-807732"></a>

## FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 189 · prototype

```
void FDisplayClusterLightCardEditor::ToggleLightCardLabelFlag(EDisplayClusterLabelFlags InFlag)
```

[Разбор связанной реализации](symbols-0808.md#sym-807624)

Комментарий исходника

```
Toggles light cards label flag
```

<a id="sym-807733"></a>

## FDisplayClusterLightCardEditor::SaveLightCardLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 192 · prototype

```
void FDisplayClusterLightCardEditor::SaveLightCardLabelFlags(EDisplayClusterLabelFlags InFlags)
```

[Разбор связанной реализации](symbols-0808.md#sym-807625)

Комментарий исходника

```
Save the light card label flags to settings
```

<a id="sym-807734"></a>

## FDisplayClusterLightCardEditor::LightCardLabelHasFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 195 · prototype

```
bool FDisplayClusterLightCardEditor::LightCardLabelHasFlag(EDisplayClusterLabelFlags FlagToCheck) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807626)

Комментарий исходника

```
If the light card label has a specific flag
```

<a id="sym-807735"></a>

## FDisplayClusterLightCardEditor::LightCardLabelDoesNotHaveFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 198 · prototype

```
bool FDisplayClusterLightCardEditor::LightCardLabelDoesNotHaveFlag(EDisplayClusterLabelFlags FlagToCheck) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807627)

Комментарий исходника

```
If the light card label is missing a specific flag
```

<a id="sym-807736"></a>

## FDisplayClusterLightCardEditor::GetLightCardLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 201 · prototype

```
EDisplayClusterLabelFlags FDisplayClusterLightCardEditor::GetLightCardLabelFlags() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807628)

Комментарий исходника

```
The current light card label flags
```

<a id="sym-807737"></a>

## FDisplayClusterLightCardEditor::GetLightCardLabelScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 204 · prototype

```
TOptional<float> FDisplayClusterLightCardEditor::GetLightCardLabelScale() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807629)

Комментарий исходника

```
Return the current light card label scale
```

<a id="sym-807738"></a>

## FDisplayClusterLightCardEditor::SetLightCardLabelScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 207 · prototype

```
void FDisplayClusterLightCardEditor::SetLightCardLabelScale(float NewValue)
```

[Разбор связанной реализации](symbols-0808.md#sym-807630)

Комментарий исходника

```
Update light card label scale
```

<a id="sym-807739"></a>

## FDisplayClusterLightCardEditor::ShowIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 210 · prototype

```
void FDisplayClusterLightCardEditor::ShowIcons(bool bVisible)
```

[Разбор связанной реализации](symbols-0808.md#sym-807631)

Комментарий исходника

```
Set all icon visibility
```

<a id="sym-807740"></a>

## FDisplayClusterLightCardEditor::ShouldShowIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 213 · prototype

```
bool FDisplayClusterLightCardEditor::ShouldShowIcons() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807632)

Комментарий исходника

```
If all icons should be visible
```

<a id="sym-807741"></a>

## FDisplayClusterLightCardEditor::GetIconScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 216 · prototype

```
TOptional<float> FDisplayClusterLightCardEditor::GetIconScale() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807633)

Комментарий исходника

```
Return the current icon scale
```

<a id="sym-807742"></a>

## FDisplayClusterLightCardEditor::SetIconScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 219 · prototype

```
void FDisplayClusterLightCardEditor::SetIconScale(float NewValue)
```

[Разбор связанной реализации](symbols-0808.md#sym-807634)

Комментарий исходника

```
Update all icons scale
```

<a id="sym-807743"></a>

## FDisplayClusterLightCardEditor::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 223 · prototype

```
void FDisplayClusterLightCardEditor::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807635)

Комментарий исходника

```
Raised when the active Display cluster root actor has been changed in the operator panel
```

<a id="sym-807744"></a>

## FDisplayClusterLightCardEditor::OnActorsSelectedExternally

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 226 · prototype

```
void FDisplayClusterLightCardEditor::OnActorsSelectedExternally(const TArray<AActor * > & Actors,bool bShouldSelect)
```

[Разбор связанной реализации](symbols-0808.md#sym-807636)

Комментарий исходника

```
Raised when a request to select or deselect actors in the operator panel is raised from outside the panel
```

<a id="sym-807745"></a>

## FDisplayClusterLightCardEditor::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 229 · prototype

```
void FDisplayClusterLightCardEditor::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0808.md#sym-807637)

Комментарий исходника

```
Registers the light card editor with the global tab manager and adds it to the operator panel's extension tab stack
```

<a id="sym-807746"></a>

## FDisplayClusterLightCardEditor::UnregisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 232 · prototype

```
void FDisplayClusterLightCardEditor::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0808.md#sym-807638)

Комментарий исходника

```
Unregisters the light card editor from the global tab manager
```

<a id="sym-807747"></a>

## FDisplayClusterLightCardEditor::RegisterLayoutExtension

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 235 · prototype

```
void FDisplayClusterLightCardEditor::RegisterLayoutExtension(FLayoutExtender & InExtender)
```

[Разбор связанной реализации](symbols-0808.md#sym-807639)

Комментарий исходника

```
Registers the light card editor tab with the operator panel using a layout extension
```

<a id="sym-807748"></a>

## FDisplayClusterLightCardEditor::SpawnViewportTab

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 238 · prototype

```
TSharedRef<SDockTab> FDisplayClusterLightCardEditor::SpawnViewportTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0808.md#sym-807640)

Комментарий исходника

```
Spawns in the viewport tab
```

<a id="sym-807749"></a>

## FDisplayClusterLightCardEditor::SpawnOutlinerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 241 · prototype

```
TSharedRef<SDockTab> FDisplayClusterLightCardEditor::SpawnOutlinerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0808.md#sym-807641)

Комментарий исходника

```
Spawns in the outliner tab
```

<a id="sym-807750"></a>

## FDisplayClusterLightCardEditor::CreateLightCardOutlinerWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 244 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateLightCardOutlinerWidget()
```

[Разбор связанной реализации](symbols-0808.md#sym-807642)

Комментарий исходника

```
Creates the widget used to show the list of light cards associated with the active root actor
```

<a id="sym-807751"></a>

## FDisplayClusterLightCardEditor::CreateLightCardTemplateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 247 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateLightCardTemplateWidget()
```

[Разбор связанной реализации](symbols-0808.md#sym-807660)

Комментарий исходника

```
Create the widget for selecting light card templates
```

<a id="sym-807752"></a>

## FDisplayClusterLightCardEditor::CreateViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 250 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateViewportWidget()
```

[Разбор связанной реализации](symbols-0808.md#sym-807643)

Комментарий исходника

```
Create the 3d viewport widget
```

<a id="sym-807753"></a>

## FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 253 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::GeneratePlaceActorsMenu()
```

[Разбор связанной реализации](symbols-0808.md#sym-807644)

Комментарий исходника

```
Generate the place actors drop down menu
```

<a id="sym-807754"></a>

## FDisplayClusterLightCardEditor::GetLightCardTemplateIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 256 · prototype

```
const FSlateBrush * FDisplayClusterLightCardEditor::GetLightCardTemplateIcon(const TWeakObjectPtr<UDisplayClusterLightCardTemplate> InTemplate) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807648)

Комментарий исходника

```
Return the correct template icon to use
```

<a id="sym-807755"></a>

## FDisplayClusterLightCardEditor::GenerateTemplateSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 259 · prototype

```
void FDisplayClusterLightCardEditor::GenerateTemplateSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807649)

Комментарий исходника

```
Generate the All Templates sub menu
```

<a id="sym-807756"></a>

## FDisplayClusterLightCardEditor::GenerateLabelsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 262 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::GenerateLabelsMenu()
```

[Разбор связанной реализации](symbols-0808.md#sym-807650)

Комментарий исходника

```
Generate the labels dropdown menu
```

<a id="sym-807757"></a>

## FDisplayClusterLightCardEditor::CreateFrustumWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 265 · prototype

```
TSharedRef<SWidget> FDisplayClusterLightCardEditor::CreateFrustumWidget()
```

[Разбор связанной реализации](symbols-0808.md#sym-807655)

Комментарий исходника

```
Creates the frustum combo box
```

<a id="sym-807758"></a>

## FDisplayClusterLightCardEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 268 · prototype

```
void FDisplayClusterLightCardEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0808.md#sym-807661)

Комментарий исходника

```
Creates the editor's command list and binds commands to it
```

<a id="sym-807759"></a>

## FDisplayClusterLightCardEditor::RegisterToolbarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 271 · prototype

```
void FDisplayClusterLightCardEditor::RegisterToolbarExtensions()
```

[Разбор связанной реализации](symbols-0808.md#sym-807665)

Комментарий исходника

```
Register any extensions for the toolbar
```

<a id="sym-807760"></a>

## FDisplayClusterLightCardEditor::RegisterMenuExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 274 · prototype

```
void FDisplayClusterLightCardEditor::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0808.md#sym-807666)

Комментарий исходника

```
Register any extensions for the menu bar
```

<a id="sym-807761"></a>

## FDisplayClusterLightCardEditor::ExtendToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 277 · prototype

```
void FDisplayClusterLightCardEditor::ExtendToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807667)

Комментарий исходника

```
Extend the toolbar for this local instance
```

<a id="sym-807762"></a>

## FDisplayClusterLightCardEditor::ExtendFileMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 280 · prototype

```
void FDisplayClusterLightCardEditor::ExtendFileMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807668)

Комментарий исходника

```
Extend the main file menu
```

<a id="sym-807763"></a>

## FDisplayClusterLightCardEditor::ExtendEditMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 283 · prototype

```
void FDisplayClusterLightCardEditor::ExtendEditMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807669)

Комментарий исходника

```
Extend the main edit menu
```

<a id="sym-807764"></a>

## FDisplayClusterLightCardEditor::RefreshPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 286 · prototype

```
void FDisplayClusterLightCardEditor::RefreshPreviewActors(EDisplayClusterLightCardEditorProxyType ProxyType=EDisplayClusterLightCardEditorProxyType::All)
```

[Разбор связанной реализации](symbols-0808.md#sym-807670)

Комментарий исходника

```
Refresh all preview actors
```

<a id="sym-807765"></a>

## FDisplayClusterLightCardEditor::RefreshPreviewStageActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 289 · prototype

```
void FDisplayClusterLightCardEditor::RefreshPreviewStageActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807671)

Комментарий исходника

```
Refresh a specific preview stage actor
```

<a id="sym-807766"></a>

## FDisplayClusterLightCardEditor::RefreshLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 292 · prototype

```
void FDisplayClusterLightCardEditor::RefreshLabels()
```

[Разбор связанной реализации](symbols-0808.md#sym-807672)

Комментарий исходника

```
Reapply the current label settings
```

<a id="sym-807767"></a>

## FDisplayClusterLightCardEditor::IsOurObject

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 300 · prototype

```
bool FDisplayClusterLightCardEditor::IsOurObject(UObject * InObject,EDisplayClusterLightCardEditorProxyType & OutProxyType) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807673)

Комментарий исходника

```
Check if an object is managed by us
@param InObject The object to compare
@param OutProxyType The type of the object
@return True if our object, false if not
```

<a id="sym-807768"></a>

## FDisplayClusterLightCardEditor::BindCompileDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 303 · prototype

```
void FDisplayClusterLightCardEditor::BindCompileDelegates()
```

[Разбор связанной реализации](symbols-0808.md#sym-807675)

Комментарий исходника

```
Bind delegates to when a BP compiles
```

<a id="sym-807769"></a>

## FDisplayClusterLightCardEditor::RemoveCompileDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 306 · prototype

```
void FDisplayClusterLightCardEditor::RemoveCompileDelegates()
```

[Разбор связанной реализации](symbols-0808.md#sym-807676)

Комментарий исходника

```
Remove compile delegates from a BP
```

<a id="sym-807770"></a>

## FDisplayClusterLightCardEditor::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 309 · prototype

```
void FDisplayClusterLightCardEditor::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807677)

Комментарий исходника

```
When a property on the actor has changed
```

<a id="sym-807771"></a>

## FDisplayClusterLightCardEditor::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 312 · prototype

```
void FDisplayClusterLightCardEditor::OnLevelActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807678)

Комментарий исходника

```
Raised when the user adds an actor to the level
```

<a id="sym-807772"></a>

## FDisplayClusterLightCardEditor::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 315 · prototype

```
void FDisplayClusterLightCardEditor::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807679)

Комментарий исходника

```
Raised when the user deletes an actor from the level
```

<a id="sym-807773"></a>

## FDisplayClusterLightCardEditor::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 318 · prototype

```
void FDisplayClusterLightCardEditor::OnBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0808.md#sym-807681)

Комментарий исходника

```
Raised when a supported blueprint is compiled
```

<a id="sym-807774"></a>

## FDisplayClusterLightCardEditor::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 321 · prototype

```
void FDisplayClusterLightCardEditor::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807682)

Комментарий исходника

```
Raised when any object is transacted
```

<a id="sym-807775"></a>

## FDisplayClusterLightCardEditor::AddRecentlyPlacedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 324 · prototype

```
void FDisplayClusterLightCardEditor::AddRecentlyPlacedItem(const FDisplayClusterLightCardEditorRecentItem & InItem)
```

[Разбор связанной реализации](symbols-0808.md#sym-807683)

Комментарий исходника

```
Add an item to recently placed list. Reorders matching items to the top of the list and trims the list
```

<a id="sym-807776"></a>

## FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 327 · prototype

```
void FDisplayClusterLightCardEditor::CleanupRecentlyPlacedItems()
```

[Разбор связанной реализации](symbols-0808.md#sym-807685)

Комментарий исходника

```
Make sure no invalid entries are present
```

<a id="sym-807777"></a>

## FDisplayClusterLightCardEditor::DoOutlinerFoldersNeedEditorDelegates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditor.h, строка 335 · prototype

```
bool FDisplayClusterLightCardEditor::DoOutlinerFoldersNeedEditorDelegates() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807687)

Комментарий исходника

```
Checks if it is possible only one or more folders - and no actors - are selected in the outliner
They require editor delegates fired when executing some generic commands

@return true if the outliner is valid and no actor is selected
```

<a id="sym-807778"></a>

## FDisplayClusterLightCardEditorCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorCommands.cpp, строка 8 · function

```
void FDisplayClusterLightCardEditorCommands::RegisterCommands()
```

AST · строки 8–52

```
10 Вызывает UI_COMMAND(ResetCamera, "Reset Camera", "Resets the camera to focus on the mesh", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(FrameSelection, "Frame Selection", "Frames the selected items in the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
13 Вызывает UI_COMMAND(PerspectiveProjection, "Perspective", "A perspective projection from the stage's view point", EUserInterfaceActionType::RadioButton, FInputChord())
14 Вызывает UI_COMMAND(OrthographicProjection, "Orthographic", "An orthographic projection from the stage's view point", EUserInterfaceActionType::RadioButton, FInputChord())
15 Вызывает UI_COMMAND(AzimuthalProjection, "Dome", "A hemispherical projection from the stage's view point", EUserInterfaceActionType::RadioButton, FInputChord())
16 Вызывает UI_COMMAND(UVProjection, "UV", "A UV projection that flattens the stage's meshes based on their UV coordinates", EUserInterfaceActionType::RadioButton, FInputChord())
18 Вызывает UI_COMMAND(ViewOrientationTop, "Top", "Orient the view to look at the top of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::J))
19 Вызывает UI_COMMAND(ViewOrientationBottom, "Bottom", "Orient the view look at the bottom of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::J))
20 Вызывает UI_COMMAND(ViewOrientationLeft, "Left", "Orient the view to look at the left of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::K))
21 Вызывает UI_COMMAND(ViewOrientationRight, "Right", "Orient the view to look at the right of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::K))
22 Вызывает UI_COMMAND(ViewOrientationFront, "Front", "Orient the view to look at the front of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::H))
23 Вызывает UI_COMMAND(ViewOrientationBack, "Back", "Orient the view to look at the back of the stage", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::H))
25 Ветка препроцессора — #if PLATFORM_MAC
26   Вызывает UI_COMMAND(CycleEditorWidgetCoordinateSystem, "Cycle Transform Coordinate System", "Cycles the transform gizmo coordinate systems between cartesian and spherical coordinates", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command, EKeys::Tilde))
27   Ветка препроцессора — #else
28     Вызывает UI_COMMAND(CycleEditorWidgetCoordinateSystem, "Cycle Transform Coordinate System", "Cycles the transform gizmo coordinate systems between cartesian and spherical coordinates", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Tilde))
31 Вызывает UI_COMMAND(SphericalCoordinateSystem, "Spherical Coordinate System", "Move objects using latitude and longitude", EUserInterfaceActionType::RadioButton, FInputChord())
32 Вызывает UI_COMMAND(CartesianCoordinateSystem, "Cartesian Coordinate System", "Move objects using X, Y, and Z axes", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает UI_COMMAND(AddNewLightCard, "Light Card", "Add and assign a new Light Card to the actor", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(AddNewFlag, "Flag", "Add and assign a new light control flag", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(AddExistingLightCard, "Import Existing Content", "Add an existing Light Card to the actor", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(RemoveLightCard, "Remove from Actor", "Remove the Light Card from the actor but do not delete it", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(PasteHere, "Paste Here", "Paste clipboard contents at the click location", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(SaveLightCardTemplate, "Save As Template", "Save a template of the light card's appearance", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::S))
42 Вызывает UI_COMMAND(DrawLightCard, "Draw Light Card", "Draw polygon light card on viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
44 Вызывает UI_COMMAND(ToggleAllLabels, "Labels", "Display labels in the preview and wall", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(ToggleLabelsVisibleInEditor, "Labels Visible in Editor", "Display labels in the editor", EUserInterfaceActionType::ToggleButton, FInputChord())
46 Вызывает UI_COMMAND(ToggleLabelsHiddenInGame, "Labels Hidden in Game", "Hide labels from displaying on the wall when running as -game", EUserInterfaceActionType::ToggleButton, FInputChord())
49 Вызывает UI_COMMAND(ToggleLightCardLabels, "Show Labels", "Display labels on light cards in the preview and wall", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(ToggleIconVisibility, "Icons", "Display icons in the light card editor where applicable", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-807779"></a>

## FDisplayClusterLightCardEditorCommands::FDisplayClusterLightCardEditorCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorCommands.h, строка 15 · function

```
FDisplayClusterLightCardEditorCommands::FDisplayClusterLightCardEditorCommands()
```

AST · строки 15–20

```
16 Инициализирует — : TCommands<FDisplayClusterLightCardEditorCommands>(TEXT("DisplayClusterLightCardEditor"), NSLOCTEXT("Contexts", "DisplayClusterLightCardEditor", "Display Cluster LightCard Editor"), NAME_None, FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName())
20 Пустое тело функции.
```

<a id="sym-807780"></a>

## FDisplayClusterLightCardEditorCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorCommands.h, строка 22 · prototype

```
void FDisplayClusterLightCardEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0808.md#sym-807778)

<a id="sym-807781"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(DisplayClusterLightCardEditorLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-807782"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(DisplayClusterLightCardEditorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-807783"></a>

## FDisplayClusterLightCardEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 32 · function

```
void FDisplayClusterLightCardEditorModule::StartupModule()
```

AST · строки 32–46

```
34 Вызывает RegisterSettings()
35 Вызывает RegisterDetailCustomizations()
36 Вызывает FDisplayClusterLightCardEditorCommands::Register()
38 Если (FModuleManager::Get().IsModuleLoaded(IDisplayClusterOperator::ModuleName))
40   Вызывает RegisterOperatorApp()
42 Иначе
44   Записывает в ModuleChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FDisplayClusterLightCardEditorModule::HandleModuleChanged)
```

<a id="sym-807784"></a>

## FDisplayClusterLightCardEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 48 · function

```
void FDisplayClusterLightCardEditorModule::ShutdownModule()
```

AST · строки 48–60

```
50 Вызывает UnregisterSettings()
51 Вызывает UnregisterDetailCustomizations()
52 Вызывает UnregisterOperatorApp()
54 Если (ModuleChangedHandle.IsValid())
56   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
59 Вызывает FDisplayClusterLightCardEditorCommands::Unregister()
```

<a id="sym-807785"></a>

## FDisplayClusterLightCardEditorModule::ShowLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 62 · function

```
void FDisplayClusterLightCardEditorModule::ShowLabels(const FLabelArgs & InArgs)
```

AST · строки 62–80

```
64 Вызывает check(InArgs.RootActor != nullptr)
66 Объявляет — UDisplayClusterLightCardEditorProjectSettings* ProjectSettings = GetMutableDefault<UDisplayClusterLightCardEditorProjectSettings>();
68 Вызывает ProjectSettings->Modify()
69 Записывает в ProjectSettings->bDisplayLightCardLabels значение InArgs.bVisible
70 Записывает в ProjectSettings->LightCardLabelScale значение InArgs.Scale
72 Объявляет — TSet<ADisplayClusterLightCardActor*> RootActorLightCardActors;
73 Вызывает UDisplayClusterBlueprintLib::FindLightCardsForRootActor(InArgs.RootActor, RootActorLightCardActors)
75 Перебор — for (ADisplayClusterLightCardActor* LightCardActor : RootActorLightCardActors)
77   Вызывает LightCardActor->Modify(false)
78   Вызывает LightCardActor->ShowLightCardLabel(InArgs)
```

<a id="sym-807786"></a>

## FDisplayClusterLightCardEditorModule::GetDefaultLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 82 · function

```
UDisplayClusterStageActorTemplate * FDisplayClusterLightCardEditorModule::GetDefaultLightCardTemplate() const
```

AST · строки 82–86

```
84 Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
85 Возвращает Settings->DefaultLightCardTemplate.LoadSynchronous()
```

<a id="sym-807787"></a>

## FDisplayClusterLightCardEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 88 · function

```
void FDisplayClusterLightCardEditorModule::RegisterSettings()
```

AST · строки 88–100

```
90 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
92   Объявляет — UDisplayClusterLightCardEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorProjectSettings>();
94   Вызывает Settings->SetFlags(RF_Transactional)
95   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "nDisplayICVFXEditor", LOCTEXT("nDisplayICVFXEditorName", "nDisplay - ICVFX Editor"), LOCTEXT("nDisplayICVFXEditorDescription", "Configure settings for the nDisplay ICVFX Editor."), Settings)
```

<a id="sym-807788"></a>

## FDisplayClusterLightCardEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 102 · function

```
void FDisplayClusterLightCardEditorModule::UnregisterSettings()
```

AST · строки 102–108

```
104 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
106   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "nDisplayLightCardEditor")
```

<a id="sym-807789"></a>

## FDisplayClusterLightCardEditorModule::RegisterDetailCustomizations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 110 · function

```
void FDisplayClusterLightCardEditorModule::RegisterDetailCustomizations()
```

AST · строки 110–115

```
112 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
114 Вызывает REGISTER_OBJECT_LAYOUT(ADisplayClusterLightCardActor, FDisplayClusterLightCardActorDetails)
```

<a id="sym-807790"></a>

## FDisplayClusterLightCardEditorModule::UnregisterDetailCustomizations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 117 · function

```
void FDisplayClusterLightCardEditorModule::UnregisterDetailCustomizations()
```

AST · строки 117–129

```
119 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
120 Если (PropertyModule)
122   Перебор — for (const FName& ClassName : RegisteredClassLayoutNames)
124     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
128 Вызывает RegisteredClassLayoutNames.Empty()
```

<a id="sym-807791"></a>

## FDisplayClusterLightCardEditorModule::RegisterOperatorApp

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 131 · function

```
void FDisplayClusterLightCardEditorModule::RegisterOperatorApp()
```

AST · строки 131–134

```
133 Записывает в OperatorAppHandle значение IDisplayClusterOperator::Get().RegisterApp(IDisplayClusterOperator::FOnGetAppInstance::CreateStatic(&FDisplayClusterLightCardEditor::MakeInstance))
```

<a id="sym-807792"></a>

## FDisplayClusterLightCardEditorModule::UnregisterOperatorApp

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 136 · function

```
void FDisplayClusterLightCardEditorModule::UnregisterOperatorApp()
```

AST · строки 136–142

```
138 Если (IDisplayClusterOperator* OperatorModule = FModuleManager::GetModulePtr<IDisplayClusterOperator>(IDisplayClusterOperator::ModuleName))
140   Вызывает OperatorModule->UnregisterApp(OperatorAppHandle)
```

<a id="sym-807793"></a>

## FDisplayClusterLightCardEditorModule::HandleModuleChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 144 · function

```
void FDisplayClusterLightCardEditorModule::HandleModuleChanged(FName InModuleName,EModuleChangeReason InChangeReason)
```

AST · строки 144–152

```
146 Если (InModuleName == IDisplayClusterOperator::ModuleName && InChangeReason == EModuleChangeReason::ModuleLoaded)
148   Вызывает RegisterOperatorApp()
149   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
150   Вызывает ModuleChangedHandle.Reset()
```

<a id="sym-807794"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.cpp, строка 154 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterLightCardEditorModule,DisplayClusterLightCardEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-807795"></a>

## FDisplayClusterLightCardEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 15 · prototype

```
void FDisplayClusterLightCardEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807783)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-807796"></a>

## FDisplayClusterLightCardEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 16 · prototype

```
void FDisplayClusterLightCardEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0808.md#sym-807784)

<a id="sym-807797"></a>

## FDisplayClusterLightCardEditorModule::ShowLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 18 · prototype

```
void FDisplayClusterLightCardEditorModule::ShowLabels(const FLabelArgs & InArgs)
```

[Разбор связанной реализации](symbols-0808.md#sym-807785)

<a id="sym-807798"></a>

## FDisplayClusterLightCardEditorModule::GetDefaultLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 19 · prototype

```
UDisplayClusterStageActorTemplate * FDisplayClusterLightCardEditorModule::GetDefaultLightCardTemplate() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807786)

<a id="sym-807799"></a>

## FDisplayClusterLightCardEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 22 · prototype

```
void FDisplayClusterLightCardEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0808.md#sym-807787)

<a id="sym-807800"></a>

## FDisplayClusterLightCardEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 23 · prototype

```
void FDisplayClusterLightCardEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0808.md#sym-807788)

<a id="sym-807801"></a>

## FDisplayClusterLightCardEditorModule::RegisterDetailCustomizations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 25 · prototype

```
void FDisplayClusterLightCardEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0808.md#sym-807789)

<a id="sym-807802"></a>

## FDisplayClusterLightCardEditorModule::UnregisterDetailCustomizations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 26 · prototype

```
void FDisplayClusterLightCardEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0808.md#sym-807790)

<a id="sym-807803"></a>

## FDisplayClusterLightCardEditorModule::RegisterOperatorApp

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 28 · prototype

```
void FDisplayClusterLightCardEditorModule::RegisterOperatorApp()
```

[Разбор связанной реализации](symbols-0808.md#sym-807791)

<a id="sym-807804"></a>

## FDisplayClusterLightCardEditorModule::UnregisterOperatorApp

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 29 · prototype

```
void FDisplayClusterLightCardEditorModule::UnregisterOperatorApp()
```

[Разбор связанной реализации](symbols-0808.md#sym-807792)

<a id="sym-807805"></a>

## FDisplayClusterLightCardEditorModule::HandleModuleChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorModule.h, строка 31 · prototype

```
void FDisplayClusterLightCardEditorModule::HandleModuleChanged(FName InModuleName,EModuleChangeReason InChangeReason)
```

[Разбор связанной реализации](symbols-0808.md#sym-807793)

<a id="sym-807806"></a>

## FDisplayClusterLightCardEditorStyle::FDisplayClusterLightCardEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorStyle.cpp, строка 11 · function

```
FDisplayClusterLightCardEditorStyle::FDisplayClusterLightCardEditorStyle()
```

AST · строки 11–81

```
11 Инициализирует — : FSlateStyleSet("DisplayClusterLightCardEditorStyle")
13 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
14 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
17 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/nDisplay/Content/"))
18 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
22 Вызывает Set("DisplayClusterLightCardEditor.Labels", new CORE_IMAGE_BRUSH_SVG("Starship/Common/IssueTracker", Icon16x16))
23 Вызывает Set("DisplayClusterLightCardEditor.IconSymbol", new CORE_IMAGE_BRUSH_SVG("Starship/Common/IssueTracker", Icon16x16))
28 Вызывает Set("DisplayClusterLightCardEditor.LabelSymbol", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/LabelSymbol", Icon16x16))
30 Вызывает Set("DisplayClusterLightCardEditor.UV", new IMAGE_BRUSH_SVG("Icons/LightCard/LightCardUV", Icon16x16))
31 Вызывает Set("DisplayClusterLightCardEditor.Dome", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/Dome", Icon16x16))
32 Вызывает Set("DisplayClusterLightCardEditor.Orthographic", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/Orthographic", Icon16x16))
34 Вызывает Set("DisplayClusterLightCardEditor.DrawPoly", new IMAGE_BRUSH("Icons/OperatorPanel/PolyPath_40x", Icon40x40))
35 Вызывает Set("DisplayClusterLightCardEditor.ActorHidden", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/ActorHidden", Icon16x16))
36 Вызывает Set("DisplayClusterLightCardEditor.ActorNotHidden", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/ActorNotHidden", Icon16x16))
37 Вызывает Set("DisplayClusterLightCardEditor.Template", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/Template", Icon16x16))
38 Вызывает Set("DisplayClusterLightCardEditor.FrustumOnTop", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/FrustumOnTop", Icon16x16))
39 Вызывает Set("DisplayClusterLightCardEditor.FrustumUnderneath", new IMAGE_BRUSH_SVG("Icons/OperatorPanel/FrustumUnderneath", Icon16x16))
40 Вызывает Set("DisplayClusterLightCardEditor.ViewportsFrozen", new IMAGE_BRUSH_SVG("Icons/Viewport/nDisplayFrozen_16", Icon16x16))
45 Объявляет — const FCheckBoxStyle& ToggleButtonCheckboxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
46 Объявляет — FCheckBoxStyle DrawLightcardsToggleButtonStyle = ToggleButtonCheckboxStyle;
49 Объявляет — constexpr float CornerRadius = 5.0f;
53 Объявляет — FLinearColor WarningColor = FStyleColors::Warning.GetSpecifiedColor();
54 Объявляет — const FSlateRoundedBoxBrush WarningBrush(WarningColor, CornerRadius, WarningColor, 1.0f);
56 Объявляет — FLinearColor WarningHoveredColor = FStyleColors::Warning.GetSpecifiedColor();
57 Записывает в WarningHoveredColor.R значение FMath::Min(1.0f, WarningHoveredColor.R * 1.5f)
58 Записывает в WarningHoveredColor.G значение FMath::Min(1.0f, WarningHoveredColor.G * 1.5f)
59 Записывает в WarningHoveredColor.B значение FMath::Min(1.0f, WarningHoveredColor.B * 1.5f)
60 Объявляет — const FSlateRoundedBoxBrush WarningHoveredBrush(WarningHoveredColor, CornerRadius, WarningHoveredColor, 1.0f);
62 Объявляет — FLinearColor WarningPressedColor = FStyleColors::Warning.GetSpecifiedColor();
63 Записывает в WarningPressedColor.A значение .50f
64 Объявляет — const FSlateRoundedBoxBrush WarningPressedBrush(WarningPressedColor, CornerRadius, WarningPressedColor, 1.0f);
67 Вызывает DrawLightcardsToggleButtonStyle.SetCheckedImage(WarningBrush)
68 Вызывает DrawLightcardsToggleButtonStyle.SetCheckedHoveredImage(WarningHoveredBrush)
69 Вызывает DrawLightcardsToggleButtonStyle.SetCheckedPressedImage(WarningPressedBrush)
72 Вызывает DrawLightcardsToggleButtonStyle .SetCheckedForegroundColor(FStyleColors::ForegroundInverted) .SetCheckedHoveredForegroundColor(FStyleColors::ForegroundInverted) .SetCheckedPressedForegroundColor(FStyleColors::ForegroundInverted)
77 Вызывает Set("DisplayClusterLightCardEditor.DrawLightcardsToggleButton", DrawLightcardsToggleButtonStyle)
80 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-807807"></a>

## FDisplayClusterLightCardEditorStyle::FDisplayClusterLightCardEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorStyle.h, строка 18 · prototype

```
FDisplayClusterLightCardEditorStyle::FDisplayClusterLightCardEditorStyle()
```

[Разбор связанной реализации](symbols-0808.md#sym-807806)

<a id="sym-807808"></a>

## FDisplayClusterLightCardEditorStyle::~FDisplayClusterLightCardEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorStyle.h, строка 20 · function

```
FDisplayClusterLightCardEditorStyle::~FDisplayClusterLightCardEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-807809"></a>

## FDisplayClusterLightCardEditorStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorStyle.h, строка 25 · function

```
FDisplayClusterLightCardEditorStyle & FDisplayClusterLightCardEditorStyle::Get()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static FDisplayClusterLightCardEditorStyle Inst;
28 Возвращает Inst
```

<a id="sym-807810"></a>

## UE::DisplayClusterLightCardEditorUtils::IsManagedActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.cpp, строка 13 · function

```
bool UE::DisplayClusterLightCardEditorUtils::IsManagedActor(const AActor * InActor)
```

Границы Ctags · строки 13–16

```
15 Возвращает InActor && InActor->Implements<UDisplayClusterStageActor>()
```

<a id="sym-807811"></a>

## UE::DisplayClusterLightCardEditorUtils::IsProxySelectable

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.cpp, строка 18 · function

```
bool UE::DisplayClusterLightCardEditorUtils::IsProxySelectable(const AActor * InActor)
```

Возвращает результат IsManagedActor с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–22

```
21 Возвращает IsManagedActor(InActor)
```

<a id="sym-807812"></a>

## UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.cpp, строка 24 · function

```
TSet<UClass * > UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses()
```

Границы Ctags · строки 24–74

```
26 Объявляет — TSet<UClass*> OutClasses;
28 Объявляет — auto ShouldAddNativeClass = [] (const UClass* Class) -> bool { return Class->ImplementsInterface(UDisplayClusterStageActor::StaticClass()) && Class->IsNative() && !Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract) && !Class->GetName().StartsWith(TEXT("SKEL_")) && !Class->GetName().StartsWith(TEXT("REINST_")); };
36 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
38   Объявляет — UClass* Class = *ClassIt;
40   Если (ShouldAddNativeClass(Class))
42     Вызывает OutClasses.Add(Class)
47 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
49 Объявляет — TSet<FTopLevelAssetPath> InheritedInterfacePaths;
50 Вызывает AssetRegistry.GetDerivedClassNames({UDisplayClusterStageActor::StaticClass()->GetClassPathName()}, {}, InheritedInterfacePaths)
53 Объявляет — TArray<FAssetData> OutAssets;
54 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), OutAssets, true)
56 Перебор — for (const FAssetData& Asset : OutAssets)
58   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = Asset.TagsAndValues.FindTag(TEXT("GeneratedClass"));
59   Если (Result.IsSet())
61     Объявляет — const FString& GeneratedClassPathPtr = Result.GetValue();
62     Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(*GeneratedClassPathPtr));
63     Если (InheritedInterfacePaths.Contains(ClassObjectPath))
65       Объявляет — TSoftObjectPtr<UClass> SoftObjectPtr = TSoftObjectPtr<UClass>(FSoftObjectPath(ClassObjectPath.ToString()));
66       Если (UClass* Class = SoftObjectPtr.LoadSynchronous())
68         Вызывает OutClasses.Add(Class)
73 Возвращает OutClasses
```

<a id="sym-807813"></a>

## UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses::__anon62dc0eb90102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.cpp, строка 29 · function

```
bool UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses::__anon62dc0eb90102(const UClass* Class)
```

Лямбда AST · строки 29–33

```
28 Захват лямбды — []
30 Возвращает Class->ImplementsInterface(UDisplayClusterStageActor::StaticClass()) && Class->IsNative() && !Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract) && !Class->GetName().StartsWith(TEXT("SKEL_")) && !Class->GetName().StartsWith(TEXT("REINST_"))
```

<a id="sym-807814"></a>

## UE::DisplayClusterLightCardEditorUtils::IsManagedActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.h, строка 12 · prototype

```
bool UE::DisplayClusterLightCardEditorUtils::IsManagedActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807810)

Комментарий исходника

```
Check if the given actor is of a type that should be managed by the light card editor
```

<a id="sym-807815"></a>

## UE::DisplayClusterLightCardEditorUtils::IsProxySelectable

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.h, строка 15 · prototype

```
bool UE::DisplayClusterLightCardEditorUtils::IsProxySelectable(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807811)

Комментарий исходника

```
Check if the given actor is of a type that is selectable in the light card editor
```

<a id="sym-807816"></a>

## UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/DisplayClusterLightCardEditorUtils.h, строка 18 · prototype

```
TSet<UClass * > UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses()
```

[Разбор связанной реализации](symbols-0808.md#sym-807812)

Комментарий исходника

```
Discover all classes implementing or inheriting the stage actor interface
```

<a id="sym-807817"></a>

## UDisplayClusterLightCardTemplate::GetTemplateActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplate.h, строка 20 · function

```
AActor * UDisplayClusterLightCardTemplate::GetTemplateActor() const
```

AST · строки 20–20

```
20 Возвращает LightCardActor
```

<a id="sym-807818"></a>

## FDisplayClusterLightCardTemplateDragDropOp::New

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.cpp, строка 7 · function

```
TSharedRef<FDisplayClusterLightCardTemplateDragDropOp> FDisplayClusterLightCardTemplateDragDropOp::New(TWeakObjectPtr<UDisplayClusterLightCardTemplate> InTemplate)
```

AST · строки 7–15

```
10 Объявляет — TSharedRef<FDisplayClusterLightCardTemplateDragDropOp> DragDropOp = MakeShared<FDisplayClusterLightCardTemplateDragDropOp>();
11 Записывает в DragDropOp->LightCardTemplate значение InTemplate
12 Записывает в DragDropOp->MouseCursor значение EMouseCursor::GrabHandClosed
14 Возвращает DragDropOp
```

<a id="sym-807819"></a>

## FDisplayClusterLightCardTemplateDragDropOp::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.cpp, строка 17 · function

```
void FDisplayClusterLightCardTemplateDragDropOp::Construct()
```

AST · строки 17–23

```
19 Записывает в DefaultHoverText значение GetHoverText()
20 Вызывает ResetToDefaultToolTip()
22 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-807820"></a>

## FDisplayClusterLightCardTemplateDragDropOp::SetDropAsInvalid

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.cpp, строка 25 · function

```
void FDisplayClusterLightCardTemplateDragDropOp::SetDropAsInvalid(FText Message)
```

AST · строки 25–31

```
27 Записывает в bCanBeDropped значение false
28 Записывает в CurrentHoverText значение !Message.IsEmpty() ? FText::Format(LOCTEXT("HoverText_Formatted", "{0}: {1}"), GetHoverText(), Message) : DefaultHoverText
30 Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
```

<a id="sym-807821"></a>

## FDisplayClusterLightCardTemplateDragDropOp::SetDropAsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.cpp, строка 33 · function

```
void FDisplayClusterLightCardTemplateDragDropOp::SetDropAsValid(FText Message)
```

AST · строки 33–39

```
35 Записывает в bCanBeDropped значение true
36 Записывает в CurrentHoverText значение !Message.IsEmpty() ? FText::Format(LOCTEXT("HoverText_Formatted", "{0}: {1}"), GetHoverText(), Message) : DefaultHoverText
38 Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
```

<a id="sym-807822"></a>

## FDisplayClusterLightCardTemplateDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 13 · function

```
FDisplayClusterLightCardTemplateDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDisplayClusterLightCardTemplateDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 13–17

```
17 Пустое тело функции.
```

<a id="sym-807823"></a>

## FDisplayClusterLightCardTemplateDragDropOp::New

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 19 · prototype

```
TSharedRef<FDisplayClusterLightCardTemplateDragDropOp> FDisplayClusterLightCardTemplateDragDropOp::New(TWeakObjectPtr<UDisplayClusterLightCardTemplate> InTemplate)
```

[Разбор связанной реализации](symbols-0808.md#sym-807818)

<a id="sym-807824"></a>

## FDisplayClusterLightCardTemplateDragDropOp::GetTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 21 · function

```
TWeakObjectPtr<UDisplayClusterLightCardTemplate> FDisplayClusterLightCardTemplateDragDropOp::GetTemplate() const
```

AST · строки 21–21

```
21 Возвращает LightCardTemplate
```

<a id="sym-807825"></a>

## FDisplayClusterLightCardTemplateDragDropOp::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 25 · prototype

```
void FDisplayClusterLightCardTemplateDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0808.md#sym-807819)

<a id="sym-807826"></a>

## FDisplayClusterLightCardTemplateDragDropOp::SetDropAsInvalid

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 29 · prototype

```
void FDisplayClusterLightCardTemplateDragDropOp::SetDropAsInvalid(FText Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0808.md#sym-807820)

<a id="sym-807827"></a>

## FDisplayClusterLightCardTemplateDragDropOp::SetDropAsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 30 · prototype

```
void FDisplayClusterLightCardTemplateDragDropOp::SetDropAsValid(FText Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0808.md#sym-807821)

<a id="sym-807828"></a>

## FDisplayClusterLightCardTemplateDragDropOp::CanBeDropped

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 31 · function

```
bool FDisplayClusterLightCardTemplateDragDropOp::CanBeDropped() const
```

AST · строки 31–31

```
31 Возвращает bCanBeDropped
```

<a id="sym-807829"></a>

## FDisplayClusterLightCardTemplateDragDropOp::GetHoverText

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateDragDropOp.h, строка 34 · function

```
FText FDisplayClusterLightCardTemplateDragDropOp::GetHoverText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FText::GetEmpty()
```

<a id="sym-807830"></a>

## UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateHelpers.cpp, строка 10 · function

```
TArray<UDisplayClusterLightCardTemplate * > UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates(bool bFavoritesOnly)
```

Границы Ctags · строки 10–30

```
12 Объявляет — TArray<UDisplayClusterLightCardTemplate*> OutLightCardTemplates;
14 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
16 Объявляет — TArray<FAssetData> TemplateAssets;
17 Объявляет — const FTopLevelAssetPath ClassPath = UDisplayClusterLightCardTemplate::StaticClass()->GetClassPathName();
18 Вызывает AssetRegistry.GetAssetsByClass(ClassPath, TemplateAssets, true)
20 Перебор — for (const FAssetData& AssetData : TemplateAssets)
22   Объявляет — UDisplayClusterLightCardTemplate* AssetObject = CastChecked<UDisplayClusterLightCardTemplate>(AssetData.GetAsset());
23   Если (!bFavoritesOnly || AssetObject->bIsFavorite)
25     Вызывает OutLightCardTemplates.Add(AssetObject)
29 Возвращает OutLightCardTemplates
```

<a id="sym-807831"></a>

## UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/DisplayClusterLightCardTemplateHelpers.h, строка 17 · prototype

```
TArray<UDisplayClusterLightCardTemplate * > UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates(bool bFavoritesOnly=false)
```

[Разбор связанной реализации](symbols-0808.md#sym-807830)

Комментарий исходника

```
Load and return all light card templates

@param bFavoritesOnly only return light card templates that are marked as a user favorite
@return the light card template objects, loaded from their asset
```

<a id="sym-807832"></a>

## SLightCardTemplateTreeItemRow::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 31 · function

```
SLightCardTemplateTreeItemRow::SLATE_BEGIN_ARGS(SLightCardTemplateTreeItemRow)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-807833"></a>

## SLightCardTemplateTreeItemRow::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 36 · function

```
void SLightCardTemplateTreeItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<SDisplayClusterLightCardTemplateList> & InTemplateList,const TSharedPtr<SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem> InLightCardTreeItem)
```

AST · строки 36–48

```
40 Записывает в LightCardTreeItem значение InLightCardTreeItem
41 Записывает в OwningTemplateListPtr значение InTemplateList
43 Вызывает SMultiColumnTableRow<TSharedPtr<SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem>>::Construct( SMultiColumnTableRow<TSharedPtr<SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem>>::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnDragDetected(this, &SLightCardTemplateTreeItemRow::HandleDragDetected) , InOwnerTable)
```

<a id="sym-807834"></a>

## SLightCardTemplateTreeItemRow::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 50 · function

```
TSharedRef<SWidget> SLightCardTemplateTreeItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 50–98

```
52 Если (ColumnName == DisplayClusterLightCardTemplateListColumnNames::LightCardTemplateName)
54   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SAssignNew(FavoriteIcon, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseButtonDown(this, &SLightCardTemplateTreeItemRow::OnFavoriteMouseDown) [ SNew(SImage) .Image(this, &SLightCardTemplateTreeItemRow::GetFavoriteIcon) .ToolTipText(LOCTEXT("FavoriteToolTip", "Favorite this template")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1, 6, 1)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SLightCardTemplateTreeItemRow::GetLightCardIcon) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SLightCardTemplateTreeItemRow::GetLightCardDisplayName) ]
97 Возвращает SNullWidget::NullWidget
```

<a id="sym-807835"></a>

## SLightCardTemplateTreeItemRow::GetLightCardDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 101 · function

```
FText SLightCardTemplateTreeItemRow::GetLightCardDisplayName() const
```

AST · строки 101–111

```
103 Объявляет — FString ItemName = TEXT("");
104 Если (LightCardTreeItem.IsValid())
106   Объявляет — const TSharedPtr<SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem> LightCardTreeItemPin = LightCardTreeItem.Pin();
107   Записывает в ItemName значение LightCardTreeItemPin->TemplateName.ToString()
110 Возвращает FText::FromString(*ItemName)
```

<a id="sym-807836"></a>

## SLightCardTemplateTreeItemRow::GetLightCardIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 113 · function

```
const FSlateBrush * SLightCardTemplateTreeItemRow::GetLightCardIcon() const
```

AST · строки 113–128

```
115 Если (LightCardTreeItem.IsValid())
117   Если (LightCardTreeItem.Pin()->SlateBrush.IsValid())
119     Возвращает LightCardTreeItem.Pin()->SlateBrush.Get()
121   Если (LightCardTreeItem.Pin()->LightCardTemplate.IsValid())
123     Возвращает FSlateIconFinder::FindIconBrushForClass(LightCardTreeItem.Pin()->LightCardTemplate->GetClass())
127 Возвращает nullptr
```

<a id="sym-807837"></a>

## SLightCardTemplateTreeItemRow::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 130 · function

```
FReply SLightCardTemplateTreeItemRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 130–144

```
132 Если (OwningTemplateListPtr.IsValid() && OwningTemplateListPtr.Pin()->IsDragDropEnabled() && LightCardTreeItem.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
135   Объявляет — const TSharedPtr<FDragDropOperation> DragDropOp = FDisplayClusterLightCardTemplateDragDropOp::New(LightCardTreeItem.Pin()->LightCardTemplate);
137   Если (DragDropOp.IsValid())
139     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
143 Возвращает FReply::Unhandled()
```

<a id="sym-807838"></a>

## SLightCardTemplateTreeItemRow::GetFavoriteIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 146 · function

```
const FSlateBrush * SLightCardTemplateTreeItemRow::GetFavoriteIcon() const
```

AST · строки 146–151

```
148 Объявляет — const bool bIsFavorite = (LightCardTreeItem.IsValid() && LightCardTreeItem.Pin()->LightCardTemplate.IsValid()) ? LightCardTreeItem.Pin()->LightCardTemplate->bIsFavorite : false;
149 Объявляет — const FName FavoriteIconName = bIsFavorite ? "DetailsView.PropertyIsFavorite" : "DetailsView.PropertyIsNotFavorite";
150 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), FavoriteIconName).GetIcon()
```

<a id="sym-807839"></a>

## SLightCardTemplateTreeItemRow::OnFavoriteMouseDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 153 · function

```
FReply SLightCardTemplateTreeItemRow::OnFavoriteMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 153–167

```
155 Если (LightCardTreeItem.IsValid() && LightCardTreeItem.Pin()->LightCardTemplate.IsValid())
157   Записывает в LightCardTreeItem.Pin()->LightCardTemplate->bIsFavorite значение !LightCardTreeItem.Pin()->LightCardTemplate->bIsFavorite
158   Вызывает LightCardTreeItem.Pin()->LightCardTemplate->PostEditChange()
159   Вызывает LightCardTreeItem.Pin()->LightCardTemplate->SaveConfig()
161   Если (OwningTemplateListPtr.IsValid())
163     Вызывает OwningTemplateListPtr.Pin()->ApplyFilter()
166 Возвращает FReply::Handled()
```

<a id="sym-807840"></a>

## SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::IsFavorite

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 175 · function

```
bool SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::IsFavorite() const
```

Границы Ctags · строки 175–178

```
177 Возвращает LightCardTemplate.IsValid() && LightCardTemplate->bIsFavorite
```

<a id="sym-807841"></a>

## SDisplayClusterLightCardTemplateList::~SDisplayClusterLightCardTemplateList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 180 · function

```
SDisplayClusterLightCardTemplateList::~SDisplayClusterLightCardTemplateList()
```

AST · строки 180–186

```
182 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
183 Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
184 Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
185 Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
```

<a id="sym-807842"></a>

## SDisplayClusterLightCardTemplateList::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 188 · function

```
void SDisplayClusterLightCardTemplateList::Construct(const FArguments & InArgs,TSharedPtr<FDisplayClusterLightCardEditor> InLightCardEditor)
```

AST · строки 188–257

```
190 Записывает в LightCardEditorPtr значение InLightCardEditor
192 Записывает в bSpawnOnSelection значение InArgs._SpawnOnSelection
194 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
195 Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved)
196 Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved)
197 Вызывает AssetRegistry.OnFilesLoaded().AddRaw(this, &SDisplayClusterLightCardTemplateList::OnAssetsLoaded)
199 Вызывает RefreshTemplateList()
201 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(260.f) .Padding(FMargin(4.f, 0.f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f, 8.f, 0.f, 5.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(6.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SDisplayClusterLightCardTemplateList::GetFavoriteFilterIcon) .ToolTipText(LOCTEXT("FavoriteFilterToolTip", "Filter by favorites")) .OnMouseButtonDown_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { bFilterFavorites = !bFilterFavorites; ApplyFilter(); return FReply::Handled(); }) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SDisplayClusterLightCardTemplateList::OnFilterTextChanged) .HintText(LOCTEXT("SearchBoxHint", "Search Light Card Templates...")) ] ] +SVerticalBox::Slot() [ SAssignNew(LightCardTemplateTreeView, STreeView<TSharedPtr<FLightCardTemplateTreeItem>>) .TreeItemsSource(&FilteredLightCardTemplateTree) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SDisplayClusterLightCardTemplateList::GenerateTreeItemRow) .OnGetChildren(this, &SDisplayClusterLightCardTemplateList::GetChildrenForTreeItem) .OnSelectionChanged(this, &SDisplayClusterLightCardTemplateList::OnSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(InArgs._HideHeader ? EVisibility::Collapsed : EVisibility::Visible) +SHeaderRow::Column(DisplayClusterLightCardTemplateListColumnNames::LightCardTemplateName) .DefaultLabel(LOCTEXT("LightCardTemplateName", "Light Card Templates")) .FillWidth(0.8f) ) ] ] ]
```

<a id="sym-807843"></a>

## SDisplayClusterLightCardTemplateList::Construct::__anonb6ded2dc0102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 223 · function

```
SDisplayClusterLightCardTemplateList::Construct::__anonb6ded2dc0102(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 223–227

```
222 Захват лямбды — [this]
224 Записывает в bFilterFavorites значение !bFilterFavorites
225 Вызывает ApplyFilter()
226 Возвращает FReply::Handled()
```

<a id="sym-807844"></a>

## SDisplayClusterLightCardTemplateList::RefreshTemplateList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 259 · function

```
void SDisplayClusterLightCardTemplateList::RefreshTemplateList()
```

AST · строки 259–285

```
261 Вызывает LightCardTemplateTree.Reset()
263 Объявляет — TArray<UDisplayClusterLightCardTemplate*> LightCardTemplates = UE::DisplayClusterLightCardTemplateHelpers::GetLightCardTemplates();
266 Перебор — for (UDisplayClusterLightCardTemplate* Template : LightCardTemplates)
268   Объявляет — TSharedPtr<FLightCardTemplateTreeItem> TemplateTreeItem = MakeShared<FLightCardTemplateTreeItem>();
270   Записывает в TemplateTreeItem->TemplateName значение Template->GetFName()
271   Записывает в TemplateTreeItem->LightCardTemplate значение Template
273   Если (Template->LightCardActor && Template->LightCardActor->Texture.Get())
275     Записывает в TemplateTreeItem->SlateBrush значение MakeShared<FSlateBrush>()
277     Вызывает TemplateTreeItem->SlateBrush->SetResourceObject(Template->LightCardActor->Texture.Get())
278     Записывает в TemplateTreeItem->SlateBrush->ImageSize значение FVector2D(64.f, 64.f)
281   Вызывает LightCardTemplateTree.Add(TemplateTreeItem)
284 Вызывает ApplyFilter()
```

<a id="sym-807845"></a>

## SDisplayClusterLightCardTemplateList::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 287 · function

```
void SDisplayClusterLightCardTemplateList::ApplyFilter(const FString & InFilterText,bool bFavorite)
```

AST · строки 287–307

```
289 Записывает в FilterText значение InFilterText
291 Вызывает FilteredLightCardTemplateTree.Reset()
293 Перебор — for (TSharedPtr<FLightCardTemplateTreeItem>& LightCardTemplate : LightCardTemplateTree)
295   Если (LightCardTemplate.IsValid() && ((InFilterText.IsEmpty() || LightCardTemplate->TemplateName.ToString().Contains(InFilterText)) && (!bFavorite || LightCardTemplate->IsFavorite())))
299     Вызывает FilteredLightCardTemplateTree.Add(LightCardTemplate)
303 Если (LightCardTemplateTreeView.IsValid())
305   Вызывает LightCardTemplateTreeView->RequestTreeRefresh()
```

<a id="sym-807846"></a>

## SDisplayClusterLightCardTemplateList::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 309 · function

```
void SDisplayClusterLightCardTemplateList::ApplyFilter()
```

Передаёт управление ApplyFilter с аргументами FilterText, bFilterFavorites. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает ApplyFilter(FilterText, bFilterFavorites)
```

<a id="sym-807847"></a>

## SDisplayClusterLightCardTemplateList::IsDragDropEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 314 · function

```
bool SDisplayClusterLightCardTemplateList::IsDragDropEnabled() const
```

Возвращает результат применения оператора ! к bSpawnOnSelection.

AST · строки 314–317

```
316 Возвращает !bSpawnOnSelection
```

<a id="sym-807848"></a>

## SDisplayClusterLightCardTemplateList::GenerateTreeItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 319 · function

```
TSharedRef<ITableRow> SDisplayClusterLightCardTemplateList::GenerateTreeItemRow(TSharedPtr<FLightCardTemplateTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 319–323

```
322 Возвращает SNew(SLightCardTemplateTreeItemRow, OwnerTable, SharedThis(this), Item)
```

<a id="sym-807849"></a>

## SDisplayClusterLightCardTemplateList::GetChildrenForTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 325 · function

```
void SDisplayClusterLightCardTemplateList::GetChildrenForTreeItem(TSharedPtr<FLightCardTemplateTreeItem> InItem,TArray<TSharedPtr<FLightCardTemplateTreeItem>> & OutChildren)
```

AST · строки 325–328

```
327 Пустое тело функции.
```

<a id="sym-807850"></a>

## SDisplayClusterLightCardTemplateList::GetFavoriteFilterIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 330 · function

```
const FSlateBrush * SDisplayClusterLightCardTemplateList::GetFavoriteFilterIcon() const
```

AST · строки 330–334

```
332 Объявляет — const FName FavoriteIconName = bFilterFavorites ? "DetailsView.PropertyIsFavorite" : "DetailsView.PropertyIsNotFavorite";
333 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), FavoriteIconName).GetIcon()
```

<a id="sym-807851"></a>

## SDisplayClusterLightCardTemplateList::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 336 · function

```
void SDisplayClusterLightCardTemplateList::OnSelectionChanged(TSharedPtr<FLightCardTemplateTreeItem> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 336–344

```
338 Если (bSpawnOnSelection && (SelectInfo == ESelectInfo::OnKeyPress || SelectInfo == ESelectInfo::OnMouseClick) && InItem.IsValid() && LightCardEditorPtr.IsValid())
340   Вызывает LightCardEditorPtr.Pin()->SpawnActor(InItem->LightCardTemplate.Get())
342   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-807852"></a>

## SDisplayClusterLightCardTemplateList::OnFilterTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 346 · function

```
void SDisplayClusterLightCardTemplateList::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 346–349

```
348 Вызывает ApplyFilter(SearchText.ToString(), bFilterFavorites)
```

<a id="sym-807853"></a>

## SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 351 · function

```
void SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved(const FAssetData & InAssetData)
```

AST · строки 351–367

```
353 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
354 Если (AssetRegistry.IsLoadingAssets())
357   Завершает вызов без значения
360 Если (InAssetData.IsValid() && !InAssetData.IsRedirector())
362   Если (InAssetData.AssetClassPath == UDisplayClusterLightCardTemplate::StaticClass()->GetClassPathName())
364     Вызывает RefreshTemplateList()
```

<a id="sym-807854"></a>

## SDisplayClusterLightCardTemplateList::OnAssetsLoaded

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.cpp, строка 369 · function

```
void SDisplayClusterLightCardTemplateList::OnAssetsLoaded()
```

Передаёт управление RefreshTemplateList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает RefreshTemplateList()
```

<a id="sym-807855"></a>

## SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::FLightCardTemplateTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 26 · function

```
SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::FLightCardTemplateTreeItem()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-807856"></a>

## SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::IsFavorite

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 30 · prototype

```
bool SDisplayClusterLightCardTemplateList::FLightCardTemplateTreeItem::IsFavorite() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807840)

Комментарий исходника

```
If the template is a user favorite
```

<a id="sym-807857"></a>

## SDisplayClusterLightCardTemplateList::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 33 · function

```
SDisplayClusterLightCardTemplateList::SLATE_BEGIN_ARGS(SDisplayClusterLightCardTemplateList)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-807858"></a>

## SDisplayClusterLightCardTemplateList::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 35 · prototype

```
SDisplayClusterLightCardTemplateList::SLATE_ARGUMENT(bool,HideHeader)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-807859"></a>

## SDisplayClusterLightCardTemplateList::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 41 · prototype

```
void SDisplayClusterLightCardTemplateList::Construct(const FArguments & InArgs,TSharedPtr<FDisplayClusterLightCardEditor> InLightCardEditor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807842)

<a id="sym-807860"></a>

## SDisplayClusterLightCardTemplateList::RefreshTemplateList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 44 · prototype

```
void SDisplayClusterLightCardTemplateList::RefreshTemplateList()
```

[Разбор связанной реализации](symbols-0808.md#sym-807844)

Комментарий исходника

```
Find available templates and refresh the list
```

<a id="sym-807861"></a>

## SDisplayClusterLightCardTemplateList::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 47 · prototype

```
void SDisplayClusterLightCardTemplateList::ApplyFilter(const FString & InFilterText,bool bFavorite)
```

[Разбор связанной реализации](symbols-0808.md#sym-807845)

Комментарий исходника

```
Apply a filter to the template list
```

<a id="sym-807862"></a>

## SDisplayClusterLightCardTemplateList::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 50 · prototype

```
void SDisplayClusterLightCardTemplateList::ApplyFilter()
```

[Разбор связанной реализации](symbols-0808.md#sym-807846)

Комментарий исходника

```
Reapply the current filter
```

<a id="sym-807863"></a>

## SDisplayClusterLightCardTemplateList::IsDragDropEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 53 · prototype

```
bool SDisplayClusterLightCardTemplateList::IsDragDropEnabled() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807847)

Комментарий исходника

```
If drag & drop should be used
```

<a id="sym-807864"></a>

## SDisplayClusterLightCardTemplateList::GenerateTreeItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 56 · prototype

```
TSharedRef<ITableRow> SDisplayClusterLightCardTemplateList::GenerateTreeItemRow(TSharedPtr<FLightCardTemplateTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0808.md#sym-807848)

<a id="sym-807865"></a>

## SDisplayClusterLightCardTemplateList::GetChildrenForTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 57 · prototype

```
void SDisplayClusterLightCardTemplateList::GetChildrenForTreeItem(TSharedPtr<FLightCardTemplateTreeItem> InItem,TArray<TSharedPtr<FLightCardTemplateTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0808.md#sym-807849)

<a id="sym-807866"></a>

## SDisplayClusterLightCardTemplateList::GetFavoriteFilterIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 58 · prototype

```
const FSlateBrush * SDisplayClusterLightCardTemplateList::GetFavoriteFilterIcon() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807850)

<a id="sym-807867"></a>

## SDisplayClusterLightCardTemplateList::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 59 · prototype

```
void SDisplayClusterLightCardTemplateList::OnSelectionChanged(TSharedPtr<FLightCardTemplateTreeItem> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0808.md#sym-807851)

<a id="sym-807868"></a>

## SDisplayClusterLightCardTemplateList::OnFilterTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 61 · prototype

```
void SDisplayClusterLightCardTemplateList::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0808.md#sym-807852)

<a id="sym-807869"></a>

## SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 63 · prototype

```
void SDisplayClusterLightCardTemplateList::OnAssetAddedOrRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0808.md#sym-807853)

<a id="sym-807870"></a>

## SDisplayClusterLightCardTemplateList::OnAssetsLoaded

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/LightCardTemplates/SDisplayClusterLightCardTemplateList.h, строка 64 · prototype

```
void SDisplayClusterLightCardTemplateList::OnAssetsLoaded()
```

[Разбор связанной реализации](symbols-0808.md#sym-807854)

<a id="sym-807871"></a>

## SHiddenInGameVisibilityWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 22 · function

```
SHiddenInGameVisibilityWidget::SLATE_BEGIN_ARGS(SHiddenInGameVisibilityWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-807872"></a>

## SHiddenInGameVisibilityWidget::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 23 · function

```
SHiddenInGameVisibilityWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 23–57

```
28 Записывает в WeakColumn значение InWeakColumn
29 Записывает в WeakOutliner значение InWeakOutliner
30 Записывает в WeakTreeItem значение InWeakTreeItem
31 Записывает в Row значение InRow
33 Записывает в ActorHiddenBrush значение FDisplayClusterLightCardEditorStyle::Get().GetBrush(TEXT("DisplayClusterLightCardEditor.ActorHidden"))
34 Записывает в ActorNotHiddenBrush значение FDisplayClusterLightCardEditorStyle::Get().GetBrush(TEXT("DisplayClusterLightCardEditor.ActorNotHidden"))
36 Операция — ChildSlot [ SNew(SCheckBox) .Padding(FMargin(0.f)) .Visibility(this, &SHiddenInGameVisibilityWidget::GetCheckBoxVisibility) .ForegroundColor(this, &SHiddenInGameVisibilityWidget::GetForegroundColor) .IsChecked(this, &SHiddenInGameVisibilityWidget::IsChecked) .OnCheckStateChanged(this, &SHiddenInGameVisibilityWidget::OnCheckBoxStateChanged) .BackgroundImage(FAppStyle::GetNoBrush()) .BackgroundHoveredImage(FAppStyle::GetNoBrush()) .BackgroundPressedImage(FAppStyle::GetNoBrush()) .CheckedImage(ActorHiddenBrush) .CheckedHoveredImage(ActorHiddenBrush) .CheckedPressedImage(ActorHiddenBrush) .UncheckedImage(ActorNotHiddenBrush) .UncheckedHoveredImage(ActorNotHiddenBrush) .UncheckedPressedImage(ActorNotHiddenBrush) .UndeterminedImage(ActorNotHiddenBrush) .UndeterminedHoveredImage(ActorNotHiddenBrush) .UndeterminedPressedImage(ActorNotHiddenBrush) ]
```

<a id="sym-807873"></a>

## SHiddenInGameVisibilityWidget::GetForegroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 69 · function

```
FSlateColor SHiddenInGameVisibilityWidget::GetForegroundColor() const
```

AST · строки 69–86

```
71 Если (WeakOutliner.IsValid() && WeakTreeItem.IsValid())
73   Объявляет — const TSharedPtr<ISceneOutliner> Outliner = WeakOutliner.Pin();
74   Объявляет — const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin();
76   Объявляет — const bool bIsSelected = Outliner->GetTree().IsItemSelected(TreeItem.ToSharedRef());
79   Если (IsHovered() && !bIsSelected)
81     Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
85 Возвращает FSlateColor::UseForeground()
```

<a id="sym-807874"></a>

## SHiddenInGameVisibilityWidget::GetCheckBoxVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 88 · function

```
EVisibility SHiddenInGameVisibilityWidget::GetCheckBoxVisibility() const
```

AST · строки 88–93

```
91 Объявляет — const bool bVisible = Row->IsHovered() || Row->IsSelected() || IsChecked() == ECheckBoxState::Checked;
92 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-807875"></a>

## SHiddenInGameVisibilityWidget::IsChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 95 · function

```
ECheckBoxState SHiddenInGameVisibilityWidget::IsChecked() const
```

AST · строки 95–103

```
97 Если (WeakTreeItem.IsValid())
99   Возвращает GetCheckStateRecursive(*WeakTreeItem.Pin())
102 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-807876"></a>

## SHiddenInGameVisibilityWidget::OnCheckBoxStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 105 · function

```
void SHiddenInGameVisibilityWidget::OnCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 105–128

```
107 Если (WeakTreeItem.IsValid())
109   Объявляет — const bool bHidden = NewState == ECheckBoxState::Checked;
111   Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("DisplayClusterLightCardOutlinerHiddenInGameColumn","SetHiddenInGame", "Set Hidden In Game"));
113   Объявляет — const STreeView<FSceneOutlinerTreeItemPtr>& Tree = WeakOutliner.Pin()->GetTree();
116   Если (Tree.IsItemSelected(WeakTreeItem.Pin()))
118     Перебор — for (TSharedPtr<ISceneOutlinerTreeItem>& SelectedItem : Tree.GetSelectedItems())
120       Вызывает SetHiddenInGame(*SelectedItem, bHidden)
123   Иначе
125     Вызывает SetHiddenInGame(*WeakTreeItem.Pin(), bHidden)
```

<a id="sym-807877"></a>

## SHiddenInGameVisibilityWidget::GetCheckStateRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 131 · function

```
ECheckBoxState SHiddenInGameVisibilityWidget::GetCheckStateRecursive(const ISceneOutlinerTreeItem & Item)
```

AST · строки 131–161

```
133 Объявляет — TOptional<ECheckBoxState> CheckBoxState;
135 Если (Item.IsA<FActorTreeItem>())
137   Объявляет — const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>();
138   Если (ActorTreeItem->Actor.IsValid())
140     Записывает в CheckBoxState значение ActorTreeItem->Actor->IsHidden() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
144 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildPtr : Item.GetChildren())
146   Объявляет — TSharedPtr<ISceneOutlinerTreeItem> Child = ChildPtr.Pin();
147   Если (Child.IsValid())
149     Объявляет — const ECheckBoxState ChildCheckBoxState = GetCheckStateRecursive(*Child);
150     Если (CheckBoxState.IsSet() && *CheckBoxState != ChildCheckBoxState)
152       Записывает в CheckBoxState значение ECheckBoxState::Undetermined
153       Выходит из ближайшего цикла или switch — break;
156     Записывает в CheckBoxState значение ChildCheckBoxState
160 Возвращает CheckBoxState.Get(ECheckBoxState::Unchecked)
```

<a id="sym-807878"></a>

## SHiddenInGameVisibilityWidget::SetHiddenInGame

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 163 · function

```
void SHiddenInGameVisibilityWidget::SetHiddenInGame(ISceneOutlinerTreeItem & Item,const bool bNewValue)
```

AST · строки 163–183

```
165 Если (Item.IsValid() && Item.IsA<FActorTreeItem>())
167   Объявляет — const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>();
168   Если (ActorTreeItem->Actor.IsValid())
170     Вызывает ActorTreeItem->Actor->Modify()
171     Вызывает ActorTreeItem->Actor->SetActorHiddenInGame(bNewValue)
175 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildPtr : Item.GetChildren())
177   Объявляет — TSharedPtr<ISceneOutlinerTreeItem> Child = ChildPtr.Pin();
178   Если (Child.IsValid())
180     Вызывает SetHiddenInGame(*Child, bNewValue)
```

<a id="sym-807879"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetID

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 186 · function

```
FName FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetID()
```

AST · строки 186–190

```
188 Объявляет — static FName HiddenInGame("Hidden in Game");
189 Возвращает HiddenInGame
```

<a id="sym-807880"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 192 · function

```
FText FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "HiddenInGameColumnText", "Hidden in Game". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает LOCTEXT("HiddenInGameColumnText", "Hidden in Game")
```

<a id="sym-807881"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructHeaderRowColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 197 · function

```
SHeaderRow::FColumn::FArguments FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructHeaderRowColumn()
```

AST · строки 197–212

```
199 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(FText::FromName(GetColumnID())) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FDisplayClusterLightCardEditorStyle::Get().GetBrush(TEXT("DisplayClusterLightCardEditor.ActorNotHidden"))) ]
```

<a id="sym-807882"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 214 · function

```
const TSharedRef<SWidget> FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 214–225

```
217 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SHiddenInGameVisibilityWidget, SharedThis(this), WeakOutliner, TreeItem, &Row) ]
```

<a id="sym-807883"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 227 · function

```
void FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 227–246

```
229 Вызывает FSceneOutlinerSortHelper<int32, bool>() /** Sort by type first */ .Primary([this](const ISceneOutlinerTreeItem& Item){ return WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item); }, SortMode) /** Then by hidden in game */ .Secondary([](const ISceneOutlinerTreeItem& Item) { if (const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>()) { if (ActorTreeItem->Actor.IsValid()) { return ActorTreeItem->Actor->IsHidden(); } } return false; }, SortMode) .Sort(RootItems)
```

<a id="sym-807884"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems::__anon665c32350102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 231 · function

```
FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems::__anon665c32350102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Возвращает WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item)
```

<a id="sym-807885"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems::__anon665c32350202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.cpp, строка 234 · function

```
FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems::__anon665c32350202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 234–244

```
233 Захват лямбды — []
235 Если (const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>())
237   Если (ActorTreeItem->Actor.IsValid())
239     Возвращает ActorTreeItem->Actor->IsHidden()
243 Возвращает false
```

<a id="sym-807886"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::FDisplayClusterLightCardOutlinerHiddenInGameColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 17 · function

```
FDisplayClusterLightCardOutlinerHiddenInGameColumn::FDisplayClusterLightCardOutlinerHiddenInGameColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 17–17

```
17 Инициализирует — : FSceneOutlinerGutter(SceneOutliner)
17 Пустое тело функции.
```

<a id="sym-807887"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::~FDisplayClusterLightCardOutlinerHiddenInGameColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 18 · function

```
FDisplayClusterLightCardOutlinerHiddenInGameColumn::~FDisplayClusterLightCardOutlinerHiddenInGameColumn()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-807888"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetID

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 19 · prototype

```
FName FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetID()
```

[Разбор связанной реализации](symbols-0808.md#sym-807879)

<a id="sym-807889"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 20 · prototype

```
FText FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetDisplayText()
```

[Разбор связанной реализации](symbols-0808.md#sym-807880)

<a id="sym-807890"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetColumnID

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 23 · function

```
FName FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetID()
```

<a id="sym-807891"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructHeaderRowColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 24 · prototype

```
SHeaderRow::FColumn::FArguments FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0808.md#sym-807881)

<a id="sym-807892"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 25 · prototype

```
const TSharedRef<SWidget> FDisplayClusterLightCardOutlinerHiddenInGameColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0808.md#sym-807882)

<a id="sym-807893"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::SupportsSorting

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 26 · function

```
bool FDisplayClusterLightCardOutlinerHiddenInGameColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-807894"></a>

## FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerColumns.h, строка 27 · prototype

```
void FDisplayClusterLightCardOutlinerHiddenInGameColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807883)

<a id="sym-807895"></a>

## FFolderPathSelector::operator ()

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 41 · function

```
bool FFolderPathSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,FFolder & DataOut) const
```

AST · строки 41–52

```
43 Если (const FFolderTreeItem* FolderItem = Item.Pin()->CastTo<FFolderTreeItem>())
45   Если (FolderItem->IsValid())
47     Записывает в DataOut значение FolderItem->GetFolder()
48     Возвращает true
51 Возвращает false
```

<a id="sym-807896"></a>

## FWeakActorSelector::operator ()

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 57 · function

```
bool FWeakActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

AST · строки 57–71

```
59 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
61   Если (FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
63     Если (ActorItem->IsValid())
65       Записывает в DataOut значение ActorItem->Actor
66       Возвращает true
70 Возвращает false
```

<a id="sym-807897"></a>

## FActorSelector::operator ()

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 76 · function

```
bool FActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

AST · строки 76–105

```
78 Если (const TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
80   Если (const FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
82     Если (ActorItem->IsValid())
84       Если (AActor* Actor = ActorItem->Actor.Get())
86         Записывает в ActorPtrOut значение Actor
87         Возвращает true
91   Иначе
91     Если (const FComponentTreeItem* ComponentItem = ItemPtr->CastTo<FComponentTreeItem>())
93       Если (ComponentItem->IsValid())
95         Если (AActor* Actor = ComponentItem->Component->GetOwner())
97           Записывает в ActorPtrOut значение Actor
98           Возвращает true
104 Возвращает false
```

<a id="sym-807898"></a>

## FDisplayClusterLightCardOutlinerMode::FDisplayClusterLightCardOutlinerMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 108 · function

```
FDisplayClusterLightCardOutlinerMode::FDisplayClusterLightCardOutlinerMode(SSceneOutliner * InSceneOutliner,TWeakPtr<SDisplayClusterLightCardOutliner> InLightCardOutliner,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay)
```

AST · строки 108–124

```
110 Инициализирует — : FActorMode(FActorModeParams(InSceneOutliner, InSpecifiedWorldToDisplay, /* bHideComponents */ true, /* bHideLevelInstanceHierarchy */ true, /* bHideUnloadedActors */ true, /* bHideEmptyFolders */ true)), LightCardOutliner(InLightCardOutliner)
114 Вызывает FEditorDelegates::OnEditCutActorsBegin.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditCutActorsBegin)
115 Вызывает FEditorDelegates::OnEditCutActorsEnd.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditCutActorsEnd)
116 Вызывает FEditorDelegates::OnEditCopyActorsBegin.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsBegin)
117 Вызывает FEditorDelegates::OnEditCopyActorsEnd.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsEnd)
118 Вызывает FEditorDelegates::OnEditPasteActorsBegin.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsBegin)
119 Вызывает FEditorDelegates::OnEditPasteActorsEnd.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsEnd)
120 Вызывает FEditorDelegates::OnDuplicateActorsBegin.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsBegin)
121 Вызывает FEditorDelegates::OnDuplicateActorsEnd.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsEnd)
122 Вызывает FEditorDelegates::OnDeleteActorsBegin.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnDeleteActorsBegin)
123 Вызывает FEditorDelegates::OnDeleteActorsEnd.AddRaw(this, &FDisplayClusterLightCardOutlinerMode::OnDeleteActorsEnd)
```

<a id="sym-807899"></a>

## FDisplayClusterLightCardOutlinerMode::~FDisplayClusterLightCardOutlinerMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 126 · function

```
FDisplayClusterLightCardOutlinerMode::~FDisplayClusterLightCardOutlinerMode()
```

AST · строки 126–138

```
128 Вызывает FEditorDelegates::OnEditCutActorsBegin.RemoveAll(this)
129 Вызывает FEditorDelegates::OnEditCutActorsEnd.RemoveAll(this)
130 Вызывает FEditorDelegates::OnEditCopyActorsBegin.RemoveAll(this)
131 Вызывает FEditorDelegates::OnEditCopyActorsEnd.RemoveAll(this)
132 Вызывает FEditorDelegates::OnEditPasteActorsBegin.RemoveAll(this)
133 Вызывает FEditorDelegates::OnEditPasteActorsEnd.RemoveAll(this)
134 Вызывает FEditorDelegates::OnDuplicateActorsBegin.RemoveAll(this)
135 Вызывает FEditorDelegates::OnDuplicateActorsEnd.RemoveAll(this)
136 Вызывает FEditorDelegates::OnDeleteActorsBegin.RemoveAll(this)
137 Вызывает FEditorDelegates::OnDeleteActorsEnd.RemoveAll(this)
```

<a id="sym-807900"></a>

## FDisplayClusterLightCardOutlinerMode::SynchronizeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 140 · function

```
void FDisplayClusterLightCardOutlinerMode::SynchronizeSelection()
```

AST · строки 140–148

```
142 Если (LightCardOutliner.IsValid())
146   Вызывает LightCardOutliner.Pin()->RestoreCachedSelection()
```

<a id="sym-807901"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 150 · function

```
FCreateSceneOutlinerMode FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject) const
```

AST · строки 150–183

```
153 Объявляет — auto MoveSelectionTo = [this, InRootObject](const FSceneOutlinerTreeItemRef& NewParent) { if (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>()) { SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder()); } else if (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>()) { SceneOutliner->MoveSelectionTo(FolderItem->GetFolder()); } else if (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } else if (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } };
179 Возвращает FCreateSceneOutlinerMode::CreateLambda([this, MoveSelectionTo, InRootObject](SSceneOutliner* Outliner) { return new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject); })
```

<a id="sym-807902"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode::__anon4acaa4590102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 154 · function

```
FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode::__anon4acaa4590102(const FSceneOutlinerTreeItemRef& NewParent)
```

Лямбда AST · строки 154–177

```
153 Захват лямбды — [this, InRootObject]
155 Если (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>())
157   Вызывает SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder())
159 Иначе
159   Если (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>())
161     Вызывает SceneOutliner->MoveSelectionTo(FolderItem->GetFolder())
163   Иначе
163     Если (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>())
165       Если (FFolder::IsRootObjectValid(InRootObject))
167         Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
170     Иначе
170       Если (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>())
172         Если (FFolder::IsRootObjectValid(InRootObject))
174           Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
```

<a id="sym-807903"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode::__anon4acaa4590202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 180 · function

```
FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode::__anon4acaa4590202(SSceneOutliner* Outliner)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this, MoveSelectionTo, InRootObject]
181 Возвращает new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject)
```

<a id="sym-807904"></a>

## FDisplayClusterLightCardOutlinerMode::CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 185 · function

```
TSharedPtr<SWidget> FDisplayClusterLightCardOutlinerMode::CreateContextMenu()
```

AST · строки 185–218

```
187 Вызывает RegisterContextMenu()
189 Объявляет — const FSceneOutlinerItemSelection ItemSelection(SceneOutliner->GetSelection());
191 Объявляет — USceneOutlinerMenuContext* ContextObject = NewObject<USceneOutlinerMenuContext>();
192 Записывает в ContextObject->SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutliner->AsShared())
193 Записывает в ContextObject->bShowParentTree значение SceneOutliner->GetSharedData().bShowParentTree
194 Записывает в ContextObject->NumSelectedItems значение ItemSelection.Num()
195 Записывает в ContextObject->NumSelectedFolders значение ItemSelection.Num<FFolderTreeItem>()
196 Записывает в ContextObject->NumWorldsSelected значение ItemSelection.Num<FWorldTreeItem>()
197 Записывает в ContextObject->bRepresentingGameWorld значение false
198 Записывает в ContextObject->bRepresentingPartitionedWorld значение false
200 Объявляет — FToolMenuContext Context(ContextObject);
202 Объявляет — FName MenuName = UE::LightCardOutlinerMode::DefaultContextMenuName;
203 Вызывает SceneOutliner->GetSharedData().ModifyContextMenu.ExecuteIfBound(MenuName, Context)
206 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
207 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
209 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
211   Если (Section.Blocks.Num() > 0)
213     Возвращает ToolMenus->GenerateWidget(Menu)
217 Возвращает nullptr
```

<a id="sym-807905"></a>

## FDisplayClusterLightCardOutlinerMode::OnItemDoubleClick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 220 · function

```
void FDisplayClusterLightCardOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 220–245

```
222 Если (const FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
224   Объявляет — AActor* Actor = ActorItem->Actor.Get();
225   Вызывает check(Actor)
228   Вызывает UpdateGlobalActorSelection()
230   Если (Item->CanInteract())
232     Объявляет — FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
233     Если (Selection.Has<FActorTreeItem>())
235       Объявляет — const bool bActiveViewportOnly = false;
236       Вызывает GEditor->MoveViewportCamerasToActor(Selection.GetData<AActor*>(FActorSelector()), bActiveViewportOnly)
239   Иначе
241     Объявляет — const bool bActiveViewportOnly = false;
242     Вызывает GEditor->MoveViewportCamerasToActor(*Actor, bActiveViewportOnly)
```

<a id="sym-807906"></a>

## FDisplayClusterLightCardOutlinerMode::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 247 · function

```
FReply FDisplayClusterLightCardOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 247–324

```
249 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
252 Если (InKeyEvent.GetKey() == EKeys::F2)
254   Если (Selection.Num() == 1)
256     Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
258     Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
260       Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
261       Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
264     Возвращает FReply::Handled()
269 Иначе
269   Если (InKeyEvent.GetKey() == EKeys::F5)
271     Вызывает SceneOutliner->FullRefresh()
272     Возвращает FReply::Handled()
277   Иначе
277     Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
279       Если (SceneOutliner->GetSharedData().CustomDelete.IsBound())
281         Вызывает SceneOutliner->GetSharedData().CustomDelete.Execute(Selection.SelectedItems)
283       Иначе
285         Если (RepresentingWorld.IsValid())
288           Вызывает SceneOutliner->DeleteFoldersBegin()
289           Вызывает SceneOutliner->DeleteFoldersEnd()
294       Возвращает FReply::Unhandled()
300     Иначе
302       Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
303       Объявляет — const FInputChord CheckChord( InKeyEvent.GetKey(), EModifierKey::FromBools(ModifierKeys.IsControlDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsShiftDown(), ModifierKeys.IsCommandDown()) );
306       Если (FEditorViewportCommands::Get().FocusViewportToSelection->HasActiveChord(CheckChord))
308         Если (Selection.Num() == 1)
310           Объявляет — FSceneOutlinerTreeItemPtr ItemToFocus = Selection.SelectedItems[0].Pin();
312           Если (ItemToFocus.IsValid())
314             Вызывает SceneOutliner->ScrollItemIntoView(ItemToFocus)
318           Возвращает FReply::Unhandled()
323 Возвращает FReply::Unhandled()
```

<a id="sym-807907"></a>

## FDisplayClusterLightCardOutlinerMode::CanDelete

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 326 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanDelete() const
```

AST · строки 326–333

```
330 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
331 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
332 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-807908"></a>

## FDisplayClusterLightCardOutlinerMode::CanRename

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 335 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanRename() const
```

AST · строки 335–340

```
337 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
338 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
339 Возвращает (NumberOfFolders == 1 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-807909"></a>

## FDisplayClusterLightCardOutlinerMode::CanRenameItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 342 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 342–345

```
344 Возвращает (Item.IsValid() && (Item.IsA<FActorTreeItem>() || Item.IsA<FFolderTreeItem>()))
```

<a id="sym-807910"></a>

## FDisplayClusterLightCardOutlinerMode::CanCut

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 347 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanCut() const
```

AST · строки 347–352

```
349 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
350 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
351 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-807911"></a>

## FDisplayClusterLightCardOutlinerMode::CanCopy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 354 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanCopy() const
```

AST · строки 354–359

```
356 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
357 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
358 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-807912"></a>

## FDisplayClusterLightCardOutlinerMode::CanPaste

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 361 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanPaste() const
```

Возвращает результат CanPasteFoldersOnlyFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает CanPasteFoldersOnlyFromClipboard()
```

<a id="sym-807913"></a>

## FDisplayClusterLightCardOutlinerMode::CreateNewFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 366 · function

```
FFolder FDisplayClusterLightCardOutlinerMode::CreateNewFolder()
```

AST · строки 366–378

```
368 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
371 Вызывает UpdateGlobalActorSelection()
373 Объявляет — TArray<FFolder> SelectedFolders = SceneOutliner->GetSelection().GetData<FFolder>(FFolderPathSelector());
374 Объявляет — const FFolder NewFolderName = FActorFolders::Get().GetDefaultFolderForSelection(*RepresentingWorld, &SelectedFolders);
375 Вызывает FActorFolders::Get().CreateFolderContainingSelection(*RepresentingWorld, NewFolderName)
377 Возвращает NewFolderName
```

<a id="sym-807914"></a>

## FDisplayClusterLightCardOutlinerMode::GetFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 380 · function

```
FFolder FDisplayClusterLightCardOutlinerMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

AST · строки 380–383

```
382 Возвращает FActorFolders::Get().GetFolderName(*RepresentingWorld, ParentPath, LeafName)
```

<a id="sym-807915"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 385 · function

```
bool FDisplayClusterLightCardOutlinerMode::CreateFolder(const FFolder & NewPath)
```

AST · строки 385–388

```
387 Возвращает FActorFolders::Get().CreateFolder(*RepresentingWorld, NewPath)
```

<a id="sym-807916"></a>

## FDisplayClusterLightCardOutlinerMode::ReparentItemToFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 390 · function

```
bool FDisplayClusterLightCardOutlinerMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 390–402

```
392 Если (const FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
395   Если (ActorItem->Actor->GetFolderRootObject() == FolderPath.GetRootObject())
397     Вызывает ActorItem->Actor->SetFolderPath_Recursively(FolderPath.GetPath())
398     Возвращает true
401 Возвращает false
```

<a id="sym-807917"></a>

## FDisplayClusterLightCardOutlinerMode::CreateDragDropOperation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 404 · function

```
TSharedPtr<FDragDropOperation> FDisplayClusterLightCardOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 404–436

```
407 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(InTreeItems);
409 Если (DraggedObjects.Has<FActorTreeItem>() && !DraggedObjects.Has<FFolderTreeItem>())
411   Возвращает FActorDragDropGraphEdOp::New(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(FWeakActorSelector()))
414 Объявляет — TSharedPtr<FSceneOutlinerDragDropOp> OutlinerOp = MakeShareable(new FSceneOutlinerDragDropOp());
416 Если (DraggedObjects.Has<FActorTreeItem>())
418   Объявляет — TSharedPtr<FActorDragDropOp> ActorOperation = MakeShareable(new FActorDragDropGraphEdOp);
419   Вызывает ActorOperation->Init(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(FWeakActorSelector()))
420   Вызывает OutlinerOp->AddSubOp(ActorOperation)
423 Если (DraggedObjects.Has<FFolderTreeItem>())
425   Объявляет — FFolder::FRootObject CommonRootObject;
426   Объявляет — TArray<FName> DraggedFolders;
427   Если (GetFolderNamesFromPayload(DraggedObjects, DraggedFolders, CommonRootObject))
429     Объявляет — TSharedPtr<FFolderDragDropOp> FolderOperation = MakeShareable(new FFolderDragDropOp);
430     Вызывает FolderOperation->Init(DraggedFolders, RepresentingWorld.Get(), CommonRootObject)
431     Вызывает OutlinerOp->AddSubOp(FolderOperation)
434 Вызывает OutlinerOp->Construct()
435 Возвращает OutlinerOp
```

<a id="sym-807918"></a>

## FDisplayClusterLightCardOutlinerMode::ParseDragDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 438 · function

```
bool FDisplayClusterLightCardOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 438–470

```
441 Если (Operation.IsOfType<FSceneOutlinerDragDropOp>())
443   Объявляет — const FSceneOutlinerDragDropOp& OutlinerOp = static_cast<const FSceneOutlinerDragDropOp&>(Operation);
444   Если (const TSharedPtr<const FFolderDragDropOp>& FolderOp = OutlinerOp.GetSubOp<FFolderDragDropOp>())
446     Перебор — for (const FName& Folder : FolderOp->Folders)
448       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(FFolder(FolderOp->RootObject, Folder)))
451   Если (const TSharedPtr<const FActorDragDropOp>& ActorOp = OutlinerOp.GetSubOp<FActorDragDropOp>())
453     Перебор — for (const TWeakObjectPtr<AActor>& Actor : ActorOp->Actors)
455       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
458   Возвращает true
460 Иначе
460   Если (Operation.IsOfType<FActorDragDropOp>())
462     Перебор — for (const TWeakObjectPtr<AActor>& Actor : static_cast<const FActorDragDropOp&>(Operation).Actors)
464       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
466     Возвращает true
469 Возвращает false
```

<a id="sym-807919"></a>

## FDisplayClusterLightCardOutlinerMode::ValidateDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 472 · function

```
FSceneOutlinerDragValidationInfo FDisplayClusterLightCardOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 472–766

```
475 Если (Payload.Has<FFolderTreeItem>())
477   Объявляет — FFolder::FRootObject TargetRootObject = DropTarget.GetRootObject();
478   Объявляет — FFolder::FRootObject CommonPayloadFoldersRootObject;
479   Объявляет — TArray<FName> PayloadFolders;
480   Объявляет — const bool bHasCommonRootObject = GetFolderNamesFromPayload(Payload, PayloadFolders, CommonPayloadFoldersRootObject);
481   Если (!bHasCommonRootObject)
483     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantMoveFoldersWithMultipleRoots", "Cannot move folders with multiple roots"))
485   Иначе
485     Если (CommonPayloadFoldersRootObject != TargetRootObject)
487       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantChangeFoldersRoot", "Cannot change folders root"))
491 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
493   Объявляет — const AActor* ActorTarget = ActorItem->Actor.Get();
494   Если (!ActorTarget)
496     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
499   Объявляет — const ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(ActorTarget);
500   Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
501   Если (LevelInstanceTarget)
503     Вызывает check(LevelInstanceSubsystem)
504     Если (!LevelInstanceTarget->IsEditing())
506       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_AttachToClosedLevelInstance", "Cannot attach to LevelInstance which is not being edited"))
509   Иначе
511     Если (Payload.Has<FFolderTreeItem>())
513       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("FoldersOnActorError", "Cannot attach folders to actors"))
516     Если (!Payload.Has<FActorTreeItem>())
518       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
522   Объявляет — FText AttachErrorMsg;
523   Объявляет — bool bCanAttach = true;
524   Объявляет — bool bDraggedOntoAttachmentParent = true;
525   Объявляет — const TArray<TWeakObjectPtr<AActor>>& DragActors = Payload.GetData<TWeakObjectPtr< AActor>>(FWeakActorSelector());
527   Перебор — for (const TWeakObjectPtr<AActor>& DragActorPtr : DragActors)
529     Объявляет — AActor* DragActor = DragActorPtr.Get();
530     Если (DragActor)
532       Если (bCanAttach)
534         Если (LevelInstanceSubsystem)
537           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(DragActor))
539             Если (!ParentLevelInstance->IsEditing())
541               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
545           Если (!LevelInstanceSubsystem->CanMoveActorToLevel(DragActor, &AttachErrorMsg))
547             Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
548             Выходит из ближайшего цикла или switch — break;
552         Если (DragActor->IsChildActor())
554           Записывает в AttachErrorMsg значение FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(DragActor->GetActorLabel()))
555           Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
556           Выходит из ближайшего цикла или switch — break;
558         Если (!LevelInstanceTarget && !GEditor->CanParentActors(ActorTarget, DragActor, &AttachErrorMsg))
560           Записывает в bCanAttach значение false
564       Если (DragActor->GetSceneOutlinerParent() != ActorTarget)
566         Записывает в bDraggedOntoAttachmentParent значение false
571   Объявляет — const FText ActorLabel = FText::FromString(ActorTarget->GetActorLabel());
572   Если (bDraggedOntoAttachmentParent)
574     Если (DragActors.Num() == 1)
576       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleDetach, ActorLabel)
578     Иначе
580       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleDetach, ActorLabel)
583   Иначе
583     Если (bCanAttach)
585       Если (DragActors.Num() == 1)
587         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleAttach, ActorLabel)
589       Иначе
591         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleAttach, ActorLabel)
594     Иначе
596       Если (DragActors.Num() == 1)
598         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, AttachErrorMsg)
600       Иначе
602         Объявляет — const FText ReasonText = FText::Format(LOCTEXT("DropOntoText", "{0}. {1}"), ActorLabel, AttachErrorMsg);
603         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleMultipleAttach, ReasonText)
607 Иначе
607   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
609     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
610     Объявляет — const FWorldTreeItem* WorldItem = DropTarget.CastTo<FWorldTreeItem>();
611     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
613     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
614     Объявляет — const FFolder::FRootObject& DestinationRootObject = DestinationPath.GetRootObject();
615     Объявляет — ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr());
616     Если (LevelInstanceTarget && !LevelInstanceTarget->IsEditing())
618       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_DragInNonEditingLevelInstance", "Cannot drag into a LevelInstance which is not being edited"))
621     Если (Payload.Has<FFolderTreeItem>())
623       Объявляет — FFolder::FRootObject CommonFolderRootObject;
624       Объявляет — TArray<FName> DraggedFolders;
625       Если (GetFolderNamesFromPayload(Payload, DraggedFolders, CommonFolderRootObject))
628         Перебор — for (const FName& DraggedFolder : DraggedFolders)
630           Объявляет — const FName Leaf = FEditorFolderUtils::GetLeafName(DraggedFolder);
631           Объявляет — const FName Parent = FEditorFolderUtils::GetParentPath(DraggedFolder);
633           Если ((CommonFolderRootObject != DestinationRootObject) && FFolder::IsRootObjectValid(CommonFolderRootObject) && FFolder::IsRootObjectValid(DestinationRootObject))
635             Объявляет — FFormatNamedArguments Args;
636             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
637             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeFolderRoot", "Cannot change {SourceName} folder root"), Args);
638             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
641           Если (Parent == DestinationPath.GetPath())
643             Объявляет — FFormatNamedArguments Args;
644             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
646             Объявляет — FText Text;
647             Если (DestinationPath.IsNone())
649               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
651             Иначе
653               Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
654               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
657             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
660           Объявляет — const FString DragFolderPath = DraggedFolder.ToString();
661           Объявляет — const FString LeafName = Leaf.ToString();
662           Объявляет — const FString DstFolderPath = DestinationPath.IsNone() ? FString() : DestinationPath.ToString();
663           Объявляет — const FString NewPath = DstFolderPath / LeafName;
665           Если (FActorFolders::Get().ContainsFolder(*RepresentingWorld, FFolder(DestinationRootObject, FName(*NewPath))))
668             Объявляет — FFormatNamedArguments Args;
669             Вызывает Args.Add(TEXT("DragName"), FText::FromString(LeafName))
670             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("FolderAlreadyExistsRoot", "A folder called \"{DragName}\" already exists at this level"), Args))
673           Иначе
673             Если (DragFolderPath == DstFolderPath || DstFolderPath.StartsWith(DragFolderPath + "/"))
676               Объявляет — FFormatNamedArguments Args;
677               Вызывает Args.Add(TEXT("FolderPath"), FText::FromName(DraggedFolder))
678               Возвращает FSceneOutlinerDragValidationInfo( ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("ChildOfItself", "Cannot move \"{FolderPath}\" to be a child of itself"), Args))
686     Если (Payload.Has<FActorTreeItem>())
688       Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
690       Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : Payload.GetData<TWeakObjectPtr<AActor>>(FWeakActorSelector()))
692         Объявляет — const AActor* Actor = WeakActor.Get();
694         Объявляет — bool bActorContainedInLevelInstance = false;
695         Если (LevelInstanceSubsystem)
697           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
699             Если (!ParentLevelInstance->IsEditing())
701               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
703             Записывает в bActorContainedInLevelInstance значение true
706           Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
708             Объявляет — FText Reason;
709             Если (!LevelInstanceSubsystem->CanMoveActorToLevel(Actor, &Reason))
711               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Reason)
716         Если (Actor->IsChildActor())
718           Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(Actor->GetActorLabel())))
720         Иначе
720           Если ((Actor->GetFolderRootObject() != DestinationRootObject) && FFolder::IsRootObjectValid(Actor->GetFolderRootObject()) && FFolder::IsRootObjectValid(DestinationRootObject))
722             Объявляет — FFormatNamedArguments Args;
723             Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
724             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeActorRoot", "Cannot change {SourceName} folder root"), Args);
725             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
727           Иначе
727             Если (Actor->GetFolder() == DestinationPath && !Actor->GetSceneOutlinerParent() && !bActorContainedInLevelInstance)
729               Объявляет — FFormatNamedArguments Args;
730               Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
732               Объявляет — FText Text;
733               Если (DestinationPath.IsNone())
735                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
737               Иначе
739                 Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
740                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
743               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
749     Если (DestinationPath.IsNone())
751       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, LOCTEXT("MoveToRoot", "Move to root"))
753     Иначе
755       Объявляет — FFormatNamedArguments Args;
756       Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
757       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FText::Format(LOCTEXT("MoveInto", "Move into \"{DestPath}\""), Args))
760   Иначе
760     Если (DropTarget.IsA<FComponentTreeItem>())
763       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
765 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-807920"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 768 · function

```
void FDisplayClusterLightCardOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 768–1034

```
771 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
773   Объявляет — AActor* DropActor = ActorItem->Actor.Get();
774   Если (!DropActor)
776     Завершает вызов без значения
779   Объявляет — FMessageLog EditorErrors("EditorErrors");
780   Вызывает EditorErrors.NewPage(LOCTEXT("ActorAttachmentsPageLabel", "Actor attachment"))
782   Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleDetach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleDetach)
784     Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DetachActors", "Detach actors"));
786     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(FWeakActorSelector());
787     Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : DraggedActors)
789       Если (AActor* DragActor = WeakActor.Get())
792         Объявляет — USceneComponent* RootComp = DragActor->GetRootComponent();
793         Если (RootComp && RootComp->GetAttachParent())
795           Объявляет — AActor* OldParent = RootComp->GetAttachParent()->GetOwner();
797           Вызывает OldParent->Modify(/*bAlwaysMarkDirty=*/false)
798           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
800           Вызывает DragActor->SetFolderPath_Recursively(OldParent->GetFolderPath())
805   Иначе
805     Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleAttach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleAttach)
809       Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DropActor))
811         Вызывает check(TargetLevelInstance->IsEditing())
812         Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_MoveActorsToLevelInstance", "Move actors to LevelInstance"));
814         Объявляет — const FFolder DestinationPath = FFolder(FFolder::FRootObject(DropActor));
815         Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
819         Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
822         Объявляет — TArray<AActor*> DraggedActors = Payload.GetData<AActor*>(FActorSelector());
823         Перебор — for (AActor*& Actor : DraggedActors)
825           Вызывает Actor->SetFolderPath_Recursively(FName())
828         Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
829         Вызывает check(LevelInstanceSubsystem)
830         Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, DraggedActors)
832       Иначе
834         Объявляет — auto PerformAttachment = [](FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments) { AActor* ParentActor = Parent.Get(); if (ParentActor) { // modify parent and child const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors")); // Attach each child bool bAttached = false; for (const TWeakObjectPtr<AActor>& Child : NewAttachments) { AActor* ChildActor = Child.Get(); if (GEditor->CanParentActors(ParentActor, ChildActor)) { GEditor->ParentActors(ParentActor, ChildActor, SocketName); ChildActor->SetFolderPath_Recursively(ParentActor->GetFolderPath()); } } } };
857         Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(FWeakActorSelector());
858         Объявляет — USceneComponent* Component = DropActor->GetRootComponent();
859         Если ((Component != NULL) && (Component->HasAnySockets()))
862           Вызывает FSlateApplication::Get().PushMenu( SceneOutliner->AsShared(), FWidgetPath(), SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda(PerformAttachment, DropActor, MoveTemp(DraggedActors)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
872         Иначе
874           Вызывает PerformAttachment(NAME_None, DropActor, MoveTemp(DraggedActors))
880   Вызывает EditorErrors.Notify(NSLOCTEXT("ActorAttachmentError", "AttachmentsFailed", "Attachments Failed!"))
882 Иначе
882   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
884     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
885     Объявляет — const FWorldTreeItem* WorldItem = DropTarget.CastTo<FWorldTreeItem>();
886     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
888     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
890     Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveOutlinerItems", "Move World Outliner Items"));
892     Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
896     Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
899     Если (Payload.Has<FActorTreeItem>())
901       Объявляет — TSet<const AActor*> ParentActors;
902       Объявляет — TSet<const AActor*> ChildActors;
904       Объявляет — TArray<AActor*> MovingActorsToValidRootObject;
905       Вызывает Payload.ForEachItem<FActorTreeItem>([&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (Actor) { // First mark this object as a parent, then set its children's path ParentActors.Add(Actor); const FFolder SrcFolder = Actor->GetFolder(); // If the folder root object changes, 1st pass will put actors at root. 2nd pass will set the destination path. FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None; Actor->SetFolderPath(NewPath); FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false); if ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel())) { MovingActorsToValidRootObject.Add(Actor); } } })
933       Перебор — for (const AActor* Parent : ParentActors)
935         Объявляет — USceneComponent* RootComp = Parent->GetRootComponent();
938         Если (RootComp && RootComp->GetAttachParent() && !ChildActors.Contains(Parent))
940           Если (AActor* OldParentActor = RootComp->GetAttachParent()->GetOwner())
943             Вызывает OldParentActor->Modify(/*bAlwaysMarkDirty=*/false)
945           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
949       Объявляет — auto MoveActorsToLevel = [](const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath) { // We are moving actors to another level const bool bWarnAboutReferences = true; const bool bWarnAboutRenaming = true; const bool bMoveAllOrFail = true; TArray<AActor*> MovedActors; if (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors)) { UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Failed to move actors because not all actors could be moved"); } // Once moved, update actors folder path for (AActor* Actor : MovedActors) { Actor->SetFolderPath_Recursively(InDestinationPath); } };
967       Если (DestinationPath.IsRootObjectPersistentLevel())
969         Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
970         Вызывает check(LevelInstanceSubsystem)
971         Объявляет — ULevel* DestinationLevel = RepresentingWorld->PersistentLevel;
972         Вызывает check(DestinationLevel)
974         Объявляет — TArray<AActor*> LevelInstanceActorsToMove;
975         Объявляет — TArray<AActor*> ActorsToMoveToPersistentLevel;
976         Вызывает Payload.ForEachItem<FActorTreeItem>([LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { check(ParentLevelInstance->IsEditing()); LevelInstanceActorsToMove.Add(Actor); } else { const FFolder ActorSrcFolder = Actor->GetFolder(); if (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel()) { ActorsToMoveToPersistentLevel.Add(Actor); } } })
995         Если (LevelInstanceActorsToMove.Num() > 0)
997           Объявляет — TArray<AActor*> MovedActors;
998           Вызывает LevelInstanceSubsystem->MoveActorsToLevel(LevelInstanceActorsToMove, DestinationLevel, &MovedActors)
1000           Перебор — for (AActor* Actor : MovedActors)
1002             Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
1005         Если (ActorsToMoveToPersistentLevel.Num() > 0)
1007           Вызывает MoveActorsToLevel(ActorsToMoveToPersistentLevel, DestinationLevel, DestinationPath.GetPath())
1010       Иначе
1010         Если (MovingActorsToValidRootObject.Num())
1012           Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr()))
1015             Вызывает check(TargetLevelInstance->IsEditing())
1017             Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
1018             Вызывает check(LevelInstanceSubsystem)
1019             Объявляет — TArray<AActor*> MovedActors;
1020             Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, MovingActorsToValidRootObject, &MovedActors)
1022             Перебор — for (AActor* Actor : MovedActors)
1024               Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
1027           Иначе
1027             Если (ULevel* DestinationLevel = Cast<ULevel>(DestinationPath.GetRootObjectPtr()))
1029               Вызывает MoveActorsToLevel(MovingActorsToValidRootObject, DestinationLevel, DestinationPath.GetPath())
```

<a id="sym-807921"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 816 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590302(FFolderTreeItem& Item)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [&DestinationPath]
817 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-807922"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 835 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590402(FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments)
```

Лямбда AST · строки 835–855

```
834 Захват лямбды — []
836 Объявляет — AActor* ParentActor = Parent.Get();
837 Если (ParentActor)
840   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors"));
843   Объявляет — bool bAttached = false;
844   Перебор — for (const TWeakObjectPtr<AActor>& Child : NewAttachments)
846     Объявляет — AActor* ChildActor = Child.Get();
847     Если (GEditor->CanParentActors(ParentActor, ChildActor))
849       Вызывает GEditor->ParentActors(ParentActor, ChildActor, SocketName)
851       Вызывает ChildActor->SetFolderPath_Recursively(ParentActor->GetFolderPath())
```

<a id="sym-807923"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 893 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590502(FFolderTreeItem& Item)
```

Лямбда AST · строки 893–895

```
892 Захват лямбды — [&DestinationPath]
894 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-807924"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 906 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590602(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 906–930

```
905 Захват лямбды — [&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject]
907 Объявляет — AActor* Actor = ActorItem.Actor.Get();
908 Если (Actor)
911   Вызывает ParentActors.Add(Actor)
913   Объявляет — const FFolder SrcFolder = Actor->GetFolder();
916   Объявляет — FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None;
918   Вызывает Actor->SetFolderPath(NewPath)
919   Вызывает FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false)
925   Если ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel()))
927     Вызывает MovingActorsToValidRootObject.Add(Actor)
```

<a id="sym-807925"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590602::__anon4acaa4590702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 919 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590602::__anon4acaa4590702(AActor* InActor)
```

Лямбда AST · строки 919–923

```
919 Захват лямбды — [&]
920 Вызывает ChildActors.Add(InActor)
921 Вызывает InActor->SetFolderPath(NewPath)
922 Возвращает true
```

<a id="sym-807926"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 950 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590802(const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath)
```

Лямбда AST · строки 950–965

```
949 Захват лямбды — []
952 Объявляет — const bool bWarnAboutReferences = true;
953 Объявляет — const bool bWarnAboutRenaming = true;
954 Объявляет — const bool bMoveAllOrFail = true;
955 Объявляет — TArray<AActor*> MovedActors;
956 Если (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors))
958   Вызывает UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Failed to move actors because not all actors could be moved")
961 Перебор — for (AActor* Actor : MovedActors)
963   Вызывает Actor->SetFolderPath_Recursively(InDestinationPath)
```

<a id="sym-807927"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 977 · function

```
FDisplayClusterLightCardOutlinerMode::OnDrop::__anon4acaa4590902(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 977–992

```
976 Захват лямбды — [LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel]
978 Объявляет — AActor* Actor = ActorItem.Actor.Get();
979 Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
981   Вызывает check(ParentLevelInstance->IsEditing())
982   Вызывает LevelInstanceActorsToMove.Add(Actor)
984 Иначе
986   Объявляет — const FFolder ActorSrcFolder = Actor->GetFolder();
987   Если (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel())
989     Вызывает ActorsToMoveToPersistentLevel.Add(Actor)
```

<a id="sym-807928"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCutActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1036 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditCutActorsBegin()
```

AST · строки 1036–1040

```
1038 Вызывает SceneOutliner->CopyFoldersBegin()
1039 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-807929"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCutActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1042 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditCutActorsEnd()
```

AST · строки 1042–1046

```
1044 Вызывает SceneOutliner->CopyFoldersEnd()
1045 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-807930"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1048 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsBegin()
```

Передаёт управление SceneOutliner->CopyFoldersBegin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1051

```
1050 Вызывает SceneOutliner->CopyFoldersBegin()
```

<a id="sym-807931"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1053 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsEnd()
```

Передаёт управление SceneOutliner->CopyFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1053–1056

```
1055 Вызывает SceneOutliner->CopyFoldersEnd()
```

<a id="sym-807932"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1058 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsBegin()
```

AST · строки 1058–1062

```
1060 Объявляет — const TArray<FName> FolderPaths = SceneOutliner->GetClipboardPasteFolders();
1061 Вызывает SceneOutliner->PasteFoldersBegin(FolderPaths)
```

<a id="sym-807933"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1064 · function

```
void FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsEnd()
```

Передаёт управление SceneOutliner->PasteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1064–1067

```
1066 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-807934"></a>

## FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1069 · function

```
void FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsBegin()
```

AST · строки 1069–1075

```
1071 Объявляет — FFolder::FRootObject CommonRootObject;
1072 Объявляет — TArray<FName> SelectedFolderPaths;
1073 Вызывает FFolder::GetFolderPathsAndCommonRootObject(SceneOutliner->GetSelection().GetData<FFolder>(FFolderPathSelector()), SelectedFolderPaths, CommonRootObject)
1074 Вызывает SceneOutliner->PasteFoldersBegin(SelectedFolderPaths)
```

<a id="sym-807935"></a>

## FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1077 · function

```
void FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsEnd()
```

Передаёт управление SceneOutliner->PasteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-807936"></a>

## FDisplayClusterLightCardOutlinerMode::OnDeleteActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1082 · function

```
void FDisplayClusterLightCardOutlinerMode::OnDeleteActorsBegin()
```

Передаёт управление SceneOutliner->DeleteFoldersBegin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1082–1085

```
1084 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-807937"></a>

## FDisplayClusterLightCardOutlinerMode::OnDeleteActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1087 · function

```
void FDisplayClusterLightCardOutlinerMode::OnDeleteActorsEnd()
```

Передаёт управление SceneOutliner->DeleteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1090

```
1089 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-807938"></a>

## FDisplayClusterLightCardOutlinerMode::RegisterContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1092 · function

```
void FDisplayClusterLightCardOutlinerMode::RegisterContextMenu()
```

AST · строки 1092–1188

```
1094 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1096 Если (!ToolMenus->IsMenuRegistered(UE::LightCardOutlinerMode::DefaultContextBaseMenuName))
1098   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(UE::LightCardOutlinerMode::DefaultContextBaseMenuName);
1100   Вызывает Menu->AddDynamicSection("DynamicHierarchySection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>(); if (!Context || !Context->SceneOutliner.IsValid()) { return; } // NOTE: the name "Section" is used in many other places FToolMenuSection& Section = InMenu->FindOrAddSection("Section"); Section.Label = LOCTEXT("HierarchySectionName", "Hierarchy"); SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get(); if (Context->bShowParentTree) { // Only show create folder if no items are selected or a folder is selected. // Actors will have the MoveTo option available to support folder creation. // This lightcard outliner implementation doesn't currently support the normal folder // hierarchy options like duplication. if (Context->NumSelectedItems == 0 || Context->NumSelectedFolders == 1) { FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, *SceneOutliner); } } }))
1126   Вызывает Menu->AddDynamicSection("DynamicMainSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { // We always create a section here, even if there is no parent so that clients can still extend the menu FToolMenuSection& Section = InMenu->AddSection("MainSection", LOCTEXT("OutlinerSectionName", "Outliner")); if (USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>()) { // Don't add any of these menu items if we're not showing the parent tree // Can't move worlds or level blueprints if (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->NumWorldsSelected == 0 && Context->SceneOutliner.IsValid()) { Section.AddSubMenu( "MoveActorsTo", LOCTEXT("MoveActorsTo", "Move To"), LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"), FNewToolMenuDelegate::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::FillFoldersSubMenu)); } if (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid()) { // Only add the menu option to wp levels if (!Context->bRepresentingGameWorld && Context->bRepresentingPartitionedWorld) { // If selection contains some unpinned items, show the pin option // If the selection contains folders, always show the pin option if (Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0) { Section.AddMenuEntry( "PinItems", LOCTEXT("Pin", "Pin"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::PinSelectedItems))); } // If the selection contains some pinned items, show the unpin option // If the selection contains folders, always show the unpin option if (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0) { Section.AddMenuEntry( "UnpinItems", LOCTEXT("Unpin", "Unpin"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::UnpinSelectedItems))); } } } if (Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid()) { SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get(); SceneOutliner->AddSourceControlMenuOptions(InMenu); } } }))
1184 Если (!ToolMenus->IsMenuRegistered(UE::LightCardOutlinerMode::DefaultContextMenuName))
1186   Вызывает ToolMenus->RegisterMenu(UE::LightCardOutlinerMode::DefaultContextMenuName, UE::LightCardOutlinerMode::DefaultContextBaseMenuName)
```

<a id="sym-807939"></a>

## FDisplayClusterLightCardOutlinerMode::RegisterContextMenu::__anon4acaa4590a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1101 · function

```
FDisplayClusterLightCardOutlinerMode::RegisterContextMenu::__anon4acaa4590a02(UToolMenu* InMenu)
```

Лямбда AST · строки 1101–1124

```
1100 Захват лямбды — []
1102 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
1103 Если (!Context || !Context->SceneOutliner.IsValid())
1105   Завершает вызов без значения
1109 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
1110 Записывает в Section.Label значение LOCTEXT("HierarchySectionName", "Hierarchy")
1112 Объявляет — SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get();
1113 Если (Context->bShowParentTree)
1119   Если (Context->NumSelectedItems == 0 || Context->NumSelectedFolders == 1)
1121     Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, *SceneOutliner)
```

<a id="sym-807940"></a>

## FDisplayClusterLightCardOutlinerMode::RegisterContextMenu::__anon4acaa4590b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1127 · function

```
FDisplayClusterLightCardOutlinerMode::RegisterContextMenu::__anon4acaa4590b02(UToolMenu* InMenu)
```

Лямбда AST · строки 1127–1181

```
1126 Захват лямбды — []
1129 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MainSection", LOCTEXT("OutlinerSectionName", "Outliner"));
1131 Если (USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>())
1135   Если (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->NumWorldsSelected == 0 && Context->SceneOutliner.IsValid())
1137     Вызывает Section.AddSubMenu( "MoveActorsTo", LOCTEXT("MoveActorsTo", "Move To"), LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"), FNewToolMenuDelegate::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::FillFoldersSubMenu))
1144   Если (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid())
1147     Если (!Context->bRepresentingGameWorld && Context->bRepresentingPartitionedWorld)
1151       Если (Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0)
1153         Вызывает Section.AddMenuEntry( "PinItems", LOCTEXT("Pin", "Pin"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::PinSelectedItems)))
1163       Если (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0)
1165         Вызывает Section.AddMenuEntry( "UnpinItems", LOCTEXT("Unpin", "Unpin"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::UnpinSelectedItems)))
1175   Если (Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid())
1177     Объявляет — SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get();
1178     Вызывает SceneOutliner->AddSourceControlMenuOptions(InMenu)
```

<a id="sym-807941"></a>

## FDisplayClusterLightCardOutlinerMode::CanPasteFoldersOnlyFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1190 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanPasteFoldersOnlyFromClipboard() const
```

AST · строки 1190–1195

```
1192 Объявляет — FString PasteString;
1193 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
1194 Возвращает PasteString.StartsWith("BEGIN FOLDERLIST")
```

<a id="sym-807942"></a>

## FDisplayClusterLightCardOutlinerMode::GetFolderNamesFromPayload

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1197 · function

```
bool FDisplayClusterLightCardOutlinerMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

AST · строки 1197–1201

```
1200 Возвращает FFolder::GetFolderPathsAndCommonRootObject(InPayload.GetData<FFolder>(FFolderPathSelector()), OutFolders, OutCommonRootObject)
```

<a id="sym-807943"></a>

## FDisplayClusterLightCardOutlinerMode::GetWorldDefaultRootFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1203 · function

```
FFolder FDisplayClusterLightCardOutlinerMode::GetWorldDefaultRootFolder() const
```

AST · строки 1203–1206

```
1205 Возвращает FFolder::GetWorldRootFolder(RepresentingWorld.Get())
```

<a id="sym-807944"></a>

## FDisplayClusterLightCardOutlinerMode::UpdateGlobalActorSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.cpp, строка 1208 · function

```
void FDisplayClusterLightCardOutlinerMode::UpdateGlobalActorSelection()
```

AST · строки 1208–1229

```
1210 Объявляет — TArray<AActor*> SelectedActors = SceneOutliner->GetSelection().GetData<AActor*>(FActorSelector());
1212 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "SelectActors", "Select Actors"));
1213 Вызывает GEditor->GetSelectedActors()->Modify()
1215 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1217 Вызывает GEditor->SelectNone(false, true, true)
1219 Объявляет — const bool bShouldSelect = true;
1220 Объявляет — const bool bNotifyAfterSelect = false;
1221 Объявляет — const bool bSelectEvenIfHidden = true;
1222 Перебор — for (AActor* Actor : SelectedActors)
1224   Вызывает GEditor->SelectActor(Actor, bShouldSelect, bNotifyAfterSelect, bSelectEvenIfHidden)
1227 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify*/false)
1228 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-807945"></a>

## FDisplayClusterLightCardOutlinerMode::FDisplayClusterLightCardOutlinerMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 18 · prototype

```
FDisplayClusterLightCardOutlinerMode::FDisplayClusterLightCardOutlinerMode(SSceneOutliner * InSceneOutliner,TWeakPtr<SDisplayClusterLightCardOutliner> InLightCardOutliner,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay=nullptr)
```

[Разбор связанной реализации](symbols-0808.md#sym-807898)

<a id="sym-807946"></a>

## FDisplayClusterLightCardOutlinerMode::SynchronizeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 23 · prototype

```
void FDisplayClusterLightCardOutlinerMode::SynchronizeSelection()
```

[Разбор связанной реализации](symbols-0808.md#sym-807900)

<a id="sym-807947"></a>

## FDisplayClusterLightCardOutlinerMode::IsInteractive

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 24 · function

```
bool FDisplayClusterLightCardOutlinerMode::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-807948"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 25 · prototype

```
FCreateSceneOutlinerMode FDisplayClusterLightCardOutlinerMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ()) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807901)

<a id="sym-807949"></a>

## FDisplayClusterLightCardOutlinerMode::CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 26 · prototype

```
TSharedPtr<SWidget> FDisplayClusterLightCardOutlinerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0808.md#sym-807904)

<a id="sym-807950"></a>

## FDisplayClusterLightCardOutlinerMode::GetSelectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 27 · function

```
ESelectionMode::Type FDisplayClusterLightCardOutlinerMode::GetSelectionMode() const
```

AST · строки 27–27

```
27 Возвращает ESelectionMode::Multi
```

<a id="sym-807951"></a>

## FDisplayClusterLightCardOutlinerMode::SupportsKeyboardFocus

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 28 · function

```
bool FDisplayClusterLightCardOutlinerMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-807952"></a>

## FDisplayClusterLightCardOutlinerMode::ShouldShowFolders

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 29 · function

```
bool FDisplayClusterLightCardOutlinerMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-807953"></a>

## FDisplayClusterLightCardOutlinerMode::SupportsCreateNewFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 30 · function

```
bool FDisplayClusterLightCardOutlinerMode::SupportsCreateNewFolder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-807954"></a>

## FDisplayClusterLightCardOutlinerMode::ShowStatusBar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 31 · function

```
bool FDisplayClusterLightCardOutlinerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-807955"></a>

## FDisplayClusterLightCardOutlinerMode::ShowViewButton

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 32 · function

```
bool FDisplayClusterLightCardOutlinerMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-807956"></a>

## FDisplayClusterLightCardOutlinerMode::ShowFilterOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 33 · function

```
bool FDisplayClusterLightCardOutlinerMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-807957"></a>

## FDisplayClusterLightCardOutlinerMode::OnItemDoubleClick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 34 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0808.md#sym-807905)

<a id="sym-807958"></a>

## FDisplayClusterLightCardOutlinerMode::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 35 · prototype

```
FReply FDisplayClusterLightCardOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0808.md#sym-807906)

<a id="sym-807959"></a>

## FDisplayClusterLightCardOutlinerMode::CanDelete

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 36 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanDelete() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807907)

<a id="sym-807960"></a>

## FDisplayClusterLightCardOutlinerMode::CanRename

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 37 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanRename() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807908)

<a id="sym-807961"></a>

## FDisplayClusterLightCardOutlinerMode::CanRenameItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 38 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807909)

<a id="sym-807962"></a>

## FDisplayClusterLightCardOutlinerMode::CanCut

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 39 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanCut() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807910)

<a id="sym-807963"></a>

## FDisplayClusterLightCardOutlinerMode::CanCopy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 40 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807911)

<a id="sym-807964"></a>

## FDisplayClusterLightCardOutlinerMode::CanPaste

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 41 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807912)

<a id="sym-807965"></a>

## FDisplayClusterLightCardOutlinerMode::CreateNewFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 42 · prototype

```
FFolder FDisplayClusterLightCardOutlinerMode::CreateNewFolder()
```

[Разбор связанной реализации](symbols-0808.md#sym-807913)

<a id="sym-807966"></a>

## FDisplayClusterLightCardOutlinerMode::GetFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 43 · prototype

```
FFolder FDisplayClusterLightCardOutlinerMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

[Разбор связанной реализации](symbols-0808.md#sym-807914)

<a id="sym-807967"></a>

## FDisplayClusterLightCardOutlinerMode::CreateFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 44 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CreateFolder(const FFolder & NewFolder)
```

[Разбор связанной реализации](symbols-0808.md#sym-807915)

<a id="sym-807968"></a>

## FDisplayClusterLightCardOutlinerMode::ReparentItemToFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 45 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-0808.md#sym-807916)

<a id="sym-807969"></a>

## FDisplayClusterLightCardOutlinerMode::CanSupportDragAndDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 46 · function

```
bool FDisplayClusterLightCardOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-807970"></a>

## FDisplayClusterLightCardOutlinerMode::CreateDragDropOperation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 47 · prototype

```
TSharedPtr<FDragDropOperation> FDisplayClusterLightCardOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807917)

<a id="sym-807971"></a>

## FDisplayClusterLightCardOutlinerMode::ParseDragDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 48 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807918)

<a id="sym-807972"></a>

## FDisplayClusterLightCardOutlinerMode::ValidateDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 49 · prototype

```
FSceneOutlinerDragValidationInfo FDisplayClusterLightCardOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807919)

<a id="sym-807973"></a>

## FDisplayClusterLightCardOutlinerMode::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 50 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807920)

<a id="sym-807974"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCutActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 53 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditCutActorsBegin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807928)

Комментарий исходника

```
Called by engine when edit cut actors begins
```

<a id="sym-807975"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCutActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 56 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditCutActorsEnd()
```

[Разбор связанной реализации](symbols-0808.md#sym-807929)

Комментарий исходника

```
Called by engine when edit cut actors ends
```

<a id="sym-807976"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 59 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsBegin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807930)

Комментарий исходника

```
Called by engine when edit copy actors begins
```

<a id="sym-807977"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 62 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditCopyActorsEnd()
```

[Разбор связанной реализации](symbols-0808.md#sym-807931)

Комментарий исходника

```
Called by engine when edit copy actors ends
```

<a id="sym-807978"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 65 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsBegin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807932)

Комментарий исходника

```
Called by engine when edit paste actors begins
```

<a id="sym-807979"></a>

## FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 68 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnEditPasteActorsEnd()
```

[Разбор связанной реализации](symbols-0808.md#sym-807933)

Комментарий исходника

```
Called by engine when edit paste actors ends
```

<a id="sym-807980"></a>

## FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 71 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsBegin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807934)

Комментарий исходника

```
Called by engine when edit duplicate actors begins
```

<a id="sym-807981"></a>

## FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 74 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-0808.md#sym-807935)

Комментарий исходника

```
Called by engine when edit duplicate actors ends
```

<a id="sym-807982"></a>

## FDisplayClusterLightCardOutlinerMode::OnDeleteActorsBegin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 77 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnDeleteActorsBegin()
```

[Разбор связанной реализации](symbols-0808.md#sym-807936)

Комментарий исходника

```
Called by engine when edit delete actors begins
```

<a id="sym-807983"></a>

## FDisplayClusterLightCardOutlinerMode::OnDeleteActorsEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 80 · prototype

```
void FDisplayClusterLightCardOutlinerMode::OnDeleteActorsEnd()
```

[Разбор связанной реализации](symbols-0808.md#sym-807937)

Комментарий исходника

```
Called by engine when edit delete actors ends
```

<a id="sym-807984"></a>

## FDisplayClusterLightCardOutlinerMode::RegisterContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 83 · prototype

```
void FDisplayClusterLightCardOutlinerMode::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-0808.md#sym-807938)

<a id="sym-807985"></a>

## FDisplayClusterLightCardOutlinerMode::CanPasteFoldersOnlyFromClipboard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 84 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::CanPasteFoldersOnlyFromClipboard() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807941)

<a id="sym-807986"></a>

## FDisplayClusterLightCardOutlinerMode::GetFolderNamesFromPayload

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 85 · prototype

```
bool FDisplayClusterLightCardOutlinerMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807942)

<a id="sym-807987"></a>

## FDisplayClusterLightCardOutlinerMode::GetWorldDefaultRootFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 86 · prototype

```
FFolder FDisplayClusterLightCardOutlinerMode::GetWorldDefaultRootFolder() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807943)

<a id="sym-807988"></a>

## FDisplayClusterLightCardOutlinerMode::UpdateGlobalActorSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/DisplayClusterLightCardOutlinerMode.h, строка 89 · prototype

```
void FDisplayClusterLightCardOutlinerMode::UpdateGlobalActorSelection()
```

[Разбор связанной реализации](symbols-0808.md#sym-807944)

Комментарий исходника

```
Updates GEditor selection
```

<a id="sym-807989"></a>

## SDisplayClusterLightCardOutliner::~SDisplayClusterLightCardOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 34 · function

```
SDisplayClusterLightCardOutliner::~SDisplayClusterLightCardOutliner()
```

AST · строки 34–40

```
36 Если (SceneOutliner.IsValid() && SceneOutlinerSelectionChanged.IsValid())
38   Вызывает SceneOutliner->GetOnItemSelectionChanged().Remove(SceneOutlinerSelectionChanged)
```

<a id="sym-807990"></a>

## SDisplayClusterLightCardOutliner::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 42 · function

```
void SDisplayClusterLightCardOutliner::Construct(const FArguments & InArgs,TSharedPtr<FDisplayClusterLightCardEditor> InLightCardEditor,TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 42–53

```
44 Записывает в LightCardEditorPtr значение InLightCardEditor
45 Вызывает check(LightCardEditorPtr.IsValid())
47 Записывает в CommandList значение InCommandList
49 Записывает в RootActor значение InLightCardEditor->GetActiveRootActor()
50 Вызывает CreateWorldOutliner()
52 Вызывает SelectActors(LightCardEditorPtr.Pin()->GetSelectedActorsAs<AActor>())
```

<a id="sym-807991"></a>

## SDisplayClusterLightCardOutliner::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 55 · function

```
void SDisplayClusterLightCardOutliner::SetRootActor(ADisplayClusterRootActor * NewRootActor)
```

AST · строки 55–85

```
57 Объявляет — TArray<AActor*> PreviouslySelectedActors;
58 Если (LightCardEditorPtr.IsValid())
60   Записывает в PreviouslySelectedActors значение LightCardEditorPtr.Pin()->GetSelectedActorsAs<AActor>()
63 Перебор — for (TWeakObjectPtr<AActor> Actor : NonOutlinerSelectedActors)
65   Если (Actor.IsValid())
67     Вызывает PreviouslySelectedActors.AddUnique(Actor.Get())
71 Записывает в RootActor значение NewRootActor
73 Вызывает FillActorList()
74 Если (SceneOutliner.IsValid())
76   Вызывает SceneOutliner->FullRefresh()
81 Если (LightCardEditorPtr.IsValid())
83   Вызывает LightCardEditorPtr.Pin()->SelectActors(MoveTemp(PreviouslySelectedActors))
```

<a id="sym-807992"></a>

## SDisplayClusterLightCardOutliner::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 87 · function

```
void SDisplayClusterLightCardOutliner::GetSelectedActors(TArray<AActor * > & OutSelectedActors) const
```

AST · строки 87–106

```
89 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedOutlinerActors = SceneOutliner->GetSelectedItems();
90 Перебор — for (const FSceneOutlinerTreeItemPtr& SelectedLightCard : SelectedOutlinerActors)
92   Объявляет — TSharedPtr<FStageActorTreeItem> MatchingTreeItem = GetStageActorTreeItemFromOutliner(SelectedLightCard);
93   Если (MatchingTreeItem.IsValid() && MatchingTreeItem->Actor.IsValid())
95     Вызывает OutSelectedActors.Add(MatchingTreeItem->Actor.Get())
99 Перебор — for (TWeakObjectPtr<AActor> Actor : NonOutlinerSelectedActors)
101   Если (Actor.IsValid())
103     Вызывает OutSelectedActors.Add(Actor.Get())
```

<a id="sym-807993"></a>

## SDisplayClusterLightCardOutliner::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 108 · function

```
void SDisplayClusterLightCardOutliner::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

AST · строки 108–147

```
110 Вызывает NonOutlinerSelectedActors.Empty()
112 Если (bIsOutlinerChangingSelection)
115   Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnOutlinerSelectionChanged().Broadcast(ActorsToSelect)
116   Завершает вызов без значения
119 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedTreeItems;
120 Объявляет — TArray<AActor*> SelectedActors;
121 Вызывает CachedOutlinerItems.Reset()
123 Перебор — for (const TSharedPtr<FStageActorTreeItem>& TreeItem : StageActorTreeItems)
125   Если (ActorsToSelect.Contains(TreeItem->Actor))
127     Если (FSceneOutlinerTreeItemPtr OutlinerItem = SceneOutliner->GetTreeItem(TreeItem->Actor.Get()))
129       Вызывает SelectedTreeItems.Add(OutlinerItem)
130       Вызывает SelectedActors.Add(TreeItem->Actor.Get())
135 Перебор — for (AActor* Actor : ActorsToSelect)
137   Если (!SelectedActors.Contains(Actor))
139     Вызывает NonOutlinerSelectedActors.Add(Actor)
143 Записывает в CachedOutlinerItems значение SelectedTreeItems
144 Вызывает SceneOutliner->SetItemSelection(SelectedTreeItems, true)
146 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnOutlinerSelectionChanged().Broadcast(ActorsToSelect)
```

<a id="sym-807994"></a>

## SDisplayClusterLightCardOutliner::RestoreCachedSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 149 · function

```
void SDisplayClusterLightCardOutliner::RestoreCachedSelection()
```

AST · строки 149–189

```
151 Объявляет — TArray<AActor*> ActorsToSelect;
152 Объявляет — TArray<TSharedPtr<ISceneOutlinerTreeItem>> AdditionalTreeItemsToSelect;
154 Перебор — for (TSharedPtr<ISceneOutlinerTreeItem> CachedItem : CachedOutlinerItems)
156   Если (CachedItem.IsValid())
158     Если (const FActorTreeItem* ActorItem = CachedItem->CastTo<FActorTreeItem>())
160       Если (ActorItem->Actor.IsValid())
162         Вызывает ActorsToSelect.Add(ActorItem->Actor.Get())
165     Иначе
167       Вызывает AdditionalTreeItemsToSelect.Add(CachedItem)
172 Перебор — for (TWeakObjectPtr<AActor> Actor : NonOutlinerSelectedActors)
174   Если (Actor.IsValid())
176     Вызывает ActorsToSelect.Add(Actor.Get())
180 Если (LightCardEditorPtr.IsValid())
182   Вызывает LightCardEditorPtr.Pin()->SelectActors(MoveTemp(ActorsToSelect))
185 Если (AdditionalTreeItemsToSelect.Num() > 0)
187   Вызывает SceneOutliner->AddToSelection(AdditionalTreeItemsToSelect)
```

<a id="sym-807995"></a>

## SDisplayClusterLightCardOutliner::CanDeleteSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 191 · function

```
bool SDisplayClusterLightCardOutliner::CanDeleteSelectedFolder() const
```

AST · строки 191–200

```
193 Если (SceneOutliner.IsValid())
195   Объявляет — const FDisplayClusterLightCardOutlinerMode* Mode = static_cast<const FDisplayClusterLightCardOutlinerMode*>(SceneOutliner->GetMode());
196   Возвращает Mode->CanDelete()
199 Возвращает false
```

<a id="sym-807996"></a>

## SDisplayClusterLightCardOutliner::CanCutSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 202 · function

```
bool SDisplayClusterLightCardOutliner::CanCutSelectedFolder() const
```

AST · строки 202–211

```
204 Если (SceneOutliner.IsValid())
206   Объявляет — const FDisplayClusterLightCardOutlinerMode* Mode = static_cast<const FDisplayClusterLightCardOutlinerMode*>(SceneOutliner->GetMode());
207   Возвращает Mode->CanCut()
210 Возвращает false
```

<a id="sym-807997"></a>

## SDisplayClusterLightCardOutliner::CanCopySelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 213 · function

```
bool SDisplayClusterLightCardOutliner::CanCopySelectedFolder() const
```

AST · строки 213–222

```
215 Если (SceneOutliner.IsValid())
217   Объявляет — const FDisplayClusterLightCardOutlinerMode* Mode = static_cast<const FDisplayClusterLightCardOutlinerMode*>(SceneOutliner->GetMode());
218   Возвращает Mode->CanCopy()
221 Возвращает false
```

<a id="sym-807998"></a>

## SDisplayClusterLightCardOutliner::CanPasteSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 224 · function

```
bool SDisplayClusterLightCardOutliner::CanPasteSelectedFolder() const
```

AST · строки 224–233

```
226 Если (SceneOutliner.IsValid())
228   Объявляет — const FDisplayClusterLightCardOutlinerMode* Mode = static_cast<const FDisplayClusterLightCardOutlinerMode*>(SceneOutliner->GetMode());
229   Возвращает Mode->CanPaste()
232 Возвращает false
```

<a id="sym-807999"></a>

## SDisplayClusterLightCardOutliner::CanRenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 235 · function

```
bool SDisplayClusterLightCardOutliner::CanRenameSelectedItem() const
```

AST · строки 235–248

```
237 Если (SceneOutliner.IsValid())
239   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedOutlinerItems = SceneOutliner->GetSelectedItems();
240   Объявляет — const FDisplayClusterLightCardOutlinerMode* Mode = static_cast<const FDisplayClusterLightCardOutlinerMode*>(SceneOutliner->GetMode());
241   Если (SelectedOutlinerItems.Num() == 1 && SelectedOutlinerItems[0].IsValid())
243     Возвращает Mode->CanRenameItem(*SelectedOutlinerItems[0].Get())
247 Возвращает false
```

<a id="sym-808000"></a>

## SDisplayClusterLightCardOutliner::RenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 250 · function

```
void SDisplayClusterLightCardOutliner::RenameSelectedItem()
```

AST · строки 250–260

```
252 Если (SceneOutliner.IsValid())
254   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
255   Если (SelectedItems.Num() == 1)
257     Вызывает SelectedItems[0]->RenameRequestEvent.ExecuteIfBound()
```


# Записи 1033001–1034000

[По модулям](README.md) · [Предыдущий том](symbols-1033.md) · [Следующий том](symbols-1035.md)

<a id="sym-1033001"></a>

## UEditorTRSGizmo::OnTerminateSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5121 · function

```
void UEditorTRSGizmo::OnTerminateSingleClickAndDragSequence()
```

AST · строки 5121–5150

```
5123 Вызывает UE_CLOGF(ModeAxisOverride.IsSet(), LogEditorTRSGizmo, Log, "Dropping Mode axis override")
5124 Вызывает ModeAxisOverride.Reset()
5126 Если (!bInInteraction)
5128   Завершает вызов без значения
5131 Вызывает EndTransformEditSequence()
5133 Записывает в bInInteraction значение false
5134 Записывает в bOnlyUpdatePivot значение false
5136 Вызывает UpdateCursor(EGizmoElementInteractionState::Interacting, LastHitPart, true)
5138 Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
5140   Вызывает ResetSelectedStates(CurrentMode)
5142   Вызывает UpdateSelectedState(true, LastHitPart)
5143   Вызывает UpdateInteractingState(false, LastHitPart)
5145   Вызывает UpdateSelectedState(true, GetCurrentModeLastHitPart(), true)
5148 Вызывает PendingDragFunction.Reset()
5149 Вызывает EndDeltas()
```

<a id="sym-1033002"></a>

## UEditorTRSGizmo::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5152 · function

```
void UEditorTRSGizmo::OnKeyPressed(const FKey & KeyID)
```

AST · строки 5152–5175

```
5154 Если (KeyID == EKeys::Escape)
5156   Если (ensure(StateTarget))
5158     Вызывает StateTarget->CancelUpdate()
5159     Вызывает OnTerminateSingleClickAndDragSequence()
5162 Иначе
5162   Если (!bInInteraction && ( KeyID == EKeys::Up || KeyID == EKeys::Down || KeyID == EKeys::Right || KeyID == EKeys::Left))
5165     Если (NudgeData.PressedKeys.IsEmpty())
5167       Вызывает BeginTransformEditSequence()
5170     Вызывает NudgeData.PressedKeys.AddUnique(KeyID)
5171     Записывает в NudgeData.TimeSinceLastNudge значение 0.0f
5173     Вызывает NudgeSelection(NudgeData.GetCurrentKey())
```

<a id="sym-1033003"></a>

## UEditorTRSGizmo::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5177 · function

```
void UEditorTRSGizmo::OnKeyReleased(const FKey & KeyID)
```

AST · строки 5177–5192

```
5179 Если (KeyID == EKeys::Up || KeyID == EKeys::Down || KeyID == EKeys::Right || KeyID == EKeys::Left)
5181   Вызывает NudgeData.PressedKeys.Remove(KeyID)
5183   Если (NudgeData.PressedKeys.IsEmpty())
5185     Объявляет — const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart();
5186     Вызывает UpdateInteractingState(false, ModeLastHitPart)
5188     Вызывает EndTransformEditSequence()
5189     Записывает в NudgeData.TimeSinceLastNudge значение 0.0f
```

<a id="sym-1033004"></a>

## UEditorTRSGizmo::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5194 · function

```
void UEditorTRSGizmo::OnForceEndCapture()
```

AST · строки 5194–5205

```
5196 Вызывает OnTerminateSingleClickAndDragSequence()
5198 Записывает в bCameraFollowsMovement значение false
5199 Записывает в bResetDragTranslate значение false
5200 Записывает в bRotationPrecisionModeDirty значение false
5201 Записывает в bAltKeyDown значение false
5202 Записывает в bCtrlKeyDown значение false
5203 Записывает в bShiftKeyDown значение false
5204 Вызывает NudgeData.Reset()
```

<a id="sym-1033005"></a>

## UEditorTRSGizmo::OnUpdateModifierState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5207 · function

```
void UEditorTRSGizmo::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 5207–5290

```
5209 Если (ModifierID == UE::Editor::ViewportInteractions::ShiftKeyMod)
5211   Если (bShiftKeyDown != bIsOn)
5213     Записывает в bShiftKeyDown значение bIsOn
5216     Если (IsRotationPrecisionMode())
5218       Вызывает PendingDragFunction.Reset()
5219       Записывает в bRotationPrecisionModeDirty значение true
5223   Если (bCameraFollowsMovement != bIsOn)
5225     Записывает в bResetDragTranslate значение true
5228     Вызывает PendingDragFunction.Reset()
5230     Записывает в bCameraFollowsMovement значение bIsOn
5232     Если (bInInteraction)
5235       Если (bCameraFollowsMovement)
5237         Вызывает CacheCursorPosition()
5240       Если (!bCameraFollowsMovement && CurrentMode == EGizmoTransformMode::Translate)
5242         Вызывает RestoreCursorPosition()
5244       Вызывает UpdateCursor(EGizmoElementInteractionState::Interacting, LastHitPart)
5248 Иначе
5248   Если (ModifierID == UE::Editor::ViewportInteractions::AltKeyMod)
5250     Если (bAltKeyDown != bIsOn)
5252       Записывает в bAltKeyDown значение bIsOn
5254       Если (bAltKeyDown && bInInteraction && AllowsDragDuplicate(EDragDuplicateContext::Action))
5257         Объявляет — constexpr bool bDroppingDuplicate = true;
5258         Вызывает DuplicateSelection(bDroppingDuplicate)
5262   Иначе
5262     Если (ModifierID == UE::Editor::ViewportInteractions::CtrlKeyMod)
5264       Если (bCtrlKeyDown != bIsOn)
5266         Записывает в bCtrlKeyDown значение bIsOn
5268         Если (CurrentMode == EGizmoTransformMode::Rotate)
5270           Вызывает PendingDragFunction.Reset()
5271           Записывает в bRotationPrecisionModeDirty значение true
5273           Если (bInInteraction && !bIndirectManipulation)
5275             Если (IsRotationPrecisionMode())
5278               Вызывает CacheCursorPosition()
5280             Иначе
5283               Вызывает RestoreCursorPosition()
5285             Вызывает UpdateCursor(EGizmoElementInteractionState::Interacting, LastHitPart)
```

<a id="sym-1033006"></a>

## UEditorTRSGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5292 · function

```
void UEditorTRSGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 5292–5296

```
5294 Вызывает ensureMsgf(false, TEXT("OnClickRelease without a boolean argument is a member of IClickDragBehaviorTarget. It should not be used as this class uses ISingleClickAndDragBehaviorTarget instead."))
5295 Вызывает OnClickRelease(ReleasePos, true)
```

<a id="sym-1033007"></a>

## UEditorTRSGizmo::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5298 · function

```
void UEditorTRSGizmo::OnTerminateDragSequence()
```

AST · строки 5298–5302

```
5300 Вызывает ensureMsgf(false, TEXT("OnTerminateDragSequence is a member of IClickDragBehaviorTarget. It should not be used as this class uses ISingleClickAndDragBehaviorTarget instead."))
5301 Вызывает OnTerminateSingleClickAndDragSequence()
```

<a id="sym-1033008"></a>

## UEditorTRSGizmo::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5304 · function

```
void UEditorTRSGizmo::BeginTransformEditSequence()
```

AST · строки 5304–5348

```
5306 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "[%lli] BeginTransformEditSequence", GFrameCounter)
5310 Записывает в DebugData.bIsEditing значение true
5311 Записывает в DebugData.TransformStart значение CurrentTransform
5314 Если (ensure(ActiveTarget))
5316   Если (ActiveTarget->bSetPivotMode || bOnlyUpdatePivot)
5318     Вызывает ActiveTarget->BeginPivotEditSequence()
5320   Иначе
5322     Вызывает ActiveTarget->BeginTransformEditSequence()
5326 Если (ensure(StateTarget))
5328   Вызывает StateTarget->BeginUpdate()
5332 Записывает в StartTransform значение GetActiveTransform()
5333 Записывает в CurrentTransform значение StartTransform
5335 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "StartTransform.Scale: %.1f", StartTransform.GetScale3D().X)
5338 Если (bCameraFollowsMovement || IsRotationPrecisionMode())
5340   Вызывает CacheCursorPosition()
5344 Если (bAltKeyDown && bInInteraction && AllowsDragDuplicate(EDragDuplicateContext::Action))
5346   Вызывает DuplicateSelection()
```

<a id="sym-1033009"></a>

## UEditorTRSGizmo::EndTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5350 · function

```
void UEditorTRSGizmo::EndTransformEditSequence()
```

AST · строки 5350–5377

```
5352 Вызывает UE_LOGF(LogEditorTRSGizmo, Verbose, "[%lli] EndTransformEditSequence", GFrameCounter)
5356 Записывает в DebugData.bIsEditing значение false
5359 Если (ensure(StateTarget))
5361   Вызывает StateTarget->EndUpdate()
5364 Если (ensure(ActiveTarget))
5366   Если (ActiveTarget->bSetPivotMode || bOnlyUpdatePivot)
5368     Вызывает ActiveTarget->EndPivotEditSequence()
5370   Иначе
5372     Вызывает ActiveTarget->EndTransformEditSequence()
5375   Записывает в CurrentTransform значение GetActiveTransform()
```

<a id="sym-1033010"></a>

## UEditorTRSGizmo::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5379 · function

```
const FTransformGizmoStyle & UEditorTRSGizmo::GetStyle() const
```

Границы Ctags · строки 5379–5382

```
5381 Возвращает Style
```

<a id="sym-1033011"></a>

## UEditorTRSGizmo::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5384 · function

```
void UEditorTRSGizmo::SetStyle(const FTransformGizmoStyle & InStyle)
```

AST · строки 5384–5390

```
5386 Записывает в Style значение InStyle
5387 Вызывает Style.MakeValid()
5389 Вызывает ApplyStyle()
```

<a id="sym-1033012"></a>

## UEditorTRSGizmo::OnClickPressAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5392 · function

```
void UEditorTRSGizmo::OnClickPressAxis(const FInputDeviceRay & PressPos)
```

AST · строки 5392–5463

```
5394 Если (!ensure(TranslateGroupElement))
5396   Завершает вызов без значения
5399 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
5403 Объявляет — UE::Geometry::FFrame3d Plane = TranslateGroupElement->MakePlane(CurrentTransform, GizmoViewContext, GetCoordinateSystem(), GetInteractionAxisList());
5404 Если (IsAxisSingular(GetInteractionAxisList()))
5406   Записывает в Plane значение ModifyPlaneForView(Plane, GizmoViewContext, NormalToRemove)
5409 Вызывает InitializeInteractionPlanes(Plane)
5411 Вызывает InitializeScreenInteraction(PressPos)
5415 Записывает в InteractionAxisStartParam значение InteractionAxisCurrParam = 0.0f
5418 Записывает в InteractionScreenObjectPos2D значение GizmoViewContext->WorldToPixel(InteractionPlanarOrigin)
5420 Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::FromAxisList(GetInteractionAxisList()));
5421 Записывает в InteractionScreenAxisDirection значение GetScreenProjectedAxis( GizmoViewContext, LocalAxisDirection, CurrentTransform) .GetSafeNormal()
5427 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = PressPos.ScreenPosition
5431 Если (bIndirectManipulation || CameraFollowsMovement())
5433   Вызывает InitializeScreenSpaceTranslate(PressPos)
5435 Иначе
5437   Объявляет — FVector::FReal HitDepth;
5438   Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
5440     Записывает в InteractionPlanarStartPoint значение PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth
5441     Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint
5444     Если (GizmoLocals::DoDebugDraw())
5446       Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
5447       Вызывает DebugData.InteractionStart.SetLocation(InteractionPlanarStartPoint)
5448       Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarStartPoint)
5449       Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
5454 Если (TranslateGroupElement)
5456   Вызывает BeginTranslateDelta()
5459 Записывает в bInInteraction значение true
5460 Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, LastHitPart)
5462 Записывает в CumulativeDragDelta значение FVector::ZeroVector
```

<a id="sym-1033013"></a>

## UEditorTRSGizmo::OnDragStartTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5465 · function

```
void UEditorTRSGizmo::OnDragStartTranslateAxis(const FInputDeviceRay & PressPos)
```

AST · строки 5465–5502

```
5467 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
5469 Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::FromAxisList(GetInteractionAxisList()));
5471 Объявляет — const FVector2D Bidirection2D = FVector2D(-InteractionScreenAxisDirection.Y, InteractionScreenAxisDirection.X).GetSafeNormal();
5472 Если (!Bidirection2D.IsNearlyZero())
5474   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
5476   Объявляет — float DistanceToNearestPoint = 0.0f;
5477   Объявляет — FVector2D NearestPoint2D = NearestPointOnLine2D(InteractionScreenStartPos, InteractionScreenAxisDirection, PressPos.ScreenPosition, DistanceToNearestPoint);
5479   Объявляет — const FVector AxisOrigin = StartTransform.GetLocation();
5480   Объявляет — const FVector AxisDirection = GetWorldAxis(LocalAxisDirection);
5482   Объявляет — const FRay3d RayFromScreenPoint = ScreenPointToWorldRay(NearestPoint2D, GizmoViewContext);
5483   Объявляет — FVector NearestPointOnAxis = FVector::ZeroVector;
5484   Объявляет — FVector UnusedNearestPointOnRay = FVector::ZeroVector;
5485   Объявляет — float DistanceAlongAxis = 0.0f;
5486   Объявляет — float DistanceAlongRay = 0.0f;
5487   Вызывает GizmoMath::NearestPointOnLineToRay( AxisOrigin, AxisDirection, RayFromScreenPoint.Origin, RayFromScreenPoint.Direction, NearestPointOnAxis, DistanceAlongAxis, UnusedNearestPointOnRay, DistanceAlongRay)
5494   Если (FMath::IsNearlyZero(DistanceAlongRay))
5496     Завершает вызов без значения
5499   Записывает в InteractionAxisStartParam значение DistanceAlongAxis
5500   Записывает в InteractionAxisCurrParam значение InteractionAxisStartParam
```

<a id="sym-1033014"></a>

## UEditorTRSGizmo::SnapTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5504 · function

```
void UEditorTRSGizmo::SnapTranslate(FVector & InOutWorldDelta,const EAxisList::Type InAxisList,const FRay & InRay) const
```

AST · строки 5504–5569

```
5506 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
5507 Если (!GizmoManager)
5509   Завершает вызов без значения
5512 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
5514   Объявляет — const FTransform& ActiveTransform = GetActiveTransform();
5516   Объявляет — FSceneSnapQueryRequest SnapRequest;
5517   Записывает в SnapRequest.Transform значение ActiveTransform
5518   Записывает в SnapRequest.RequestCoordinateSpace значение GetCurrentPartCoordinateSystem()
5519   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Position
5520   Записывает в SnapRequest.AxisList значение InAxisList
5521   Записывает в SnapRequest.WorldRay значение InRay
5524   Объявляет — FVector PositionToSnap = InOutWorldDelta;
5525   Если (SnapRequest.RequestCoordinateSpace == EToolContextCoordinateSystem::Local)
5528     Объявляет — const FQuat Rotation = ActiveTransform.GetRotation();
5529     Записывает в PositionToSnap значение Rotation.Inverse() * InOutWorldDelta
5531     Записывает в SnapRequest.CoordinateTransform значение ActiveTransform
5533   Иначе
5533     Если (SnapRequest.RequestCoordinateSpace == EToolContextCoordinateSystem::Screen)
5535       Объявляет — const FQuat Rotation = FQuat(ScreenPlane.Rotation);
5538       Вызывает SnapRequest.CoordinateTransform.SetIdentity()
5539       Вызывает SnapRequest.CoordinateTransform.SetRotation(Rotation)
5541       Записывает в PositionToSnap значение Rotation.Inverse() * InOutWorldDelta
5544   Записывает в SnapRequest.Position значение PositionToSnap
5546   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
5547   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
5549     Вызывает check(!SnapResults.IsEmpty())
5550     Объявляет — const FSceneSnapQueryResult& SnapResult = SnapResults.Last();
5553     Если (SnapResult.GetCoordinateSpace(SnapRequest) == EToolContextCoordinateSystem::Local)
5555       Объявляет — const FQuat Rotation = ActiveTransform.GetRotation();
5556       Записывает в InOutWorldDelta значение Rotation * SnapResult.Position
5558     Иначе
5558       Если (SnapResult.GetCoordinateSpace(SnapRequest) == EToolContextCoordinateSystem::Screen)
5560         Объявляет — const FQuat Rotation = FQuat(ScreenPlane.Rotation);
5561         Записывает в InOutWorldDelta значение Rotation * SnapResult.Position
5563       Иначе
5565         Записывает в InOutWorldDelta значение SnapResult.Position
```

<a id="sym-1033015"></a>

## UEditorTRSGizmo::SnapRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5571 · function

```
void UEditorTRSGizmo::SnapRotateDelta(FQuat & InOutWorldDelta,const EAxisList::Type InAxisList) const
```

AST · строки 5571–5595

```
5573 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
5574 Если (!GizmoManager)
5576   Завершает вызов без значения
5579 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
5581   Объявляет — FSceneSnapQueryRequest SnapRequest;
5582   Записывает в SnapRequest.RequestCoordinateSpace значение GetCurrentPartCoordinateSystem()
5583   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Rotation
5584   Записывает в SnapRequest.AxisList значение InAxisList
5585   Записывает в SnapRequest.DeltaRotation значение InOutWorldDelta
5587   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
5588   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
5590     Вызывает check(!SnapResults.IsEmpty())
5592     Записывает в InOutWorldDelta значение SnapResults.Last().DeltaRotation
```

<a id="sym-1033016"></a>

## UEditorTRSGizmo::SnapRotateAngleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5597 · function

```
void UEditorTRSGizmo::SnapRotateAngleDelta(double & InOutAngleDelta,const EAxisList::Type InAxisList) const
```

AST · строки 5597–5621

```
5599 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
5600 Если (!GizmoManager)
5602   Завершает вызов без значения
5605 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
5607   Объявляет — FSceneSnapQueryRequest SnapRequest;
5608   Записывает в SnapRequest.RequestCoordinateSpace значение GetCurrentPartCoordinateSystem()
5609   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::RotationAngle
5610   Записывает в SnapRequest.AxisList значение InAxisList
5611   Записывает в SnapRequest.RotationAngle значение InOutAngleDelta
5613   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
5614   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
5616     Вызывает check(!SnapResults.IsEmpty())
5618     Записывает в InOutAngleDelta значение SnapResults.Last().RotationAngle
```

<a id="sym-1033017"></a>

## UEditorTRSGizmo::SnapScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5623 · function

```
void UEditorTRSGizmo::SnapScaleDelta(FVector & InOutLocalScaleDelta,const EAxisList::Type InAxisList,const FRay & InRay) const
```

AST · строки 5623–5684

```
5625 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
5626 Если (!GizmoManager)
5628   Завершает вызов без значения
5631 Объявляет — IToolsContextQueriesAPI* QueriesAPI = GizmoManager->GetContextQueriesAPI();
5632 Если (!QueriesAPI)
5634   Завершает вызов без значения
5637 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
5639   Объявляет — FSceneSnapQueryRequest SnapRequest;
5642   Записывает в SnapRequest.RequestCoordinateSpace значение EToolContextCoordinateSystem::Local
5643   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Scale
5644   Записывает в SnapRequest.AxisList значение InAxisList
5645   Записывает в SnapRequest.Scale значение InOutLocalScaleDelta
5646   Записывает в SnapRequest.WorldRay значение InRay
5648   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
5649   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
5651     Вызывает check(!SnapResults.IsEmpty())
5653     Объявляет — FVector SnappedScale = SnapResults[0].Scale;
5664     Если (!GEditor->UsePercentageBasedScaling() && GetScaleType() == EGizmoTransformScaleType::PercentageBased && GEditor->GetScaleGridSize() > 1.0f)
5666       Объявляет — FVector AxisMultiplier = UE::Editor::GizmoMath::GetAxisMultiplier(GetInteractionAxisList());
5667       Цикл — for (int32 Index = 0; Index < 3; ++Index)
5669         Если (AxisMultiplier[Index] < 1.0)
5671           Переходит к следующей итерации — continue;
5674         Если (FMath::Abs(SnappedScale[Index]) > 1.0)
5676           Обновляет SnappedScale[Index] операцией -= с 1.0
5681     Записывает в InOutLocalScaleDelta значение SnappedScale
```

<a id="sym-1033018"></a>

## UEditorTRSGizmo::OnSelectionChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5686 · function

```
void UEditorTRSGizmo::OnSelectionChanged(const UTypedElementSelectionSet * InElementSelectionSet)
```

AST · строки 5686–5707

```
5688 Если (InElementSelectionSet)
5690   Записывает в SelectionSetWeak значение InElementSelectionSet
5693   Если (InElementSelectionSet->GetNumSelectedElements() == 0)
5695     Вызывает OnTerminateSingleClickAndDragSequence()
5699   Если (GizmoLocals::DoDebugDraw())
5701     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
5702     Вызывает DebugData.InteractionStart.SetLocation(InteractionPlanarStartPoint)
5703     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarStartPoint)
5704     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
```

<a id="sym-1033019"></a>

## UEditorTRSGizmo::GetActiveTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5709 · function

```
FTransform UEditorTRSGizmo::GetActiveTransform() const
```

AST · строки 5709–5718

```
5711 Если (ActiveTarget)
5713   Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetActiveTransformName)
5714   Возвращает ActiveTarget->GetTransform()
5717 Возвращает FTransform()
```

<a id="sym-1033020"></a>

## UEditorTRSGizmo::CacheCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5720 · function

```
void UEditorTRSGizmo::CacheCursorPosition()
```

AST · строки 5720–5730

```
5722 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
5724   Если (FViewport* const Viewport = EditorViewportClient->Viewport)
5726     Записывает в CachedCursorPosition.X значение Viewport->GetMouseX()
5727     Записывает в CachedCursorPosition.Y значение Viewport->GetMouseY()
```

<a id="sym-1033021"></a>

## UEditorTRSGizmo::RestoreCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5732 · function

```
void UEditorTRSGizmo::RestoreCursorPosition() const
```

AST · строки 5732–5741

```
5734 Если (const FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
5736   Если (FViewport* const Viewport = EditorViewportClient->Viewport)
5738     Вызывает Viewport->SetMouse(CachedCursorPosition.X, CachedCursorPosition.Y)
```

<a id="sym-1033022"></a>

## UEditorTRSGizmo::ApplySnappingUpdateDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5743 · function

```
void UEditorTRSGizmo::ApplySnappingUpdateDeltas(const FInputDeviceRay & DragPos)
```

AST · строки 5743–5818

```
5745 Выбор ветви — switch (CurrentMode)
5747   Ветка EGizmoTransformMode::Translate
5750     Объявляет — FVector RoundedDelta = CumulativeDragDelta;
5751     Вызывает SnapTranslate(RoundedDelta, GetInteractionAxisList(), DragPos.WorldRay)
5752     Вызывает ApplyTranslateDelta(RoundedDelta - CumulativeDragDelta)
5753     Записывает в CumulativeDragDelta значение FVector::ZeroVector
5755     Выходит из ближайшего цикла или switch — break;
5757   Ветка EGizmoTransformMode::Rotate
5759     Если (bCachedRotationSnap)
5761       Объявляет — FQuat SnappedCumulativeRotationDelta = CumulativeRotationDelta;
5762       Вызывает SnapRotateDelta(SnappedCumulativeRotationDelta, GetInteractionAxisList())
5765       Объявляет — const FQuat DeltaRotationToSnap = SnappedCumulativeRotationDelta * CumulativeRotationDelta.Inverse();
5766       Вызывает ApplyRotateDelta(DeltaRotationToSnap)
5769       Если (UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(GetInteractionAxisList()))
5771         Объявляет — const double CumulativeAngle = CumulativeRotationDelta.GetAngle();
5772         Объявляет — const double SnappedCumulativeAngle = SnappedCumulativeRotationDelta.GetAngle();
5773         Объявляет — double CorrectionAngle = SnappedCumulativeAngle - CumulativeAngle;
5775         Если (GetInteractionAxisList() == EAxisList::Screen)
5777           Если (InteractionCurrAngle - InteractionStartAngle < 0.0f)
5779             Обновляет CorrectionAngle операцией *= с -1.0f
5782           Обновляет InteractionCurrAngle операцией += с CorrectionAngle
5784         Иначе
5786           Если (InteractionDelta.X < 0.0f)
5788             Обновляет CorrectionAngle операцией *= с -1.0f
5791           Обновляет InteractionDelta.X операцией += с CorrectionAngle
5795       Записывает в CumulativeRotationDelta значение FQuat::Identity
5796       Записывает в CurrentRotation значение StartRotation = CurrentTransform.GetRotation()
5797       Записывает в InteractionArcBallStartPoint значение InteractionArcBallCurrPoint
5799     Иначе
5801       Записывает в CumulativeRotationDelta значение FQuat::Identity
5804     Выходит из ближайшего цикла или switch — break;
5806   Ветка EGizmoTransformMode::Scale
5809     Объявляет — FVector RoundedDelta = CumulativeDragDelta;
5810     Вызывает SnapScaleDelta(RoundedDelta, GetInteractionAxisList(), DragPos.WorldRay)
5811     Вызывает ApplyScaleDelta(RoundedDelta - CumulativeDragDelta)
5812     Записывает в CumulativeDragDelta значение FVector::ZeroVector
5814     Выходит из ближайшего цикла или switch — break;
5816   Ветка default
5816     Операция — ;
```

<a id="sym-1033023"></a>

## UEditorTRSGizmo::CacheSnappingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5820 · function

```
void UEditorTRSGizmo::CacheSnappingStates()
```

AST · строки 5820–5830

```
5822 Если (const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>())
5824   Записывает в bCachedTranslationSnap значение Settings->GridEnabled
5825   Записывает в bCachedRotationSnap значение Settings->RotGridEnabled
5826   Записывает в bCachedScaleSnap значение Settings->SnapScaleEnabled
5828   Записывает в bCachedSurfaceSnap значение Settings->SnapToSurface.bEnabled
```

<a id="sym-1033024"></a>

## UEditorTRSGizmo::HasCurrentTRSSnappingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5832 · function

```
bool UEditorTRSGizmo::HasCurrentTRSSnappingChanged() const
```

AST · строки 5832–5853

```
5834 Объявляет — bool bChanged = false;
5835 Если (const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>())
5837   Выбор ветви — switch (CurrentMode)
5839     Ветка EGizmoTransformMode::Translate
5840       Записывает в bChanged значение bCachedTranslationSnap != Settings->GridEnabled
5841       Выходит из ближайшего цикла или switch — break;
5842     Ветка EGizmoTransformMode::Rotate
5843       Записывает в bChanged значение bCachedRotationSnap != Settings->RotGridEnabled
5844       Выходит из ближайшего цикла или switch — break;
5845     Ветка EGizmoTransformMode::Scale
5846       Записывает в bChanged значение bCachedScaleSnap != Settings->SnapScaleEnabled
5847       Выходит из ближайшего цикла или switch — break;
5848     Ветка default
5848       Операция — ;
5852 Возвращает bChanged
```

<a id="sym-1033025"></a>

## UEditorTRSGizmo::HasSurfaceSnappingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5855 · function

```
bool UEditorTRSGizmo::HasSurfaceSnappingChanged() const
```

AST · строки 5855–5863

```
5857 Если (const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>())
5859   Возвращает bCachedSurfaceSnap != Settings->SnapToSurface.bEnabled
5862 Возвращает false
```

<a id="sym-1033026"></a>

## UEditorTRSGizmo::HandleSnappingChanges

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5866 · function

```
void UEditorTRSGizmo::HandleSnappingChanges(const FInputDeviceRay & DragPos)
```

AST · строки 5866–5882

```
5868 Если (HasCurrentTRSSnappingChanged())
5870   Вызывает CacheSnappingStates()
5871   Вызывает ApplySnappingUpdateDeltas(DragPos)
5874 Если (HasSurfaceSnappingChanged())
5876   Вызывает CacheSnappingStates()
5877   Вызывает ApplySurfaceSnappingUpdateDeltas(DragPos)
5880 Записывает в bTRSSnapDirty значение false
5881 Записывает в bSurfaceSnapDirty значение false
```

<a id="sym-1033027"></a>

## UEditorTRSGizmo::ApplySurfaceSnappingUpdateDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5884 · function

```
void UEditorTRSGizmo::ApplySurfaceSnappingUpdateDeltas(const FInputDeviceRay & DragPos)
```

AST · строки 5884–5916

```
5886 Объявляет — const bool bSurfaceSnapEnabled = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled;
5887 Если (bSurfaceSnapEnabled)
5889   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
5891 Иначе
5893   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
5895   Записывает в CurrentTransform значение GetActiveTransform()
5897   Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
5899   Если (CameraFollowsMovement() || bIndirectManipulation)
5901     Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
5903   Иначе
5905     Объявляет — FVector::FReal HitDepth;
5906     Если (GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth))
5908       Записывает в InteractionPlanarCurrPoint значение DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth
5912   Объявляет — FGizmoState State;
5913   Записывает в State.TransformMode значение EGizmoTransformMode::Translate
5914   Вызывает GetEditorViewportClient()->BeginTransform(State)
```

<a id="sym-1033028"></a>

## UEditorTRSGizmo::CanRender

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5918 · function

```
bool UEditorTRSGizmo::CanRender(IToolsContextRenderAPI * InRenderAPI) const
```

AST · строки 5918–5946

```
5920 Если (!InRenderAPI || !GizmoElementRoot || !CanInteract())
5922   Возвращает false
5925 Объявляет — const FSceneView* SceneView = InRenderAPI->GetSceneView();
5926 Если (!ensure(SceneView))
5928   Возвращает false
5931 Если (SceneView->IsPerspectiveProjection() && FMath::IsNearlyZero(FVector::DistSquared(CurrentTransform.GetTranslation(), SceneView->ViewLocation)))
5933   Возвращает false
5936 Объявляет — const FSceneViewFamily* SceneViewFamily = SceneView->Family;
5937 Если (!ensure(SceneViewFamily))
5939   Возвращает false
5943 Объявляет — const bool bEngineShowFlagsModeWidget = SceneViewFamily->EngineShowFlags.ModeWidgets;
5945 Возвращает bEngineShowFlagsModeWidget
```

<a id="sym-1033029"></a>

## UEditorTRSGizmo::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5948 · function

```
bool UEditorTRSGizmo::CanInteract(const EViewportContext InViewportContext) const
```

AST · строки 5948–5960

```
5950 Если (GizmoViewContext)
5953   Если (GizmoViewContext->IsPerspectiveProjection() && FMath::IsNearlyZero(FVector::DistSquared(CurrentTransform.GetTranslation(), GizmoViewContext->ViewLocation)))
5955     Возвращает false
5959 Возвращает Super::CanInteract(InViewportContext)
```

<a id="sym-1033030"></a>

## UEditorTRSGizmo::GetCurrentPartCoordinateSystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5962 · function

```
EToolContextCoordinateSystem UEditorTRSGizmo::GetCurrentPartCoordinateSystem() const
```

AST · строки 5962–5971

```
5965 Если (LastHitPart == ETransformGizmoPartIdentifier::TranslateScreenSpace)
5967   Возвращает EToolContextCoordinateSystem::Screen
5970 Возвращает GetCoordinateSystem()
```

<a id="sym-1033031"></a>

## UEditorTRSGizmo::OnClickDragTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 5973 · function

```
void UEditorTRSGizmo::OnClickDragTranslateAxis(const FInputDeviceRay & DragPos)
```

AST · строки 5973–6113

```
5975 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragTranslateAxisName)
5978 Если (bResetDragTranslate)
5980   Вызывает ResetDragTranslate(DragPos)
5981   Записывает в bResetDragTranslate значение false
5984 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
5985 Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::FromAxisList(GetInteractionAxisList()));
5988 Если (bIndirectManipulation || CameraFollowsMovement())
5990   Объявляет — const FVector2D PreviousScreenPos = InteractionScreenCurrPos;
5991   Объявляет — const FVector2D DragDir = DragPos.ScreenPosition - PreviousScreenPos;
5993   Объявляет — constexpr bool bUseDPIScaleForPixelToWorld = true;
5994   Объявляет — const float PixelToWorldRatio = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, CurrentTransform.GetLocation(), bUseDPIScaleForPixelToWorld);
5995   Объявляет — const double DeltaDistance = PixelToWorldRatio * FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
5998   Объявляет — using namespace UE::Editor::GizmoMath;
5999   Объявляет — const FVector PerAxisMultiplier = GetAxisMultiplier(GetInteractionAxisList()) * GetAxisCoordinateSystemMultiplier();
6001   Объявляет — FVector Delta = PerAxisMultiplier * DeltaDistance;
6002   Записывает в Delta значение CurrentRotation * Delta
6004   Объявляет — const FVector PreSnapDelta = Delta;
6005   Вызывает SnapTranslate(Delta, GetInteractionAxisList(), DragPos.WorldRay)
6007   Вызывает ApplyTranslateDelta(Delta)
6008   Обновляет CumulativeDragDelta операцией += с Delta
6010   Если (!Delta.IsNearlyZero())
6012     Если (GizmoLocals::CVarUseTranslationSnapRecalibration.GetValueOnAnyThread())
6014       Объявляет — const FVector DeltaDelta = Delta - PreSnapDelta;
6015       Если (DeltaDelta.IsNearlyZero())
6018         Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
6020       Иначе
6025         Объявляет — double Ratio = Delta.Length() / PreSnapDelta.Length();
6026         Обновляет InteractionScreenCurrPos операцией += с DragDir * Ratio
6029     Иначе
6031       Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
6035   Если (CameraFollowsMovement())
6037     Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
6039       Вызывает EditorViewportClient->TranslateViewportCamera(Delta)
6043 Иначе
6045   Объявляет — const FVector2D Bidirection2D = FVector2D(-InteractionScreenAxisDirection.Y, InteractionScreenAxisDirection.X).GetSafeNormal();
6046   Если (!Bidirection2D.IsNearlyZero())
6048     Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
6050     Объявляет — float DistanceToNearestPoint = 0.0f;
6051     Объявляет — FVector2D NearestPoint2D = NearestPointOnLine2D(InteractionScreenStartPos, InteractionScreenAxisDirection, DragPos.ScreenPosition, DistanceToNearestPoint);
6053     Объявляет — const FVector AxisOrigin = StartTransform.GetLocation();
6054     Объявляет — const FVector AxisDirection = GetWorldAxis(LocalAxisDirection);
6056     Объявляет — const FRay3d RayFromScreenPoint = ScreenPointToWorldRay(NearestPoint2D, GizmoViewContext);
6057     Объявляет — FVector NearestPointOnAxis = FVector::ZeroVector;
6058     Объявляет — FVector UnusedNearestPointOnRay = FVector::ZeroVector;
6059     Объявляет — float DistanceAlongAxis = 0.0f;
6060     Объявляет — float DistanceAlongRay = 0.0f;
6061     Вызывает GizmoMath::NearestPointOnLineToRay( AxisOrigin, AxisDirection, RayFromScreenPoint.Origin, RayFromScreenPoint.Direction, NearestPointOnAxis, DistanceAlongAxis, UnusedNearestPointOnRay, DistanceAlongRay)
6068     Если (FMath::IsNearlyZero(DistanceAlongRay))
6070       Завершает вызов без значения
6075     Объявляет — FVector Delta = AxisDirection * (DistanceAlongAxis - InteractionAxisCurrParam);
6077     Вызывает SnapTranslate(Delta, GetInteractionAxisList(), DragPos.WorldRay)
6078     Вызывает ApplyTranslateDelta(Delta)
6079     Обновляет CumulativeDragDelta операцией += с Delta
6081     Если (!Delta.IsNearlyZero())
6083       Если (GizmoLocals::CVarUseTranslationSnapRecalibration.GetValueOnAnyThread())
6090         Обновляет InteractionAxisCurrParam операцией += с Delta.Dot(AxisDirection)
6092       Иначе
6094         Записывает в InteractionAxisCurrParam значение DistanceAlongAxis
6098     Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
6099     Обновляет InteractionPlanarCurrPoint операцией += с Delta
6102     Если (GizmoLocals::DoDebugDraw())
6104       Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarCurrPoint)
6109 Если (TranslateGroupElement)
6111   Вызывает UpdateTranslateDelta()
```

<a id="sym-1033032"></a>

## UEditorTRSGizmo::OnClickReleaseTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6115 · function

```
void UEditorTRSGizmo::OnClickReleaseTranslateAxis(const FInputDeviceRay & InReleasePos)
```

AST · строки 6115–6133

```
6117 Если (TranslateGroupElement)
6120   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6123     Вызывает DebugData.LastHitDeltaParts.Reset()
6124     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6126   Иначе
6128     Вызывает TranslateGroupElement->EndDelta()
6132 Записывает в bInInteraction значение false
```

<a id="sym-1033033"></a>

## UEditorTRSGizmo::OnClickPressTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6135 · function

```
void UEditorTRSGizmo::OnClickPressTranslatePlanar(const FInputDeviceRay & PressPos)
```

AST · строки 6135–6152

```
6137 Если (CameraFollowsMovement() || bIndirectManipulation)
6139   Вызывает InitializeScreenSpaceTranslate(PressPos)
6141 Иначе
6143   Вызывает OnClickPressPlanar(PressPos)
6146 Если (TranslateGroupElement)
6148   Вызывает BeginTranslateDelta()
6151 Записывает в CumulativeDragDelta значение FVector::ZeroVector
```

<a id="sym-1033034"></a>

## UEditorTRSGizmo::OnClickDragTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6154 · function

```
void UEditorTRSGizmo::OnClickDragTranslatePlanar(const FInputDeviceRay & DragPos)
```

AST · строки 6154–6235

```
6156 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragTranslatePlanarName)
6159 Если (bResetDragTranslate)
6161   Вызывает ResetDragTranslate(DragPos)
6162   Записывает в bResetDragTranslate значение false
6165 Объявляет — const FVector CurrentLocation = CurrentTransform.GetLocation();
6166 Объявляет — FRay Ray = DragPos.WorldRay;
6168 Если (bIndirectManipulation || CameraFollowsMovement())
6171   Записывает в InteractionPlanarCurrPoint значение CurrentLocation
6172   Записывает в InteractionPlanarOrigin значение CurrentLocation
6174   Объявляет — const FVector2D CurrentPixels = GizmoViewContext->WorldToPixel(CurrentLocation);
6175   Объявляет — const FVector2D DragDelta = DragPos.ScreenPosition - InteractionScreenCurrPos;
6177   Записывает в Ray значение GizmoViewContext->PixelToScreenRay(CurrentPixels + DragDelta, false)
6180 Объявляет — TOptional<FVector> ComputedDelta;
6182 Объявляет — FVector::FReal HitDepth;
6183 Если (GetRayParamIntersectionWithPlane(Ray, InteractionPlanarOrigin, InteractionPlanarNormal, HitDepth))
6185   Объявляет — const FVector HitPoint = Ray.Origin + Ray.Direction * HitDepth;
6186   Записывает в ComputedDelta значение ComputePlanarTranslateDelta(InteractionPlanarCurrPoint, HitPoint)
6188 Иначе
6191   Объявляет — const float PixelScale = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, CurrentLocation, true);
6192   Объявляет — const FVector2D DragDelta = DragPos.ScreenPosition - InteractionScreenCurrPos;
6193   Объявляет — const FVector CameraDelta = GizmoViewContext->GetViewRight() * DragDelta.X * PixelScale + GizmoViewContext->GetViewUp() * DragDelta.Y * PixelScale;
6194   Объявляет — const FVector NewLocation = FVector::PointPlaneProject(CurrentLocation + CameraDelta, CurrentLocation, InteractionPlanarNormal);
6195   Записывает в ComputedDelta значение NewLocation - CurrentLocation
6198 Если (ComputedDelta.IsSet())
6200   Объявляет — FVector Delta = ComputedDelta.GetValue();
6202   Вызывает SnapTranslate(Delta, GetInteractionAxisList(), Ray)
6203   Вызывает ApplyTranslateDelta(Delta)
6204   Обновляет CumulativeDragDelta операцией += с Delta
6207   Записывает в CurrentTransform значение GetActiveTransform()
6209   Если (CameraFollowsMovement())
6211     Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
6213       Вызывает EditorViewportClient->TranslateViewportCamera(Delta)
6217   Обновляет InteractionPlanarCurrPoint операцией += с Delta
6220   Если (GizmoLocals::DoDebugDraw())
6222     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarCurrPoint)
6225   Если (!Delta.IsNearlyZero())
6227     Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
6231 Если (TranslateGroupElement)
6233   Вызывает UpdateTranslateDelta()
```

<a id="sym-1033035"></a>

## UEditorTRSGizmo::OnClickReleaseTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6237 · function

```
void UEditorTRSGizmo::OnClickReleaseTranslatePlanar(const FInputDeviceRay & InReleasePos)
```

AST · строки 6237–6255

```
6239 Если (TranslateGroupElement)
6242   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6245     Вызывает DebugData.LastHitDeltaParts.Reset()
6246     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6248   Иначе
6250     Вызывает TranslateGroupElement->EndDelta()
6254 Записывает в bInInteraction значение false
```

<a id="sym-1033036"></a>

## UEditorTRSGizmo::OnClickPressScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6257 · function

```
void UEditorTRSGizmo::OnClickPressScreenSpaceTranslate(const FInputDeviceRay & PressPos)
```

AST · строки 6257–6282

```
6259 Вызывает check(GizmoViewContext)
6261 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
6262 Записывает в InteractionPlanarNormal значение -GizmoViewContext->GetViewDirection()
6263 Записывает в InteractionPlanarAxisX значение GizmoViewContext->GetViewUp()
6264 Записывает в InteractionPlanarAxisY значение GizmoViewContext->GetViewRight()
6265 Вызывает SetInteractionAxisList(EAxisList::Screen)
6267 Если (TranslateGroupElement)
6269   Вызывает BeginTranslateDelta()
6272 Если (CameraFollowsMovement() || bIndirectManipulation)
6274   Вызывает InitializeScreenSpaceTranslate(PressPos)
6276 Иначе
6278   Вызывает OnClickPressPlanar(PressPos)
6281 Записывает в CumulativeDragDelta значение FVector::ZeroVector
```

<a id="sym-1033037"></a>

## UEditorTRSGizmo::OnClickDragScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6284 · function

```
void UEditorTRSGizmo::OnClickDragScreenSpaceTranslate(const FInputDeviceRay & DragPos)
```

AST · строки 6284–6294

```
6286 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragTranslateUniformName)
6288 Вызывает OnClickDragTranslatePlanar(DragPos)
6290 Если (TranslateGroupElement)
6292   Вызывает UpdateTranslateDelta()
```

<a id="sym-1033038"></a>

## UEditorTRSGizmo::OnClickReleaseScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6296 · function

```
void UEditorTRSGizmo::OnClickReleaseScreenSpaceTranslate(const FInputDeviceRay & InReleasePos)
```

AST · строки 6296–6315

```
6298 Если (TranslateGroupElement)
6301   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6304     Вызывает DebugData.LastHitDeltaParts.Reset()
6305     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6307   Иначе
6309     Вызывает TranslateGroupElement->EndDelta()
6313 Записывает в bIndirectManipulation значение false
6314 Записывает в bInInteraction значение false
```

<a id="sym-1033039"></a>

## UEditorTRSGizmo::OnClickPressRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6317 · function

```
void UEditorTRSGizmo::OnClickPressRotateAxis(const FInputDeviceRay & InPressPos)
```

AST · строки 6317–6398

```
6319 Объявляет — const EAxis::Type Axis = GetAxisForPart(LastHitPart);
6320 Если (!ensure(Axis != EAxis::None))
6322   Записывает в bTrySwitchingToNormalPull значение false
6323   Записывает в bInInteraction значение false
6324   Завершает вызов без значения
6327 Записывает в DebugData.bDebugRotate значение true
6329 Объявляет — UGizmoElementRotateAxis* Element = RotateAxisSetElement->GetAxisElement(Axis);
6330 Если (!Element)
6332   Завершает вызов без значения
6338 Вызывает InitializeInteractionPlanes(Element->MakePlane(CurrentTransform, GizmoViewContext, GetCoordinateSystem(), GetRotationContext(), EAxisList::All))
6340 Вызывает InitializeScreenInteraction(InPressPos)
6343 Если (DefaultRotateMode == EAxisRotateMode::ScreenArc)
6345   Вызывает InitializeInteractionPlane(EAxisList::Screen)
6349 Записывает в ViewToAlignedSign значение UE::Math::TIntVector3<int8>(1)
6350 Вызывает InitializeInteractionSign()
6353 Записывает в InteractionScreenAxisDirection значение GetScreenRotateAxisDir(InPressPos)
6354 Вызывает SetInteractionAxisList(EAxisList::FromAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem()))
6355 Записывает в ClockwiseCorrectionSignForAxis значение UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis(Axis)
6356 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
6357 Записывает в InteractionDelta значение FVector::ZeroVector
6358 Записывает в AlignedInteractionAngleOffset значение InteractionStartAngle = InteractionCurrAngle = 0.0
6359 Вызывает SetRotateMode(EAxisRotateMode::Pull)
6362 Объявляет — const bool bRotatePull = bIndirectManipulation || DefaultRotateMode == EAxisRotateMode::Pull;
6363 Объявляет — const bool bCanRotateArc = OnClickPressRotateArc(InPressPos, AlignedInteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY, Axis);
6364 Если (!bRotatePull)
6366   Если (bCanRotateArc)
6368     Вызывает SetRotateMode(DefaultRotateMode)
6372 Если (GizmoLocals::DoDebugDraw())
6374   Вызывает UE::Editor::GizmoMath::ComputePointOnCircleFromScreen( GizmoViewContext, InteractionScreenStartPos, 1.0f, AlignedInteractionPlane, DebugData.PointOnCircleDirection)
6381   Обновляет DebugData.PointOnCircleDirection операцией -= с AlignedInteractionPlane.Origin
6382   Вызывает DebugData.PointOnCircleDirection.Normalize()
6386 Вызывает BeginRotateAxisDelta(Element)
6388 Записывает в bTrySwitchingToNormalPull значение bIndirectManipulation && RotateMode == EAxisRotateMode::Pull
6390 Записывает в bInInteraction значение true
6392 Если (IsRotationPrecisionMode())
6394   Записывает в bRotationPrecisionModeDirty значение true
6397 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033040"></a>

## UEditorTRSGizmo::OnClickPressScaleXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6400 · function

```
void UEditorTRSGizmo::OnClickPressScaleXAxis(const FInputDeviceRay & PressPos)
```

AST · строки 6400–6406

```
6402 Вызывает SetInteractionAxisList(EAxisList::X)
6403 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
6404 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::XAxisVector)
6405 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033041"></a>

## UEditorTRSGizmo::OnClickPressScaleYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6408 · function

```
void UEditorTRSGizmo::OnClickPressScaleYAxis(const FInputDeviceRay & PressPos)
```

AST · строки 6408–6414

```
6410 Вызывает SetInteractionAxisList(EAxisList::Y)
6411 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
6412 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::YAxisVector)
6413 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033042"></a>

## UEditorTRSGizmo::OnClickPressScaleZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6416 · function

```
void UEditorTRSGizmo::OnClickPressScaleZAxis(const FInputDeviceRay & PressPos)
```

AST · строки 6416–6423

```
6418 Вызывает SetInteractionAxisList(EAxisList::Z)
6419 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
6420 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::ZAxisVector)
6422 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033043"></a>

## UEditorTRSGizmo::OnClickPressScaleXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6425 · function

```
void UEditorTRSGizmo::OnClickPressScaleXYPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 6425–6429

```
6427 Вызывает SetInteractionAxisList(EAxisList::XY)
6428 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033044"></a>

## UEditorTRSGizmo::OnClickPressScaleYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6431 · function

```
void UEditorTRSGizmo::OnClickPressScaleYZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 6431–6435

```
6433 Вызывает SetInteractionAxisList(EAxisList::YZ)
6434 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033045"></a>

## UEditorTRSGizmo::OnClickPressScaleXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6437 · function

```
void UEditorTRSGizmo::OnClickPressScaleXZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 6437–6441

```
6439 Вызывает SetInteractionAxisList(EAxisList::XZ)
6440 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033046"></a>

## UEditorTRSGizmo::OnClickPressScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6443 · function

```
void UEditorTRSGizmo::OnClickPressScalePlanar(const FInputDeviceRay & PressPos)
```

Передаёт управление OnClickPressScale с аргументами PressPos. Сам вызов записан как отдельная инструкция.

AST · строки 6443–6446

```
6445 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033047"></a>

## UEditorTRSGizmo::OnClickPressScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6448 · function

```
void UEditorTRSGizmo::OnClickPressScale(const FInputDeviceRay & PressPos)
```

AST · строки 6448–6606

```
6450 Если (!ensure(ScaleGroupElement))
6452   Завершает вызов без значения
6455 Объявляет — constexpr bool bLogScale = UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogScale;
6457 Записывает в bInInteraction значение true
6458 Объявляет — constexpr bool bUseScreenSpaceScaling = UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bUseScreenspaceScaling;
6460 Объявляет — FVector2D ScreenAxisDirection = FVector2D::ZeroVector;
6461 Объявляет — FVector AxisDirection = FVector::ZeroVector;
6463 Объявляет — const bool bEnableX = static_cast<uint8>(GetInteractionAxisList()) & static_cast<uint8>(EAxisList::X);
6464 Объявляет — const bool bEnableY = static_cast<uint8>(GetInteractionAxisList()) & static_cast<uint8>(EAxisList::Y);
6465 Объявляет — const bool bEnableZ = static_cast<uint8>(GetInteractionAxisList()) & static_cast<uint8>(EAxisList::Z);
6466 Объявляет — const bool bEnableAll = bEnableX && bEnableY && bEnableZ;
6468 Если (bEnableAll)
6470   Записывает в ScreenAxisDirection значение Interaction.ScaleInteraction.Direction * FVector2D(1, - 1)
6471   Записывает в AxisDirection значение FVector::UpVector
6473 Иначе
6475   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
6476   Если (GetInteractionAxisList() & EAxisList::X)
6478     Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::X);
6480     Обновляет ScreenAxisDirection операцией += с GetScreenProjectedAxis(GizmoViewContext, LocalAxisDirection, CurrentTransform)
6481     Обновляет AxisDirection операцией += с GetWorldAxis(LocalAxisDirection)
6484   Если (GetInteractionAxisList() & EAxisList::Y)
6486     Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::Y);
6488     Обновляет ScreenAxisDirection операцией += с GetScreenProjectedAxis(GizmoViewContext, LocalAxisDirection, CurrentTransform)
6489     Обновляет AxisDirection операцией += с GetWorldAxis(LocalAxisDirection)
6492   Если (GetInteractionAxisList() & EAxisList::Z)
6494     Объявляет — const FVector LocalAxisDirection = GetAxisVector(EAxis::Z);
6496     Обновляет ScreenAxisDirection операцией += с GetScreenProjectedAxis(GizmoViewContext, LocalAxisDirection, CurrentTransform)
6497     Обновляет AxisDirection операцией += с GetWorldAxis(LocalAxisDirection)
6501 Записывает в InteractionScreenAxisDirection значение ScreenAxisDirection.GetSafeNormal()
6502 Записывает в InteractionScreenStartPos значение InteractionScreenEndPos = InteractionScreenCurrPos = PressPos.ScreenPosition
6504 Записывает в InteractionAxisDirection значение AxisDirection.GetSafeNormal()
6506 Записывает в InteractionDelta значение FVector::ZeroVector
6507 Записывает в InteractionBidirection значение FVector::ZeroVector
6508 Записывает в InteractionReferencePointOffsetDistance значение 0.0
6509 Записывает в InteractionStartSign значение 1.0
6511 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
6512 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
6516 Объявляет — UE::Geometry::FFrame3d Plane = ScaleGroupElement->MakePlane(CurrentTransform, GizmoViewContext, GetCoordinateSystem(), GetInteractionAxisList());
6517 Если (IsAxisSingular(GetInteractionAxisList()))
6519   Записывает в Plane значение ModifyPlaneForView(Plane, GizmoViewContext, NormalToRemove)
6522 Вызывает InitializeInteractionPlanes(Plane)
6526 Записывает в InteractionScreenObjectPos2D значение GizmoViewContext->WorldToPixel(InteractionPlanarOrigin)
6529 Если (Interaction.ScaleInteraction.DistanceType == EGizmoElementScaleDistanceType::Directional)
6531   Объявляет — const FVector2D Bidirection2D = FVector2D(-InteractionScreenAxisDirection.Y, InteractionScreenAxisDirection.X).GetSafeNormal();
6532   Записывает в InteractionBidirection2D значение Bidirection2D
6534   Объявляет — const FVector2D BidirectionPoint2D = InteractionScreenObjectPos2D + Bidirection2D * 100.0f;
6536   Записывает в DebugData.Test2 значение BidirectionPoint2D
6539   Объявляет — FVector BidirectionPoint = TransformGizmoLocals::ScreenPointToWorldPoint(BidirectionPoint2D, GizmoViewContext);
6541   Объявляет — FInputDeviceRay BidirectionIntersectionRay = PressPos;
6542   Записывает в BidirectionIntersectionRay.WorldRay.Direction значение (BidirectionPoint - BidirectionIntersectionRay.WorldRay.Origin).GetSafeNormal()
6544   Объявляет — FVector::FReal HitDepth;
6545   Если (GetRayParamIntersectionWithInteractionPlane(BidirectionIntersectionRay, HitDepth))
6547     Объявляет — const FVector HitPoint = BidirectionIntersectionRay.WorldRay.Origin + BidirectionIntersectionRay.WorldRay.Direction * HitDepth;
6548     Записывает в InteractionBidirection значение (HitPoint - InteractionPlanarOrigin).GetSafeNormal()
6553 Записывает в InteractionDeltaDivisor значение Style.ScaleStyle.AxisStyle.AxisOffsetFromCenter + Style.ScaleStyle.AxisStyle.AxisLength * Style.GetModifiedAxisSizeMultiplier() * GetSizeCoefficient()
6555 Объявляет — FVector::FReal HitDepth;
6556 Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
6558   Объявляет — const FVector HitPoint = PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth;
6559   Записывает в InteractionPlanarStartPoint значение InteractionPlanarCurrPoint = HitPoint
6560   Записывает в InteractionPlanarStartPoint2D значение GizmoViewContext->WorldToPixel(InteractionPlanarStartPoint)
6562   Если (Interaction.ScaleInteraction.DistanceSource == EGizmoElementScaleDistanceSource::FromStart)
6565     Записывает в InteractionPlanarStartDistance значение InteractionPlanarCurrDistance = 0.0
6566     Записывает в InteractionReferencePointOffsetDistance значение -InteractionDeltaDivisor
6568   Иначе
6572     Если (TransformGizmoLocals::bUseScreenspaceScaling)
6574       Записывает в InteractionPlanarStartDistance значение InteractionPlanarCurrDistance = FMath::Max( UE_DOUBLE_KINDA_SMALL_NUMBER, FVector2D::Distance(PressPos.ScreenPosition, InteractionScreenObjectPos2D))
6578     Иначе
6580       Записывает в InteractionPlanarStartDistance значение InteractionPlanarCurrDistance = FMath::Max( UE_DOUBLE_KINDA_SMALL_NUMBER, FVector::Distance(InteractionPlanarStartPoint, InteractionPlanarOrigin))
6585     Записывает в InteractionReferencePointOffsetDistance значение InteractionPlanarStartDistance - InteractionDeltaDivisor
6588   Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "[%lli] BeginCapture: Offset: %.1f", GFrameCounter, InteractionReferencePointOffsetDistance)
6589   Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "[%lli] BeginCapture: StartRadius: %.1f | DeltaDivisor: %.1f", GFrameCounter, InteractionPlanarStartDistance, InteractionDeltaDivisor)
6593 Если (Interaction.ScaleInteraction.DistanceSource == EGizmoElementScaleDistanceSource::FromStart)
6595   Если (bEnableAll && bUseScreenSpaceScaling)
6597     Записывает в InteractionStartSign значение 1.0
6601 Вызывает BeginScaleDelta()
6603 Вызывает SetModeLastHitPart(EGizmoTransformMode::Scale, LastHitPart)
6605 Записывает в CumulativeDragDelta значение FVector::ZeroVector
```

<a id="sym-1033048"></a>

## UEditorTRSGizmo::OnClickDragScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6608 · function

```
void UEditorTRSGizmo::OnClickDragScale(const FInputDeviceRay & DragPos)
```

AST · строки 6608–6772

```
6610 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
6611 Вызывает Profiler->BeginScoped(TransformGizmoLocals::DragScaleAxisName)
6613 Объявляет — constexpr bool bLogScale = TransformGizmoLocals::bLogScale;
6615 Объявляет — FVector2D ScreenDelta = DragPos.ScreenPosition - InteractionScreenCurrPos;
6617 Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
6618 Обновляет InteractionScreenEndPos операцией += с ScreenDelta
6621 Объявляет — FVector DistanceReferencePoint = Interaction.ScaleInteraction.DistanceSource == EGizmoElementScaleDistanceSource::FromStart ? InteractionPlanarStartPoint : InteractionPlanarOrigin;
6626 Объявляет — FVector2D DistanceReferencePoint2D = Interaction.ScaleInteraction.DistanceSource == EGizmoElementScaleDistanceSource::FromStart ? InteractionScreenStartPos : InteractionScreenObjectPos2D;
6631 Объявляет — FVector2D DirectionAxis2D = !bIndirectManipulation ? InteractionScreenAxisDirection : Interaction.ScaleInteraction.Direction * FVector2D(1, -1);
6636 Объявляет — double DistanceToReferencePoint = 0.0;
6637 Объявляет — double DistanceToReferencePoint2D = 0.0;
6638 Объявляет — FVector DirectionToOrigin = FVector::ZeroVector;
6641 Объявляет — const double OffsetScreenStartDistance = InteractionPlanarStartDistance - InteractionReferencePointOffsetDistance;
6642 Объявляет — double OffsetScreenCurrDistance = InteractionPlanarCurrDistance - InteractionReferencePointOffsetDistance;
6645 Объявляет — FVector CursorPlaneHitPos = FVector::ZeroVector;
6646 Объявляет — FVector::FReal HitDepth;
6647 Объявляет — const bool bHitPlane = GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth);
6648 Если (bHitPlane)
6650   Записывает в CursorPlaneHitPos значение DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth
6651   Записывает в InteractionPlanarCurrPoint значение CursorPlaneHitPos
6654 Если (Interaction.ScaleInteraction.DistanceType == EGizmoElementScaleDistanceType::Directional)
6656   Объявляет — const FVector2D Bidirection2D = FVector2D(-InteractionScreenAxisDirection.Y, InteractionScreenAxisDirection.X).GetSafeNormal();
6657   Если (!Bidirection2D.IsNearlyZero())
6659     Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals;
6661     Объявляет — float DistanceToNearestPoint = 0.0f;
6662     Объявляет — FVector2D NearestPoint2D = NearestPointOnLine2D(DistanceReferencePoint2D, Bidirection2D, InteractionScreenCurrPos, DistanceToNearestPoint);
6665     Записывает в DistanceToReferencePoint значение FVector::DotProduct(InteractionAxisDirection, (CursorPlaneHitPos - DistanceReferencePoint))
6666     Записывает в DistanceToReferencePoint2D значение FVector2D::DotProduct(DirectionAxis2D, (DragPos.ScreenPosition - DistanceReferencePoint2D))
6668     Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "DistanceToRef2D: %.1f | DistanceToRef: %.1f", DistanceToReferencePoint2D, DistanceToReferencePoint)
6671     Если (GizmoLocals::DoDebugDraw())
6673       Записывает в DebugData.Test2 значение NearestPoint2D
6676     Объявляет — FVector NearestPoint = ScreenPointToWorldPoint(NearestPoint2D, GizmoViewContext);
6678     Объявляет — FInputDeviceRay BidirectionIntersectionRay = DragPos;
6679     Записывает в BidirectionIntersectionRay.WorldRay.Direction значение (NearestPoint - BidirectionIntersectionRay.WorldRay.Origin).GetSafeNormal()
6681     Если (bHitPlane && GetRayParamIntersectionWithInteractionPlane(BidirectionIntersectionRay, HitDepth))
6683       Записывает в DistanceReferencePoint значение NearestPoint
6687 Иначе
6687   Если (Interaction.ScaleInteraction.DistanceType == EGizmoElementScaleDistanceType::Linear)
6690     Записывает в DistanceToReferencePoint значение FVector::Distance(CursorPlaneHitPos, InteractionPlanarOrigin)
6691     Записывает в DistanceToReferencePoint2D значение FVector2D::Distance(GizmoViewContext->WorldToPixel(CursorPlaneHitPos), InteractionScreenObjectPos2D)
6694 Записывает в DirectionToOrigin значение (DistanceReferencePoint - InteractionPlanarCurrPoint).GetSafeNormal()
6696 Записывает в InteractionPlanarCurrDistance значение DistanceToReferencePoint2D
6697 Записывает в OffsetScreenCurrDistance значение InteractionPlanarCurrDistance - InteractionReferencePointOffsetDistance
6700 Если (GizmoLocals::DoDebugDraw())
6702   Записывает в DebugData.ReferencePoint значение DistanceReferencePoint
6705 Объявляет — FVector ScaleDelta = FVector::ZeroVector;
6706 Объявляет — FVector AxisMultiplier = UE::Editor::GizmoMath::GetAxisMultiplier(GetInteractionAxisList());
6708 Объявляет — double ScaleSign = InteractionStartSign;
6710 Объявляет — double RadialDeltaFromStart = 0.0;
6711 Если (!FMath::IsNearlyZero(OffsetScreenStartDistance))
6713   Записывает в RadialDeltaFromStart значение (OffsetScreenCurrDistance / OffsetScreenStartDistance) - ScaleSign
6714   Обновляет RadialDeltaFromStart операцией *= с ScaleSign
6717 Записывает в ScaleDelta значение RadialDeltaFromStart * AxisMultiplier
6718 Объявляет — FVector PreSnapScaleDelta = ScaleDelta;
6720 Вызывает SnapScaleDelta(ScaleDelta, GetInteractionAxisList())
6722 Объявляет — const FVector PreviousAppliedDeltaScale = InteractionDelta;
6723 Записывает в InteractionDelta значение ScaleDelta
6725 Вызывает ModifyScaleDeltaForScaleType(GetScaleType(), PreviousAppliedDeltaScale, ScaleDelta)
6727 Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "PreSnapDelta: %ls | Delta: %ls", *PreSnapScaleDelta.ToString(), *ScaleDelta.ToString())
6731 Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "ScaleSign: %.3f | StartR: %.3f | CurrentR: %.3f | R: %.3f | InteractionD: %ls | Divisor: %.3f | ScaleD: %ls", ScaleSign, OffsetScreenStartDistance, OffsetScreenCurrDistance, RadialDeltaFromStart, *InteractionDelta.ToString(), InteractionDeltaDivisor, *ScaleDelta.ToString())
6741 Если (ScaleDelta.X != 0.0 || ScaleDelta.Y != 0.0 || ScaleDelta.Z != 0.0)
6743   Объявляет — FVector PreDeltaScale = GetActiveTransform().GetScale3D();
6745   Вызывает ApplyScaleDelta(ScaleDelta)
6747   Обновляет CumulativeDragDelta операцией += с ScaleDelta
6749   Объявляет — FVector PostDeltaScale = GetActiveTransform().GetScale3D();
6751   Если (FMath::IsNearlyEqual((PreDeltaScale - PostDeltaScale).SquaredLength(), 0.0))
6755     Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "Non standard scaling detected. Sent (%ls), got %ls vs %ls", *ScaleDelta.ToCompactString(), *PreDeltaScale.ToCompactString(), *PostDeltaScale.ToCompactString())
6756     Записывает в bDetectedNonStandardScaling значение true
6759   Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "[%lli] UpdateCapture: ScaleDelta: %ls | Pre: %ls | Post: %ls", GFrameCounter, *ScaleDelta.ToString(), *PreDeltaScale.ToString(), *PostDeltaScale.ToString())
6762 Вызывает UpdateScaleDelta()
6764 Вызывает UE_CLOGF(bLogScale, LogEditorTRSGizmo, Verbose, "[%lli] UpdateCapture: ScreenToWorldDistanceMultiplier: %.1f", GFrameCounter, DistanceToReferencePoint)
6767 Если (GizmoLocals::DoDebugDraw())
6769   Вызывает DebugData.InteractionCurrent.SetLocation(CursorPlaneHitPos)
6770   Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
```

<a id="sym-1033049"></a>

## UEditorTRSGizmo::OnClickReleaseScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6774 · function

```
void UEditorTRSGizmo::OnClickReleaseScaleAxis(const FInputDeviceRay & ReleasePos)
```

AST · строки 6774–6794

```
6776 Вызывает UpdateAllScaleAxis()
6778 Записывает в bInInteraction значение false
6780 Если (ScaleGroupElement)
6783   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6786     Вызывает DebugData.LastHitDeltaParts.Reset()
6787     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6789   Иначе
6791     Вызывает ScaleGroupElement->EndDelta()
```

<a id="sym-1033050"></a>

## UEditorTRSGizmo::OnClickReleaseScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6796 · function

```
void UEditorTRSGizmo::OnClickReleaseScalePlanar(const FInputDeviceRay & ReleasePos)
```

AST · строки 6796–6816

```
6798 Вызывает UpdateAllScaleAxis()
6800 Записывает в bInInteraction значение false
6802 Если (ScaleGroupElement)
6805   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6808     Вызывает DebugData.LastHitDeltaParts.Reset()
6809     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6811   Иначе
6813     Вызывает ScaleGroupElement->EndDelta()
```

<a id="sym-1033051"></a>

## UEditorTRSGizmo::OnClickReleaseScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6818 · function

```
void UEditorTRSGizmo::OnClickReleaseScaleXYZ(const FInputDeviceRay & ReleasePos)
```

AST · строки 6818–6838

```
6820 Вызывает UpdateAllScaleAxis()
6822 Записывает в bInInteraction значение false
6824 Если (ScaleGroupElement)
6827   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
6830     Вызывает DebugData.LastHitDeltaParts.Reset()
6831     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
6833   Иначе
6835     Вызывает ScaleGroupElement->EndDelta()
```

<a id="sym-1033052"></a>

## UEditorTRSGizmo::ComputeScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6840 · function

```
FVector UEditorTRSGizmo::ComputeScaleDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,FVector2D & OutScreenDelta)
```

AST · строки 6840–6857

```
6842 Объявляет — const FVector2D DragDir = InEndPos - InStartPos;
6843 Объявляет — const double ScaleDelta = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
6845 Объявляет — const FVector Scale( (GetInteractionAxisList() & EAxisList::X) ? ScaleDelta : 0.0f, (GetInteractionAxisList() & EAxisList::Y) ? ScaleDelta : 0.0f, (GetInteractionAxisList() & EAxisList::Z) ? ScaleDelta : 0.0f);
6850 Объявляет — const FVector::FReal ScaleMax = Scale.GetMax();
6851 Объявляет — const FVector::FReal ScaleMin = Scale.GetMin();
6852 Объявляет — const FVector::FReal ScaleApplied = (ScaleMax > -ScaleMin) ? ScaleMax : ScaleMin;
6854 Записывает в OutScreenDelta значение InteractionScreenAxisDirection * ScaleApplied
6856 Возвращает Scale
```

<a id="sym-1033053"></a>

## UEditorTRSGizmo::ModifyScaleDeltaForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6859 · function

```
void UEditorTRSGizmo::ModifyScaleDeltaForScaleType(const EGizmoTransformScaleType InScaleType,const FVector & InPreviousDelta,FVector & InOutScaleDelta)
```

AST · строки 6859–6943

```
6861 Вызывает check(ActiveTarget)
6863 Объявляет — const FVector& StartObjectScale = StartTransform.GetScale3D();
6864 Объявляет — const FVector& CurrentObjectScale = CurrentTransform.GetScale3D();
6869 Объявляет — const bool bScaleInfoAvailable = !bDetectedNonStandardScaling && !(StartObjectScale.IsZero() && CurrentObjectScale.IsZero());
6873 Объявляет — const bool bIsGlobalPercentageBasedScale = GEditor->UsePercentageBasedScaling();
6876 Объявляет — const bool bStartsFromZeroedAxis = FMath::IsNearlyZero(StartObjectScale.X) || FMath::IsNearlyZero(StartObjectScale.Y) ||FMath::IsNearlyZero(StartObjectScale.Z);
6878 Объявляет — const bool bIsPercentageBasedScale = InScaleType == EGizmoTransformScaleType::PercentageBased && bScaleInfoAvailable && !bStartsFromZeroedAxis;
6880 Объявляет — float AdjustedScaleMultiplier = 1.0f;
6881 Если (bIsPercentageBasedScale && bIsGlobalPercentageBasedScale)
6883   Записывает в AdjustedScaleMultiplier значение 100.0f
6886 Если (bIsPercentageBasedScale && !bIsGlobalPercentageBasedScale)
6888   Объявляет — const FVector& DeltaFromStart = InteractionDelta;
6891   Объявляет — const FVector TargetScale = StartObjectScale * (FVector::OneVector + DeltaFromStart);
6893   Записывает в InOutScaleDelta значение TargetScale - CurrentObjectScale
6895   Вызывает UE_CLOGF( UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogScale, LogEditorTRSGizmo, Verbose, "DeltaFromStart: %ls | StartObjScale: %ls | CurrentObjScale: %ls | TargetScale: %ls | ThisDelta: %ls", *DeltaFromStart.ToCompactString(), *StartObjectScale.ToCompactString(), *CurrentObjectScale.ToCompactString(), *TargetScale.ToCompactString(), *InOutScaleDelta.ToCompactString())
6905 Иначе
6905   Если (bIsPercentageBasedScale)
6907     Записывает в InOutScaleDelta значение (FVector::OneVector + InOutScaleDelta) / (FVector::OneVector + InPreviousDelta)
6908     Обновляет InOutScaleDelta операцией -= с FVector::OneVector
6911   Иначе
6914     Объявляет — FVector ScaleSignModifier = FVector::OneVector;
6916     Объявляет — const FVector OriginalScale = StartTransform.GetScale3D();
6917     Объявляет — const FVector OriginalScaleSign = OriginalScale.GetSignVector();
6919     Объявляет — int8 UniformSign = 1;
6920     Объявляет — bool bIsUniformSign = UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::GetEffectiveSignForAxisList(GetInteractionAxisList(), OriginalScaleSign, UniformSign);
6924     Объявляет — constexpr bool bApplyDirectionalScale = true;
6925     Если (bApplyDirectionalScale)
6927       Если (bIsUniformSign)
6929         Обновляет ScaleSignModifier операцией *= с UniformSign
6931       Иначе
6933         Записывает в ScaleSignModifier значение OriginalScaleSign
6937     Обновляет InOutScaleDelta операцией -= с InPreviousDelta
6938     Обновляет InOutScaleDelta операцией *= с Interaction.ScaleInteraction.Multiplier
6939     Обновляет InOutScaleDelta операцией *= с ScaleSignModifier
6942 Обновляет InOutScaleDelta операцией *= с AdjustedScaleMultiplier
```

<a id="sym-1033054"></a>

## UEditorTRSGizmo::NudgeSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 6945 · function

```
void UEditorTRSGizmo::NudgeSelection(const FKey & InCurrentNudgeKey)
```

AST · строки 6945–7009

```
6947 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
6949 Если (InCurrentNudgeKey == EKeys::AnyKey)
6951   Завершает вызов без значения
6954 Если (FEditorViewportClient* const ViewportClient = GetEditorViewportClient())
6956   Объявляет — EAxisList::Type AxesToHighlight = EAxisList::None;
6958   Если (CurrentMode == EGizmoTransformMode::Translate)
6960     Вызывает SetInteractionAxisList(EAxisList::All)
6961     Объявляет — const TNudgeDelta<FVector> TranslationNudge = GetTranslationNudge();
6962     Вызывает ApplyTranslateDelta(TranslationNudge.Delta)
6965     Если (CurrentMode == EGizmoTransformMode::Translate && bCameraFollowsMovement)
6967       Вызывает ViewportClient->TranslateViewportCamera(TranslationNudge.Delta)
6970     Записывает в AxesToHighlight значение TranslationNudge.Axis
6972   Иначе
6972     Если (CurrentMode == EGizmoTransformMode::Rotate)
6974       Вызывает SetInteractionAxisList(EAxisList::All)
6975       Объявляет — const TNudgeDelta<FQuat> RotationNudge = GetRotationNudge();
6976       Вызывает ApplyRotateDelta(RotationNudge.Delta)
6978       Записывает в AxesToHighlight значение RotationNudge.Axis
6980     Иначе
6980       Если (CurrentMode == EGizmoTransformMode::Scale)
6982         Объявляет — const TNudgeDelta<FVector> ScaleNudge = GetScaleNudge();
6983         Вызывает SetInteractionAxisList(ScaleNudge.Axis)
6984         Вызывает ApplyScaleDelta(ScaleNudge.Delta)
6986         Записывает в AxesToHighlight значение ScaleNudge.Axis
6989   Вызывает SetInteractionAxisList(EAxisList::None)
6990   Записывает в CurrentTransform значение GetActiveTransform()
6991   Вызывает ViewportClient->Invalidate()
6993   Если (AxesToHighlight != EAxisList::None)
6995     Объявляет — const ETransformGizmoPartIdentifier PartToHighlight = GetPartForAxisList(AxesToHighlight);
6996     Объявляет — const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart();
6998     Вызывает ResetSelectedStates(CurrentMode)
6999     Вызывает SetModeLastHitPart(CurrentMode, PartToHighlight)
7000     Вызывает UpdateInteractingState(false, ModeLastHitPart)
7002     Если (PartToHighlight != ETransformGizmoPartIdentifier::Default)
7004       Вызывает UpdateInteractingState(true, PartToHighlight, true)
7005       Вызывает UpdateSelectedState(true, PartToHighlight, true)
```

<a id="sym-1033055"></a>

## UEditorTRSGizmo::GetTranslationNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7011 · function

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FVector> UEditorTRSGizmo::GetTranslationNudge() const
```

AST · строки 7011–7040

```
7013 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
7015 Если (!ActiveTarget)
7017   Возвращает { FVector::ZeroVector, EAxisList::None }
7020 Объявляет — const FTransform TargetTransform = ActiveTarget->GetTransform();
7022 Объявляет — const FKey& CurrentNudgeKey = NudgeData.GetCurrentKey();
7024 Объявляет — TNudgeDelta<FVector> TranslateNudge;
7025 Если (GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.bScreenSpaceNudge)
7027   Записывает в TranslateNudge значение GetScreenSpaceNudgeTransformAxis(GizmoViewContext, TargetTransform, GetNudgeDirection(CurrentNudgeKey), CurrentNudgeKey)
7029 Иначе
7031   Записывает в TranslateNudge значение GetAbsoluteNudgeTransformAxis(GetNudgeDirection(CurrentNudgeKey), CurrentNudgeKey)
7034 Записывает в TranslateNudge.Delta значение TargetTransform.GetRotation().RotateVector(TranslateNudge.Delta)
7037 Обновляет TranslateNudge.Delta операцией *= с GEditor->GetGridSize()
7039 Возвращает TranslateNudge
```

<a id="sym-1033056"></a>

## UEditorTRSGizmo::GetRotationNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7042 · function

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FQuat> UEditorTRSGizmo::GetRotationNudge() const
```

AST · строки 7042–7103

```
7044 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
7046 Объявляет — TNudgeDelta<FVector> VectorRotationNudge;
7048 Объявляет — const FKey CurrentNudgeKey = NudgeData.GetCurrentKey();
7049 Объявляет — const ENudgeDirection NudgeDirection = GetNudgeDirection(CurrentNudgeKey);
7050 Объявляет — const FTransform ActiveTransform = GetActiveTransform();
7051 Объявляет — const EToolContextCoordinateSystem CoordinateSystem = GetCoordinateSystem();
7055 Объявляет — const TArray<float>& RotGridSizes = GEditor->GetCurrentRotationGridArray();
7056 Объявляет — const int32 CurrentRotGridSize = GetDefault<ULevelEditorViewportSettings>()->CurrentRotGridSize;
7057 Объявляет — float RotationAmount = 0.0001f;
7058 Если (RotGridSizes.IsValidIndex(CurrentRotGridSize))
7060   Записывает в RotationAmount значение RotGridSizes[CurrentRotGridSize]
7063 Если (GetRotationContext().bUseExplicitRotator)
7066   Объявляет — FRotator ExplicitRotator = FRotator::ZeroRotator;
7067   Объявляет — const float VerticalAxisMultiplier = CurrentNudgeKey == EKeys::Down ? -1.0f : CurrentNudgeKey == EKeys::Up ? 1.0f : 0.0f;
7069   Если (NudgeDirection == Vertical)
7071     Записывает в VectorRotationNudge.Axis значение EAxisList::Y
7072     Записывает в ExplicitRotator.Pitch значение RotationAmount * VerticalAxisMultiplier
7074   Иначе
7074     Если (NudgeDirection == Secondary)
7076       Записывает в VectorRotationNudge.Axis значение EAxisList::Z
7077       Записывает в ExplicitRotator.Yaw значение RotationAmount * VerticalAxisMultiplier
7079     Иначе
7079       Если (NudgeDirection == Horizontal)
7081         Записывает в VectorRotationNudge.Axis значение EAxisList::X
7082         Объявляет — const float HorizontalAxisMultiplier = CurrentNudgeKey == EKeys::Right ? 1.0f : CurrentNudgeKey == EKeys::Left ? -1.0f : 0.0f;
7083         Записывает в ExplicitRotator.Roll значение RotationAmount * HorizontalAxisMultiplier
7086   Возвращает { ExplicitRotator.Quaternion(), VectorRotationNudge.Axis }
7090 Если (CoordinateSystem < EToolContextCoordinateSystem::Screen)
7092   Записывает в VectorRotationNudge значение GetAbsoluteNudgeTransformAxis(NudgeDirection, CurrentNudgeKey)
7093   Обновляет VectorRotationNudge.Delta операцией *= с -1.0f
7094   Обновляет VectorRotationNudge.Delta.Z операцией *= с -1.0f
7096   Если (CoordinateSystem == EToolContextCoordinateSystem::Local)
7098     Записывает в VectorRotationNudge.Delta значение ActiveTransform.GetRotation().RotateVector(VectorRotationNudge.Delta)
7102 Возвращает { FQuat(VectorRotationNudge.Delta, FMath::DegreesToRadians(RotationAmount)), VectorRotationNudge.Axis }
```

<a id="sym-1033057"></a>

## UEditorTRSGizmo::GetScaleNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7105 · function

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FVector> UEditorTRSGizmo::GetScaleNudge() const
```

AST · строки 7105–7131

```
7107 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
7109 Если (!ActiveTarget)
7111   Возвращает { FVector::ZeroVector, EAxisList::None }
7114 Объявляет — TNudgeDelta<FVector> ScaleNudge;
7116 Объявляет — const FKey& CurrentNudgeKey = NudgeData.GetCurrentKey();
7118 Если (GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.bScreenSpaceNudge)
7120   Записывает в ScaleNudge значение GetScreenSpaceNudgeTransformAxis(GizmoViewContext, ActiveTarget->GetTransform(), GetNudgeDirection(CurrentNudgeKey), CurrentNudgeKey)
7122 Иначе
7124   Записывает в ScaleNudge значение GetAbsoluteNudgeTransformAxis(GetNudgeDirection(CurrentNudgeKey), CurrentNudgeKey)
7128 Обновляет ScaleNudge.Delta операцией *= с GEditor->GetScaleGridSize()
7130 Возвращает ScaleNudge
```

<a id="sym-1033058"></a>

## UEditorTRSGizmo::GetNudgeDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7133 · function

```
UEditorTRSGizmo::ENudgeDirection UEditorTRSGizmo::GetNudgeDirection(const FKey & InCurrentNudgeKey) const
```

AST · строки 7133–7145

```
7135 Если (InCurrentNudgeKey == EKeys::Left || InCurrentNudgeKey == EKeys::Right)
7137   Возвращает ENudgeDirection::Horizontal
7139 Иначе
7139   Если (InCurrentNudgeKey == EKeys::Up || InCurrentNudgeKey == EKeys::Down)
7141     Возвращает bCtrlKeyDown ? ENudgeDirection::Secondary : ENudgeDirection::Vertical
7144 Возвращает ENudgeDirection::None
```

<a id="sym-1033059"></a>

## UEditorTRSGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7147 · function

```
void UEditorTRSGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

AST · строки 7147–7163

```
7149 Вызывает check(ActiveTarget)
7151 Если (UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget))
7153   Вызывает EditorTransformProxy->InputScaleDelta(InScaleDelta, GetInteractionAxisList())
7157   Записывает в CurrentTransform значение EditorTransformProxy->GetTransform()
7159 Иначе
7161   Вызывает UTransformGizmo::ApplyScaleDelta(InScaleDelta)
```

<a id="sym-1033060"></a>

## UEditorTRSGizmo::OnClickPressRotateArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7165 · function

```
bool UEditorTRSGizmo::OnClickPressRotateArc(const FInputDeviceRay & InPressPos,const FVector & InPlaneNormal,const FVector & InPlaneAxis1,const FVector & InPlaneAxis2,const EAxis::Type InAxis)
```

AST · строки 7165–7251

```
7170 Объявляет — using namespace UE::Editor::GizmoMath;
7172 Объявляет — constexpr bool bLogRotation = UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::bLogRotation;
7174 Объявляет — const FRay& Ray = InPressPos.WorldRay;
7177 Объявляет — const FVector WorldOrigin = CurrentTransform.GetLocation();
7178 Объявляет — const FVector ViewDirection = GizmoViewContext->IsPerspectiveProjection() ? (WorldOrigin - GizmoViewContext->ViewLocation).GetSafeNormal() : GizmoViewContext->GetViewDirection();
7182 Объявляет — constexpr double DotThreshold = 0.2;
7183 Объявляет — const bool bAxisPerpendicularToView = FMath::Abs(FVector::DotProduct(InPlaneNormal, ViewDirection)) < DotThreshold;
7184 Объявляет — const bool bRayPerpendicularToAxis = FMath::IsNearlyZero(FVector::DotProduct(InPlaneNormal, Ray.Direction));
7187 Объявляет — const bool bCanProjectOnPlane = !bAxisPerpendicularToView && !bRayPerpendicularToAxis;
7189 Объявляет — FVector HitPoint = FVector::ZeroVector;
7190 Объявляет — double HitAngle = 0.0;
7192 Объявляет — const bool bDidProject = ComputeAngleInPlaneFromScreen(GizmoViewContext, InPressPos.ScreenPosition, InteractionPlane, HitPoint, HitAngle);
7193 Если (bDidProject)
7195   Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint = HitPoint
7196   Записывает в InteractionCurrAngle значение InteractionStartAngle = HitAngle
7198   Записывает в AlignedInteractionAngleOffset значение 0.0
7201   Если (GizmoLocals::DoDebugDraw())
7203     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
7204     Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
7205     Записывает в DebugData.InteractionAngleStart значение InteractionStartAngle
7206     Записывает в DebugData.InteractionAngleCurrent значение InteractionCurrAngle
7207     Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionStart.GetLocation())
7208     Записывает в DebugData.InteractionPlaneNormal значение InPlaneNormal
7209     Записывает в DebugData.Test значение HitPoint
7214 Если (DefaultRotateMode != EAxisRotateMode::Arc)
7218   Если (ComputeAngleInPlaneFromScreen(GizmoViewContext, InPressPos.ScreenPosition, AlignedInteractionPlane, HitPoint, HitAngle))
7220     Записывает в AlignedInteractionAngleOffset значение InteractionStartAngle - HitAngle
7225 Вызывает UE_CLOGF(bLogRotation, LogEditorTRSGizmo, Verbose, "[%lli] StartAngle: %.1f | AlignedStartAngle: %.1f | Delta: %.1f", GFrameCounter, FMath::RadiansToDegrees(InteractionStartAngle), FMath::RadiansToDegrees(HitAngle), FMath::RadiansToDegrees(AlignedInteractionAngleOffset))
7231 Объявляет — const FVector2D HitCoord = GizmoMath::ComputeCoordinatesInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY);
7234 Записывает в InteractionPlanarCurrPoint2D значение InteractionPlanarStartPoint2D = HitCoord
7235 Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint = HitPoint
7236 Записывает в InteractionCurrAngle значение InteractionStartAngle
7237 Записывает в bInInteraction значение true
7240 Если (GizmoLocals::DoDebugDraw())
7242   Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
7243   Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
7244   Записывает в DebugData.InteractionAngleStart значение InteractionStartAngle
7245   Записывает в DebugData.InteractionAngleCurrent значение InteractionCurrAngle
7246   Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionStart.GetLocation())
7247   Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
7250 Возвращает bCanProjectOnPlane
```

<a id="sym-1033061"></a>

## UEditorTRSGizmo::ComputeAxisRotateDeltaAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7253 · function

```
double UEditorTRSGizmo::ComputeAxisRotateDeltaAngle(const FVector2D & InStartPos,const FInputDeviceRay & InDragPos)
```

AST · строки 7253–7274

```
7255 Объявляет — FVector2D DragDir = InDragPos.ScreenPosition - InStartPos;
7257 Если (bTrySwitchingToNormalPull)
7259   Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
7260   Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
7261   Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
7263     Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
7264     Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
7265     Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
7267   Записывает в bTrySwitchingToNormalPull значение false
7270 Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
7271 Обновляет DragDir операцией -= с DragDirToRemove
7273 Возвращает FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir) * Interaction.RotateInteraction.PullMultiplier
```

<a id="sym-1033062"></a>

## UEditorTRSGizmo::OnClickDragRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7276 · function

```
void UEditorTRSGizmo::OnClickDragRotateAxis(const FInputDeviceRay & InDragPos)
```

AST · строки 7276–7296

```
7278 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragRotateAxisName)
7280 Объявляет — UGizmoElementRotateAxis* Element = RotateAxisSetElement->GetAxisElement(EAxis::FromAxisList(GetInteractionAxisList()));
7282 Вызывает OnClickDragRotateAxisInternal( InDragPos, Element, [this](const double& InDeltaAngle, const double& InAngleSign, const FVector2d&, const FVector2d&) { const double DeltaAngle = InDeltaAngle * InAngleSign; const FQuat Delta = ComputeAxisRotateDelta(FMath::RadiansToDegrees(DeltaAngle)); return Delta; }, [this](const double& InDeltaAngle, const double& InAngleSign) { return FQuat(AlignedInteractionPlanarNormal, InDeltaAngle * InAngleSign); })
```

<a id="sym-1033063"></a>

## UEditorTRSGizmo::OnClickDragRotateAxis::__anon539ebcbb2d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7286 · function

```
UEditorTRSGizmo::OnClickDragRotateAxis::__anon539ebcbb2d02(const double& InDeltaAngle, const double& InAngleSign, const FVector2d&, const FVector2d&)
```

Лямбда AST · строки 7286–7291

```
7285 Захват лямбды — [this]
7287 Объявляет — const double DeltaAngle = InDeltaAngle * InAngleSign;
7288 Объявляет — const FQuat Delta = ComputeAxisRotateDelta(FMath::RadiansToDegrees(DeltaAngle));
7290 Возвращает Delta
```

<a id="sym-1033064"></a>

## UEditorTRSGizmo::OnClickDragRotateAxis::__anon539ebcbb2e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7293 · function

```
UEditorTRSGizmo::OnClickDragRotateAxis::__anon539ebcbb2e02(const double& InDeltaAngle, const double& InAngleSign)
```

Лямбда AST · строки 7293–7295

```
7292 Захват лямбды — [this]
7294 Возвращает FQuat(AlignedInteractionPlanarNormal, InDeltaAngle * InAngleSign)
```

<a id="sym-1033065"></a>

## UEditorTRSGizmo::OnClickReleaseRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7298 · function

```
void UEditorTRSGizmo::OnClickReleaseRotateAxis(const FInputDeviceRay & InReleasePos)
```

AST · строки 7298–7343

```
7303 Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
7306   Вызывает DebugData.LastHitDeltaParts.Reset()
7309 Объявляет — auto EndRotateAxisDelta = [&](UGizmoElementRotateAxis* InElement) { if (InElement) { // Update Debug if (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta) { DebugData.LastHitDeltaParts.Emplace(LastHitPart); } else { InElement->EndDelta(); } } };
7326 Если (bGimbalRotationMode)
7328   Вызывает EndRotateAxisDelta(RotateXGimbalElement2)
7329   Вызывает EndRotateAxisDelta(RotateYGimbalElement2)
7330   Вызывает EndRotateAxisDelta(RotateZGimbalElement2)
7332 Иначе
7334   Вызывает EndRotateAxisDelta(RotateAxisSetElement->GetAxisElement(EAxis::X))
7335   Вызывает EndRotateAxisDelta(RotateAxisSetElement->GetAxisElement(EAxis::Y))
7336   Вызывает EndRotateAxisDelta(RotateAxisSetElement->GetAxisElement(EAxis::Z))
7340 Записывает в bInInteraction значение false
7341 Записывает в DebugData.bDebugRotate значение false
7342 Записывает в bTrySwitchingToNormalPull значение false
```

<a id="sym-1033066"></a>

## UEditorTRSGizmo::OnClickReleaseRotateAxis::__anon539ebcbb2f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7310 · function

```
UEditorTRSGizmo::OnClickReleaseRotateAxis::__anon539ebcbb2f02(UGizmoElementRotateAxis* InElement)
```

Лямбда AST · строки 7310–7324

```
7309 Захват лямбды — [&]
7311 Если (InElement)
7314   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
7317     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
7319   Иначе
7321     Вызывает InElement->EndDelta()
```

<a id="sym-1033067"></a>

## UEditorTRSGizmo::OnClickPressGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7345 · function

```
void UEditorTRSGizmo::OnClickPressGimbalRotateAxis(const FInputDeviceRay & InPressPos)
```

AST · строки 7345–7415

```
7347 Объявляет — const int32 RotateID = GetRotateAxisIndexForPart(LastHitPart);
7348 Если (!ensure(RotateID != INDEX_NONE))
7350   Записывает в bTrySwitchingToNormalPull значение false
7351   Записывает в bInInteraction значение false
7352   Завершает вызов без значения
7355 Объявляет — const EAxis::Type Axis = GetAxisForIndex(RotateID);
7357 Записывает в DebugData.bDebugRotate значение true
7359 Объявляет — UGizmoElementRotateAxis* Element = RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(Axis);
7360 Если (!Element)
7362   Завершает вызов без значения
7368 Объявляет — const UE::Geometry::FFrame3d Plane = Element->MakePlane(CurrentTransform, GizmoViewContext, GetCoordinateSystem(), GetRotationContext());
7369 Вызывает InitializeInteractionPlanes(Plane)
7372 Если (DefaultRotateMode == EAxisRotateMode::ScreenArc)
7374   Вызывает InitializeInteractionPlane(EAxisList::Screen)
7378 Записывает в ViewToAlignedSign значение UE::Math::TIntVector3<int8>(1)
7379 Вызывает InitializeInteractionSign()
7382 Записывает в InteractionScreenAxisDirection значение GetScreenGimbalRotateAxisDir(InPressPos)
7383 Записывает в InteractionAxisDirection значение GetGimbalRotationAxis(RotateID)
7384 Вызывает SetInteractionAxisList(EAxisList::FromAxis(Axis, AxisDisplayInfo::GetAxisDisplayCoordinateSystem()))
7385 Записывает в ClockwiseCorrectionSignForAxis значение UE::Editor::InteractiveToolsFramework::Internal::GetClockwiseAngleSignForAxis(Axis)
7386 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
7387 Записывает в InteractionDelta значение FVector::ZeroVector
7388 Записывает в AlignedInteractionAngleOffset значение InteractionStartAngle = InteractionCurrAngle = 0.0
7389 Вызывает SetRotateMode(EAxisRotateMode::Pull)
7392 Объявляет — const bool bRotatePull = bIndirectManipulation || DefaultRotateMode == EAxisRotateMode::Pull;
7395 Объявляет — const bool bCanRotateArc = OnClickPressRotateArc(InPressPos, AlignedInteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY, Axis);
7396 Если (!bRotatePull)
7398   Если (bCanRotateArc)
7401     Вызывает SetRotateMode(DefaultRotateMode)
7406 Если (Element)
7408   Вызывает BeginRotateAxisDelta(Element)
7411 Записывает в bTrySwitchingToNormalPull значение bIndirectManipulation && RotateMode == EAxisRotateMode::Pull
7413 Записывает в bInInteraction значение true
7414 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033068"></a>

## UEditorTRSGizmo::OnClickDragGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7417 · function

```
void UEditorTRSGizmo::OnClickDragGimbalRotateAxis(const FInputDeviceRay & InDragPos)
```

AST · строки 7417–7448

```
7419 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragGimbalRotateAxisName)
7421 Объявляет — UGizmoElementRotateAxis* Element = RotateGimbalElement->GetAxisElement<UGizmoElementRotateAxis>(EAxis::FromAxisList(GetInteractionAxisList()));
7423 Вызывает OnClickDragRotateAxisInternal( InDragPos, Element, [this](const double&, const double& InAngleSign, const FVector2d& InScreenPosStart, const FVector2d& InScreenPosEnd) { return ComputeGimbalRotateDelta(InScreenPosStart, InScreenPosEnd, InAngleSign); }, [this](const double& InDeltaAngle, const double& InAngleSign) { const double DeltaAngle = FMath::RadiansToDegrees(InDeltaAngle) * InAngleSign; const EAxisList::Type InteractedAxisList = GetInteractionAxisList(); // @todo: we can clean this and it's friends up a bit
			const FVector DeltaRot = FVector(
				InteractedAxisList == EAxisList::X || InteractedAxisList == EAxisList::Forward ? DeltaAngle : 0.0,
				InteractedAxisList == EAxisList::Y || InteractedAxisList == EAxisList::Left ? DeltaAngle : 0.0,
				InteractedAxisList == EAxisList::Z || InteractedAxisList == EAxisList::Up ? DeltaAngle : 0.0);

			// @note: Using UE handyness false here because we've already accounted for it with ClockwiseCorrectionSignForAxis constexpr bool bUseUEHandyness = false; const FQuat Delta = AnimationCore::QuatFromEuler(DeltaRot * UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier(), GetRotationContext().RotationOrder, bUseUEHandyness); return Delta; })
```

<a id="sym-1033069"></a>

## UEditorTRSGizmo::OnClickDragGimbalRotateAxis::__anon539ebcbb3002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7427 · function

```
UEditorTRSGizmo::OnClickDragGimbalRotateAxis::__anon539ebcbb3002(const double&, const double& InAngleSign, const FVector2d& InScreenPosStart, const FVector2d& InScreenPosEnd)
```

Лямбда AST · строки 7427–7429

```
7426 Захват лямбды — [this]
7428 Возвращает ComputeGimbalRotateDelta(InScreenPosStart, InScreenPosEnd, InAngleSign)
```

<a id="sym-1033070"></a>

## UEditorTRSGizmo::OnClickDragGimbalRotateAxis::__anon539ebcbb3102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7431 · function

```
UEditorTRSGizmo::OnClickDragGimbalRotateAxis::__anon539ebcbb3102(const double& InDeltaAngle, const double& InAngleSign)
```

Лямбда AST · строки 7431–7447

```
7430 Захват лямбды — [this]
7432 Объявляет — const double DeltaAngle = FMath::RadiansToDegrees(InDeltaAngle) * InAngleSign;
7434 Объявляет — const EAxisList::Type InteractedAxisList = GetInteractionAxisList();
7437 Объявляет — const FVector DeltaRot = FVector( InteractedAxisList == EAxisList::X || InteractedAxisList == EAxisList::Forward ? DeltaAngle : 0.0, InteractedAxisList == EAxisList::Y || InteractedAxisList == EAxisList::Left ? DeltaAngle : 0.0, InteractedAxisList == EAxisList::Z || InteractedAxisList == EAxisList::Up ? DeltaAngle : 0.0);
7443 Объявляет — constexpr bool bUseUEHandyness = false;
7444 Объявляет — const FQuat Delta = AnimationCore::QuatFromEuler(DeltaRot * UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier(), GetRotationContext().RotationOrder, bUseUEHandyness);
7446 Возвращает Delta
```

<a id="sym-1033071"></a>

## UEditorTRSGizmo::ComputeGimbalRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7450 · function

```
FQuat UEditorTRSGizmo::ComputeGimbalRotateDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,const double InAngleSign)
```

AST · строки 7450–7482

```
7452 Объявляет — FVector2D DragDir = InEndPos - InStartPos;
7454 Если (bTrySwitchingToNormalPull)
7456   Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
7457   Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
7458   Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
7460     Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
7461     Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
7462     Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
7464   Записывает в bTrySwitchingToNormalPull значение false
7467 Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
7468 Обновляет DragDir операцией -= с DragDirToRemove
7470 Объявляет — const EAxisList::Type InteractedAxisList = GetInteractionAxisList();
7472 Объявляет — const double Delta = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir) * Interaction.RotateInteraction.PullMultiplier * InAngleSign;
7473 Объявляет — const FVector DeltaRot = FVector( InteractedAxisList == EAxisList::X || InteractedAxisList == EAxisList::Forward ? Delta : 0.0, InteractedAxisList == EAxisList::Y || InteractedAxisList == EAxisList::Left ? Delta : 0.0, InteractedAxisList == EAxisList::Z || InteractedAxisList == EAxisList::Up ? Delta : 0.0);
7480 Объявляет — constexpr bool bUseUEHandyness = false;
7481 Возвращает AnimationCore::QuatFromEuler(DeltaRot * UE::Editor::GizmoMath::GetAxisCoordinateSystemMultiplier() * -1, GetRotationContext().RotationOrder, bUseUEHandyness)
```

<a id="sym-1033072"></a>

## UEditorTRSGizmo::GetGimbalRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7484 · function

```
FVector UEditorTRSGizmo::GetGimbalRotationAxis(const int32 InAxis) const
```

AST · строки 7484–7500

```
7486 Объявляет — FVector Result = UTransformGizmo::GetGimbalRotationAxis(InAxis);
7488 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && InAxis == 1)
7490   Обновляет Result операцией *= с -1.0f
7494 Если (InAxis == 2)
7496   Обновляет Result операцией *= с -1.0f
7499 Возвращает Result
```

<a id="sym-1033073"></a>

## UEditorTRSGizmo::GetScreenGimbalRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7502 · function

```
FVector2D UEditorTRSGizmo::GetScreenGimbalRotateAxisDir(const FInputDeviceRay & InPressPos)
```

AST · строки 7502–7521

```
7504 Если (Interaction.RotateInteraction.Direction.IsSet())
7508   Объявляет — const FVector2D Direction = (Interaction.RotateInteraction.Direction.GetValue() * FVector2D(1, -1)).GetSafeNormal();
7509   Записывает в NormalProjectionToRemove значение FVector2D::ZeroVector
7510   Возвращает Direction
7513 Объявляет — FVector WorldAxis = FVector::ZeroVector;
7514 Если (GetRotateAxisVectorForPart(LastHitPart, WorldAxis))
7517   Обновляет WorldAxis операцией *= с ViewToAlignedSign.X
7520 Возвращает GetWorldToScreenRotateAxisDir(InPressPos, WorldAxis)
```

<a id="sym-1033074"></a>

## UEditorTRSGizmo::GetScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7523 · function

```
FVector2D UEditorTRSGizmo::GetScreenRotateAxisDir(const FInputDeviceRay & InPressPos)
```

AST · строки 7523–7542

```
7525 Если (Interaction.RotateInteraction.Direction.IsSet())
7527   Объявляет — FVector2D Direction = (Interaction.RotateInteraction.Direction.GetValue() * FVector2D(1, -1) * ViewToAlignedSign.X).GetSafeNormal();
7528   Записывает в NormalProjectionToRemove значение FVector2D::ZeroVector
7529   Возвращает Direction
7533 Объявляет — FVector WorldAxis = FVector::ZeroVector;
7534 Если (GetRotateAxisVectorForPart(LastHitPart, WorldAxis))
7537   Обновляет WorldAxis операцией *= с ViewToAlignedSign.X
7541 Возвращает GetWorldToScreenRotateAxisDir(InPressPos, WorldAxis)
```

<a id="sym-1033075"></a>

## UEditorTRSGizmo::OnClickPressScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7544 · function

```
void UEditorTRSGizmo::OnClickPressScreenSpaceRotate(const FInputDeviceRay & InPressPos)
```

AST · строки 7544–7637

```
7546 Вызывает check(GizmoViewContext)
7548 Вызывает SetInteractionAxisList(EAxisList::Screen)
7551 Если (const UGizmoElementRotateAxis* Element = RotateScreenSpaceElement2)
7554   Вызывает InitializeInteractionPlanes(Element->MakePlane(CurrentTransform, GizmoViewContext, GetCoordinateSystem(), GetRotationContext(), EAxisList::All))
7556   Вызывает InitializeScreenInteraction(InPressPos)
7559   Если (DefaultRotateMode == EAxisRotateMode::ScreenArc)
7561     Вызывает InitializeInteractionPlane(EAxisList::Screen)
7565 Записывает в bTrySwitchingToNormalPull значение false
7566 Записывает в bInInteraction значение false
7567 Записывает в DebugData.bDebugRotate значение false
7568 Записывает в ViewToAlignedSign значение UE::Math::TIntVector3<int8>(1)
7569 Записывает в ClockwiseCorrectionSignForAxis значение 1
7570 Записывает в AlignedInteractionAngleOffset значение 0.0
7571 Вызывает SetRotateMode(EAxisRotateMode::Pull)
7574 Объявляет — const bool bRotatePull = bIndirectManipulation || DefaultRotateMode == EAxisRotateMode::Pull;
7575 Если (!bRotatePull)
7577   Вызывает SetRotateMode(DefaultRotateMode)
7581 Объявляет — FVector HitPoint = FVector::ZeroVector;
7582 Объявляет — double HitAngle = 0.0;
7583 Если (UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen(GizmoViewContext, InPressPos.ScreenPosition, InteractionPlane, HitPoint, HitAngle))
7585   Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint = HitPoint
7586   Записывает в InteractionCurrAngle значение InteractionStartAngle = HitAngle
7589 Если (bIndirectManipulation)
7591   Записывает в InteractionScreenAxisDirection значение GetScreenRotateAxisDir(InPressPos)
7592   Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
7593   Записывает в bTrySwitchingToNormalPull значение true
7594   Записывает в DebugData.bDebugRotate значение true
7598 Если (GizmoLocals::DoDebugDraw())
7600   Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
7601   Записывает в DebugData.InteractionAngleStart значение InteractionStartAngle
7602   Записывает в DebugData.InteractionAngleCurrent значение InteractionCurrAngle
7603   Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
7604   Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
7607 Если (RotateScreenSpaceElement2)
7610   Объявляет — const double AngleForDelta = InteractionCurrAngle * -1;
7612   Объявляет — UGizmoElementRotateAxis::FDeltaParameters DeltaParameters;
7613   Записывает в DeltaParameters.bIsIndirectManipulation значение bIndirectManipulation
7614   Записывает в DeltaParameters.Transform значение CurrentTransform
7615   Записывает в DeltaParameters.RotationContext значение GetRotationContext()
7616   Записывает в DeltaParameters.Angle значение AngleForDelta
7617   Записывает в DeltaParameters.DisplaySign значение -1
7618   Записывает в DeltaParameters.PlaneNormal значение InteractionPlanarNormal
7619   Записывает в DeltaParameters.CoordinateSystem значение GetCoordinateSystem()
7620   Записывает в DeltaParameters.CursorLocation значение InteractionPlanarStartPoint
7621   Записывает в DeltaParameters.CursorLocation2D значение InteractionPlanarStartPoint2D
7622   Записывает в DeltaParameters.RotateMode значение RotateMode
7624   Вызывает RotateScreenSpaceElement2->BeginDelta(DeltaParameters)
7627 Записывает в bInInteraction значение true
7629 Если (IsRotationPrecisionMode())
7631   Записывает в bRotationPrecisionModeDirty значение true
7634 Записывает в ScreenSpacePrecisionVisualOffset значение -FMath::FindDeltaAngleRadians(InteractionCurrAngle, HitAngle)
7636 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033076"></a>

## UEditorTRSGizmo::OnClickDragScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7639 · function

```
void UEditorTRSGizmo::OnClickDragScreenSpaceRotate(const FInputDeviceRay & InDragPos)
```

AST · строки 7639–7774

```
7641 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragRotateScreenName)
7645 Если (bRotationPrecisionModeDirty)
7647   Записывает в InteractionScreenAxisDirection значение GetScreenRotateAxisDir(InDragPos)
7648   Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
7650   Объявляет — double HitAngle = 0.0;
7651   Объявляет — FVector HitPoint = FVector::ZeroVector;
7652   Если (UE::Editor::GizmoMath::ComputeAngleInPlaneFromScreen(GizmoViewContext, InDragPos.ScreenPosition, InteractionPlane, HitPoint, HitAngle))
7654     Объявляет — const double AngleOffset = FMath::FindDeltaAngleRadians(InteractionCurrAngle, HitAngle);
7656     Обновляет InteractionCurrAngle операцией += с AngleOffset
7657     Обновляет ScreenSpacePrecisionVisualOffset операцией -= с AngleOffset
7660   Записывает в bRotationPrecisionModeDirty значение false
7663 Вызывает check(GizmoViewContext)
7665 Объявляет — const double PreviousAngle = InteractionCurrAngle;
7666 Объявляет — const FVector2D PreviousScreenPos = InteractionScreenCurrPos;
7668 Объявляет — using namespace UE::Editor::GizmoMath;
7671 Объявляет — FVector HitPoint = FVector::ZeroVector;
7672 Объявляет — double HitAngle = 0.0;
7673 Объявляет — bool bHitPlane = ComputeAngleInPlaneFromScreen(GizmoViewContext, InDragPos.ScreenPosition, InteractionPlane, HitPoint, HitAngle);
7674 Если (bHitPlane)
7677   Записывает в HitAngle значение PreviousAngle + FMath::FindDeltaAngleRadians(PreviousAngle, HitAngle)
7679   Записывает в InteractionPlanarCurrPoint значение HitPoint
7680   Записывает в InteractionCurrAngle значение HitAngle
7683 Если (bIndirectManipulation || IsRotationPrecisionMode())
7685   Объявляет — FVector2D DragDir = InDragPos.ScreenPosition - PreviousScreenPos;
7687   Если (bTrySwitchingToNormalPull)
7689     Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
7690     Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
7691     Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
7693       Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
7694       Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
7695       Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
7697     Записывает в bTrySwitchingToNormalPull значение false
7700   Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
7701   Обновляет DragDir операцией -= с DragDirToRemove
7703   Объявляет — double DeltaAngle = FMath::DegreesToRadians(FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir) * Interaction.RotateInteraction.PullMultiplier);
7705   Если (IsRotationPrecisionMode())
7707     Обновляет DeltaAngle операцией *= с FMath::Abs(GetRotationPrecisionModeMultiplier())
7710   Вызывает SnapRotateAngleDelta(DeltaAngle, EAxisList::X)
7713   Записывает в HitAngle значение PreviousAngle + DeltaAngle
7715   Объявляет — const FQuat Delta(InteractionPlanarNormal, DeltaAngle);
7716   Вызывает ApplyRotateDelta(Delta)
7718   Записывает в CumulativeRotationDelta значение CumulativeRotationDelta * Delta
7720   Записывает в InteractionCurrAngle значение HitAngle
7721   Записывает в InteractionScreenCurrPos значение FMath::IsNearlyZero(DeltaAngle) ? PreviousScreenPos : InDragPos.ScreenPosition
7723 Иначе
7725   Если (bHitPlane)
7727     Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
7729     Объявляет — double HitAngleDelta = FMath::FindDeltaAngleRadians(PreviousAngle, HitAngle);
7730     Вызывает SnapRotateAngleDelta(HitAngleDelta, EAxisList::X)
7733     Записывает в HitAngle значение PreviousAngle + HitAngleDelta
7735     Объявляет — const FQuat Delta = FQuat(InteractionPlanarNormal, HitAngleDelta);
7736     Вызывает ApplyRotateDelta(Delta)
7738     Записывает в CumulativeRotationDelta значение CumulativeRotationDelta * Delta
7740     Записывает в InteractionCurrAngle значение HitAngle
7743     Если (GizmoLocals::DoDebugDraw())
7746       Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
7747       Обновляет DebugData.InteractionAngleCurrent операцией += с FMath::FindDeltaAngleRadians(DebugData.InteractionAngleCurrent, HitAngle)
7748       Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
7753 Если (RotateScreenSpaceElement2)
7756   Объявляет — const double AngleForDelta = (InteractionCurrAngle + ScreenSpacePrecisionVisualOffset) * -1;
7759   Если (ComputePointOnPlaneFromScreen(GizmoViewContext, InDragPos.WorldRay, InDragPos.ScreenPosition, ScreenPlane, HitPoint))
7761     Записывает в InteractionPlanarCurrPoint значение HitPoint
7764   Объявляет — UGizmoElementRotateAxis::FDeltaParameters DeltaParameters;
7765   Записывает в DeltaParameters.bIsIndirectManipulation значение bIndirectManipulation
7766   Записывает в DeltaParameters.Transform значение GetActiveTransform()
7767   Записывает в DeltaParameters.Angle значение AngleForDelta
7768   Записывает в DeltaParameters.CursorLocation значение InteractionPlanarCurrPoint
7769   Записывает в DeltaParameters.CursorLocation2D значение InteractionPlanarCurrPoint2D
7770   Записывает в DeltaParameters.RotateMode значение RotateMode
7772   Вызывает RotateScreenSpaceElement2->UpdateDelta(DeltaParameters)
```

<a id="sym-1033077"></a>

## UEditorTRSGizmo::OnClickReleaseScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7776 · function

```
void UEditorTRSGizmo::OnClickReleaseScreenSpaceRotate(const FInputDeviceRay & InReleasePos)
```

AST · строки 7776–7796

```
7778 Если (RotateScreenSpaceElement2)
7781   Если (GizmoLocals::DoDebugDraw() && GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters.Debug.bFreezeDelta)
7784     Вызывает DebugData.LastHitDeltaParts.Reset()
7785     Вызывает DebugData.LastHitDeltaParts.Emplace(LastHitPart)
7787   Иначе
7789     Вызывает RotateScreenSpaceElement2->EndDelta()
7793 Записывает в bInInteraction значение false
7794 Записывает в DebugData.bDebugRotate значение false
7795 Записывает в bTrySwitchingToNormalPull значение false
```

<a id="sym-1033078"></a>

## ArcBallLocals2::GetSphereAndHyperbolicProjection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7805 · function

```
bool ArcBallLocals2::GetSphereAndHyperbolicProjection(const FVector & SphereOrigin,const double SphereRadius,const FVector & RayOrigin,const FVector & RayDirection,const UGizmoViewContext & ViewContext,FVector & OutProjection)
```

AST · строки 7805–7847

```
7813 Объявляет — const FVector CircleNormal = -ViewContext.GetViewDirection();
7816 Если (FMath::IsNearlyZero(FVector::DotProduct(CircleNormal, RayDirection)))
7818   Возвращает false
7821 Объявляет — const FPlane Plane(SphereOrigin, CircleNormal);
7822 Объявляет — const double Param = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
7824 Если (Param < 0)
7826   Возвращает false
7829 Объявляет — const FVector HitPoint = RayOrigin + RayDirection * Param;
7830 Объявляет — FVector Offset = HitPoint - SphereOrigin;
7833 Объявляет — FVector OffsetProjection = ViewContext.ViewMatrices.GetInvViewMatrix().InverseTransformVector(Offset);
7835 Объявляет — const double OffsetSquared = Offset.SizeSquared();
7836 Объявляет — const double CircleRadiusSquared = SphereRadius * SphereRadius;
7838 Записывает в OffsetProjection.Z значение (OffsetSquared <= CircleRadiusSquared * 0.5) ? -FMath::Sqrt(CircleRadiusSquared - OffsetSquared) : // spherical projection -CircleRadiusSquared * 0.5 / Offset.Length()
7843 Записывает в Offset значение ViewContext.ViewMatrices.GetInvViewMatrix().TransformVector(OffsetProjection)
7844 Записывает в OutProjection значение SphereOrigin + Offset
7846 Возвращает true
```

<a id="sym-1033079"></a>

## UEditorTRSGizmo::OnClickPressArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7850 · function

```
void UEditorTRSGizmo::OnClickPressArcBallRotate(const FInputDeviceRay & PressPos)
```

AST · строки 7850–7917

```
7852 Если (!CanInteractWithPart(ETransformGizmoPartIdentifier::RotateArcball))
7855   Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
7856   Записывает в bInInteraction значение false
7857   Завершает вызов без значения
7860 Вызывает check(GizmoViewContext)
7862 Объявляет — const FVector& RayOrigin = PressPos.WorldRay.Origin;
7863 Объявляет — const FVector& RayDir = PressPos.WorldRay.Direction;
7864 Объявляет — const float GizmoScale = static_cast<float>(GetGizmoTransform().GetScale3D().X);
7865 Объявляет — const double SphereRadius = GetWorldRadius(Style.RotateStyle.ArcballStyle.Radius * GizmoScale * Style.GetModifiedAxisSizeMultiplier()) * GetRotationPrecisionModeMultiplier();
7867 Записывает в StartRotation значение CurrentRotation = CurrentTransform.GetRotation()
7868 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
7869 Записывает в InteractionPlanarNormal значение -GizmoViewContext->GetViewDirection()
7870 Записывает в InteractionPlanarAxisX значение GizmoViewContext->GetViewUp()
7871 Записывает в InteractionPlanarAxisY значение GizmoViewContext->GetViewRight()
7872 Вызывает SetInteractionAxisList(EAxisList::XYZ)
7874 Объявляет — auto NeedsInteraction = [&]() { const bool bIntersect = IntersectionUtil::RaySphereTest(RayOrigin, RayDir, InteractionPlanarOrigin, SphereRadius); if (bIntersect) { return true; } if (bIndirectManipulation) { // change the arc ball center in indirect manipulation if we didn't hit the sphere FVector::FReal HitDepth; if (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth)) { InteractionPlanarOrigin = PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth; return true; } } return false; };
7896 Если (NeedsInteraction())
7899   Вызывает ArcBallLocals2::GetSphereAndHyperbolicProjection( InteractionPlanarOrigin, SphereRadius, RayOrigin, RayDir, *GizmoViewContext, InteractionArcBallStartPoint)
7904   Если (GizmoLocals::DoDebugDraw())
7906     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
7907     Вызывает DebugData.InteractionStart.SetLocation(InteractionArcBallStartPoint)
7908     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionArcBallStartPoint)
7909     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
7910     Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
7913   Записывает в bInInteraction значение true
7915   Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033080"></a>

## UEditorTRSGizmo::OnClickPressArcBallRotate::__anon539ebcbb3202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7875 · function

```
UEditorTRSGizmo::OnClickPressArcBallRotate::__anon539ebcbb3202()
```

Лямбда AST · строки 7875–7894

```
7874 Захват лямбды — [&]
7876 Объявляет — const bool bIntersect = IntersectionUtil::RaySphereTest(RayOrigin, RayDir, InteractionPlanarOrigin, SphereRadius);
7877 Если (bIntersect)
7879   Возвращает true
7882 Если (bIndirectManipulation)
7885   Объявляет — FVector::FReal HitDepth;
7886   Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
7888     Записывает в InteractionPlanarOrigin значение PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth
7889     Возвращает true
7893 Возвращает false
```

<a id="sym-1033081"></a>

## UEditorTRSGizmo::OnClickDragArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7919 · function

```
void UEditorTRSGizmo::OnClickDragArcBallRotate(const FInputDeviceRay & DragPos)
```

AST · строки 7919–7982

```
7921 Вызывает Profiler->BeginScoped(UE::Editor::InteractiveToolsFramework::Private::TransformGizmoLocals::DragRotateArcBallName)
7923 Объявляет — const FVector& RayOrigin = DragPos.WorldRay.Origin;
7924 Объявляет — const FVector& RayDir = DragPos.WorldRay.Direction;
7926 Объявляет — const float GizmoScale = static_cast<float>(GetGizmoTransform().GetScale3D().X);
7927 Объявляет — const double SphereRadius = GetWorldRadius(Style.RotateStyle.ArcballStyle.Radius * GizmoScale * Style.GetModifiedAxisSizeMultiplier()) * GetRotationPrecisionModeMultiplier();
7930 Если (bRotationPrecisionModeDirty)
7933   Объявляет — FVector TransitionCurrPoint;
7934   Если (ArcBallLocals2::GetSphereAndHyperbolicProjection( InteractionPlanarOrigin, SphereRadius, RayOrigin, RayDir, *GizmoViewContext, TransitionCurrPoint ))
7938     Записывает в InteractionArcBallStartPoint значение TransitionCurrPoint
7939     Записывает в StartRotation значение CurrentRotation
7942   Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
7943   Записывает в bRotationPrecisionModeDirty значение false
7947 Вызывает ArcBallLocals2::GetSphereAndHyperbolicProjection( InteractionPlanarOrigin, SphereRadius, RayOrigin, RayDir, *GizmoViewContext, InteractionArcBallCurrPoint)
7951 Если ((InteractionArcBallCurrPoint-InteractionArcBallStartPoint).Length() <= 0.0)
7953   Завершает вызов без значения
7957 Объявляет — const FVector Axis1 = (InteractionArcBallCurrPoint - InteractionPlanarOrigin).GetSafeNormal();
7958 Объявляет — const FVector Axis0 = (InteractionArcBallStartPoint - InteractionPlanarOrigin).GetSafeNormal();
7960 Объявляет — const FQuat DeltaQ = FQuat::FindBetweenNormals(Axis0, Axis1);
7963 Объявляет — const FQuat FinalRotation = DeltaQ * StartRotation;
7964 Объявляет — const FQuat InvCurrentRot = CurrentRotation.Inverse();
7966 Объявляет — FQuat DeltaRot = (FinalRotation * InvCurrentRot).GetNormalized();
7967 Если (!DeltaRot.IsIdentity())
7969   Вызывает SnapRotateDelta(DeltaRot, GetInteractionAxisList())
7970   Вызывает ApplyRotateDelta(DeltaRot)
7971   Записывает в CumulativeRotationDelta значение DeltaRot * CumulativeRotationDelta
7972   Записывает в CurrentRotation значение DeltaRot * CurrentRotation
7976 Если (GizmoLocals::DoDebugDraw())
7978   Вызывает DebugData.InteractionCurrent.SetLocation(InteractionArcBallCurrPoint)
7979   Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
7980   Записывает в DebugData.InteractionPlaneNormal значение FVector::CrossProduct(Axis1, Axis0)
```

<a id="sym-1033082"></a>

## UEditorTRSGizmo::ApplyTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7984 · function

```
void UEditorTRSGizmo::ApplyTranslate(const FVector & InTranslate)
```

AST · строки 7984–7987

```
7986 Вызывает ApplyTranslateDelta(InTranslate - CurrentTransform.GetLocation())
```

<a id="sym-1033083"></a>

## UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::ForEachPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmo.cpp, строка 7989 · function

```
void UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::ForEachPart(const TFunctionRef<void (const ETransformGizmoPartIdentifier)> & InFunc)
```

Границы Ctags · строки 7989–8020

```
7991 Перебор — for (const ETransformGizmoPartIdentifier PartId : Parts)
7993   Вызывает InFunc(PartId)
7996 Если (PartRange.IsSet())
7998   Объявляет — FGizmoElementInteraction::FPartSet::FPartRange Range = PartRange.GetValue();
7999   Если (Range.Exclude.IsSet())
8001     Объявляет — const ETransformGizmoPartIdentifier PartToExcludeFromRange = Range.Exclude.GetValue();
8002     Перебор — for (const ETransformGizmoPartIdentifier PartId : TEnumRange<ETransformGizmoPartIdentifier>(Range.Start, Range.End))
8004       Если (PartId == PartToExcludeFromRange)
8006         Переходит к следующей итерации — continue;
8009       Вызывает InFunc(PartId)
8012   Иначе
8014     Перебор — for (const ETransformGizmoPartIdentifier PartId : TEnumRange<ETransformGizmoPartIdentifier>(Range.Start, Range.End))
8016       Вызывает InFunc(PartId)
```

<a id="sym-1033084"></a>

## UEditorTRSGizmoBuilder::BuildGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmoBuilder.cpp, строка 18 · function

```
UInteractiveGizmo * UEditorTRSGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 18–46

```
20 Если (!GetDefault<UTransformGizmoEditorSettings>()->UsesNewTRSGizmo())
23   Возвращает Super::BuildGizmo(SceneState)
26 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
27 Вызывает check(GizmoViewContext && GizmoViewContext->IsValidLowLevel())
29 Объявляет — IToolsContextQueriesAPI* QueriesAPI = SceneState.GizmoManager->GetContextQueriesAPI();
30 Вызывает ensureAlways(QueriesAPI)
32 Объявляет — UEditorTRSGizmo* TransformGizmo = NewObject<UEditorTRSGizmo>(SceneState.GizmoManager);
33 Вызывает TransformGizmo->SetCustomizationFunction(CustomizationFunction)
34 Вызывает TransformGizmo->Setup()
35 Записывает в TransformGizmo->TransformGizmoSource значение UEditorTransformGizmoSource::CreateNew(TransformGizmo, GetTransformGizmoContext(SceneState))
36 Записывает в TransformGizmo->TransformAdjuster значение MakeShared<UE::Editor::InteractiveToolsFramework::Internal::FTransformGizmoScaleAdjuster>(QueriesAPI, TransformGizmo->TransformGizmoSource)
37 Записывает в TransformGizmo->GizmoViewContext значение GizmoViewContext
42 Записывает в TransformGizmo->HitTarget значение UEditorGizmoElementHitMultiTarget::Construct(TransformGizmo->GizmoElementRoot, GizmoViewContext)
43 Вызывает TransformGizmo->HitTarget->SetTransformAdjuster(TransformGizmo->TransformAdjuster)
45 Возвращает TransformGizmo
```

<a id="sym-1033085"></a>

## UEditorTRSGizmoBuilder::UpdateGizmoForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmoBuilder.cpp, строка 48 · function

```
void UEditorTRSGizmoBuilder::UpdateGizmoForSelection(UInteractiveGizmo * Gizmo,const FToolBuilderState & SceneState)
```

AST · строки 48–79

```
50 Если (!GetDefault<UTransformGizmoEditorSettings>()->UsesNewTRSGizmo())
53   Вызывает Super::UpdateGizmoForSelection(Gizmo, SceneState)
54   Завершает вызов без значения
57 Если (UTransformGizmo* TransformGizmo = Cast<UTransformGizmo>(Gizmo))
61   Объявляет — const UEditorTransformGizmoContextObject* GizmoContextObject = GetTransformGizmoContext(SceneState);
62   Объявляет — FEditorModeTools* ModeTools = GizmoContextObject ? GizmoContextObject->GetModeTools() : nullptr;
63   Вызывает ensure(ModeTools)
66   Объявляет — IAssetEditorContextInterface* AssetEditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>();
68   Объявляет — UEditorTransformProxy* TransformProxy = UEditorTransformProxy::CreateNew(GizmoContextObject, AssetEditorContext);
69   Вызывает TransformProxy->SetUseLegacyWidgetScale(false)
71   Вызывает TransformGizmo->SetActiveTarget(TransformProxy, nullptr, ModeTools->GetGizmoStateTarget())
72   Вызывает TransformGizmo->SetVisibility(true)
74   Если (UEditorGizmoElementHitMultiTarget* HitMultiTarget = Cast< UEditorGizmoElementHitMultiTarget>(TransformGizmo->HitTarget))
76     Записывает в HitMultiTarget->GizmoTransformProxy значение TransformProxy
```

<a id="sym-1033086"></a>

## UEditorTRSGizmoBuilder::BuildGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmoBuilder.h, строка 29 · prototype

```
UInteractiveGizmo * UEditorTRSGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033084)

Комментарий исходника

```
Creates a new TRS gizmo instance configured for the current scene state.
```

<a id="sym-1033087"></a>

## UEditorTRSGizmoBuilder::UpdateGizmoForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTRSGizmoBuilder.h, строка 32 · prototype

```
void UEditorTRSGizmoBuilder::UpdateGizmoForSelection(UInteractiveGizmo * Gizmo,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033085)

Комментарий исходника

```
Updates the given TRS gizmo to reflect changes in the current scene selection.
```

<a id="sym-1033088"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorTransformGizmo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033089"></a>

## UEditorTransformGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 19 · function

```
void UEditorTransformGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 19–33

```
21 Объявляет — const FSceneView* SceneView = RenderAPI ? RenderAPI->GetSceneView() : nullptr;
22 Объявляет — const FSceneViewFamily* SceneViewFamily = SceneView ? SceneView->Family : nullptr;
23 Если (!SceneViewFamily)
25   Завершает вызов без значения
28 Объявляет — const bool bEngineShowFlagsModeWidget = SceneViewFamily->EngineShowFlags.ModeWidgets && !SceneViewFamily->EngineShowFlags.Game;
29 Если (bEngineShowFlagsModeWidget)
31   Вызывает Super::Render(RenderAPI)
```

<a id="sym-1033090"></a>

## UEditorTransformGizmo::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 35 · function

```
void UEditorTransformGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 35–49

```
37 Объявляет — const FSceneView* SceneView = RenderAPI ? RenderAPI->GetSceneView() : nullptr;
38 Объявляет — const FSceneViewFamily* SceneViewFamily = SceneView ? SceneView->Family : nullptr;
39 Если (!SceneViewFamily)
41   Завершает вызов без значения
44 Объявляет — const bool bEngineShowFlagsModeWidget = SceneViewFamily->EngineShowFlags.ModeWidgets && !SceneViewFamily->EngineShowFlags.Game;
45 Если (bEngineShowFlagsModeWidget)
47   Вызывает Super::DrawHUD(Canvas, RenderAPI)
```

<a id="sym-1033091"></a>

## UEditorTransformGizmo::ApplyTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 51 · function

```
void UEditorTransformGizmo::ApplyTranslateDelta(const FVector & InTranslateDelta)
```

AST · строки 51–66

```
53 Вызывает check(ActiveTarget)
55 Если (UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget))
57   Вызывает EditorTransformProxy->InputTranslateDelta(InTranslateDelta, GetInteractionAxisList())
60   Вызывает CurrentTransform.AddToTranslation(InTranslateDelta)
62 Иначе
64   Вызывает Super::ApplyTranslateDelta(InTranslateDelta)
```

<a id="sym-1033092"></a>

## UEditorTransformGizmo::ApplyRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 68 · function

```
void UEditorTransformGizmo::ApplyRotateDelta(const FQuat & InRotateDelta)
```

AST · строки 68–85

```
70 Вызывает check(ActiveTarget)
72 Если (UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget))
76   Объявляет — FQuat NewRotation = InRotateDelta * CurrentTransform.GetRotation();
77   Вызывает CurrentTransform.SetRotation(NewRotation)
79   Вызывает EditorTransformProxy->InputRotateDelta(InRotateDelta.Rotator(), GetInteractionAxisList())
81 Иначе
83   Вызывает Super::ApplyRotateDelta(InRotateDelta)
```

<a id="sym-1033093"></a>

## UEditorTransformGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 87 · function

```
void UEditorTransformGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

AST · строки 87–105

```
89 Вызывает check(ActiveTarget)
91 Если (UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget))
93   Объявляет — FVector StartScale = CurrentTransform.GetScale3D();
95   Вызывает EditorTransformProxy->InputScaleDelta(InScaleDelta, GetInteractionAxisList())
98   Объявляет — FVector NewScale = StartScale + InScaleDelta;
99   Вызывает CurrentTransform.SetScale3D(NewScale)
101 Иначе
103   Вызывает Super::ApplyScaleDelta(InScaleDelta)
```

<a id="sym-1033094"></a>

## UEditorTransformGizmo::SetActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 107 · function

```
void UEditorTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider,IGizmoStateTarget * InStateTarget)
```

AST · строки 107–113

```
109 Вызывает Super::SetActiveTarget(Target, TransactionProvider, InStateTarget)
111 Вызывает Target->OnBeginTransformEdit.AddUObject(this, &UEditorTransformGizmo::OnGizmoTransformBegin)
112 Вызывает Target->OnEndTransformEdit.AddUObject(this, &UEditorTransformGizmo::OnGizmoTransformEnd)
```

<a id="sym-1033095"></a>

## UEditorTransformGizmo::OnGizmoTransformBegin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 115 · function

```
void UEditorTransformGizmo::OnGizmoTransformBegin(UTransformProxy * InTransformProxy) const
```

AST · строки 115–126

```
117 Объявляет — const UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget);
118 Если (InTransformProxy && InTransformProxy == EditorTransformProxy)
```

<a id="sym-1033096"></a>

## UEditorTransformGizmo::OnGizmoTransformEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmo.cpp, строка 128 · function

```
void UEditorTransformGizmo::OnGizmoTransformEnd(UTransformProxy * InTransformProxy) const
```

AST · строки 128–135

```
130 Объявляет — const UEditorTransformProxy* EditorTransformProxy = Cast<UEditorTransformProxy>(ActiveTarget);
131 Если (InTransformProxy && InTransformProxy == EditorTransformProxy)
133   Вызывает EditorTransformProxy->SetCurrentAxis(EAxisList::None)
```

<a id="sym-1033097"></a>

## UEditorTransformGizmoBuilder::BuildGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoBuilder.cpp, строка 27 · function

```
UInteractiveGizmo * UEditorTransformGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 27–44

```
29 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
30 Вызывает check(GizmoViewContext && GizmoViewContext->IsValidLowLevel())
32 Объявляет — UEditorTransformGizmo* TransformGizmo = NewObject<UEditorTransformGizmo>(SceneState.GizmoManager);
33 Вызывает TransformGizmo->SetCustomizationFunction(CustomizationFunction)
34 Вызывает TransformGizmo->Setup()
35 Записывает в TransformGizmo->TransformGizmoSource значение UEditorTransformGizmoSource::CreateNew(TransformGizmo, GetTransformGizmoContext(SceneState))
36 Записывает в TransformGizmo->GizmoViewContext значение GizmoViewContext
41 Записывает в TransformGizmo->HitTarget значение UGizmoElementHitMultiTarget::Construct(TransformGizmo->GizmoElementRoot, GizmoViewContext)
43 Возвращает TransformGizmo
```

<a id="sym-1033098"></a>

## UEditorTransformGizmoBuilder::UpdateGizmoForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoBuilder.cpp, строка 46 · function

```
void UEditorTransformGizmoBuilder::UpdateGizmoForSelection(UInteractiveGizmo * Gizmo,const FToolBuilderState & SceneState)
```

AST · строки 46–66

```
48 Если (UTransformGizmo* TransformGizmo = Cast<UTransformGizmo>(Gizmo))
50   Объявляет — const UEditorTransformGizmoContextObject* GizmoContextObject = GetTransformGizmoContext(SceneState);
52   Объявляет — FEditorModeTools* ModeTools = GizmoContextObject ? GizmoContextObject->GetModeTools() : nullptr;
53   Вызывает ensure(ModeTools)
55   Объявляет — IAssetEditorContextInterface* AssetEditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>();
57   Объявляет — UEditorTransformProxy* TransformProxy = UEditorTransformProxy::CreateNew(GizmoContextObject, AssetEditorContext);
58   Вызывает TransformGizmo->SetActiveTarget(TransformProxy, nullptr, ModeTools->GetGizmoStateTarget())
59   Вызывает TransformGizmo->SetVisibility(true)
61   Если (UGizmoElementHitMultiTarget* HitMultiTarget = Cast< UGizmoElementHitMultiTarget>(TransformGizmo->HitTarget))
63     Записывает в HitMultiTarget->GizmoTransformProxy значение TransformProxy
```

<a id="sym-1033099"></a>

## UEditorTransformGizmoBuilder::GetTransformGizmoContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoBuilder.cpp, строка 68 · function

```
const UEditorTransformGizmoContextObject * UEditorTransformGizmoBuilder::GetTransformGizmoContext(const FToolBuilderState & InSceneState)
```

AST · строки 68–72

```
70 Объявляет — const UContextObjectStore* ContextStore = InSceneState.GizmoManager ? InSceneState.GizmoManager->GetContextObjectStore() : nullptr;
71 Возвращает ContextStore ? ContextStore->FindContext<UEditorTransformGizmoContextObject>() : nullptr
```

<a id="sym-1033100"></a>

## FEditorTransformGizmoDataBinder::~FEditorTransformGizmoDataBinder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 13 · function

```
FEditorTransformGizmoDataBinder::~FEditorTransformGizmoDataBinder()
```

AST · строки 13–32

```
15 Объявляет — const TSet<TWeakObjectPtr<UTransformGizmo>> Gizmos(BoundGizmos);
16 Перебор — for (const TWeakObjectPtr<UTransformGizmo> Gizmo : Gizmos)
18   Если (Gizmo.IsValid())
20     Вызывает UnbindFromGizmo(Gizmo.Get(), Gizmo->ActiveTarget)
21     Вызывает Gizmo->OnSetActiveTarget.RemoveAll(this)
22     Вызывает Gizmo->OnAboutToClearActiveTarget.RemoveAll(this)
25 Вызывает BoundGizmos.Empty()
27 Если (WeakContext.IsValid())
29   Вызывает WeakContext->OnGizmoCreatedDelegate().RemoveAll(this)
31 Вызывает WeakContext.Reset()
```

<a id="sym-1033101"></a>

## FEditorTransformGizmoDataBinder::BindToGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 34 · function

```
void FEditorTransformGizmoDataBinder::BindToGizmoContextObject(UEditorTransformGizmoContextObject * InContextObject)
```

AST · строки 34–44

```
36 Если (!ensure(IsValid(InContextObject)))
38   Завершает вызов без значения
41 Вызывает InContextObject->OnGizmoCreatedDelegate().AddSP(this, &FEditorTransformGizmoDataBinder::BindToUninitializedGizmo)
43 Записывает в WeakContext значение InContextObject
```

<a id="sym-1033102"></a>

## FEditorTransformGizmoDataBinder::BindToUninitializedGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 46 · function

```
void FEditorTransformGizmoDataBinder::BindToUninitializedGizmo(UTransformGizmo * InGizmo)
```

AST · строки 46–68

```
48 Объявляет — FEditorModeTools* ModeTools = WeakContext.IsValid() ? WeakContext->GetModeTools() : nullptr;
49 Если (ensure(ModeTools))
51   Если (!ModeTools->OnWidgetModeChanged().IsBoundToObject(InGizmo))
53     Вызывает ModeTools->OnWidgetModeChanged().AddUObject(InGizmo, &UTransformGizmo::HandleWidgetModeChanged)
57 Объявляет — const bool bSetBound = InGizmo->OnSetActiveTarget.IsBoundToObject(this);
58 Объявляет — const bool bClearBound = InGizmo->OnAboutToClearActiveTarget.IsBoundToObject(this);
59 Если ( ensure(!bSetBound && !bClearBound))
61   Вызывает InGizmo->OnSetActiveTarget.AddSP(this, &FEditorTransformGizmoDataBinder::BindToInitializedGizmo)
62   Если (InGizmo->ActiveTarget)
64     Вызывает BindToInitializedGizmo(InGizmo, InGizmo->ActiveTarget)
66   Вызывает InGizmo->OnAboutToClearActiveTarget.AddSP(this, &FEditorTransformGizmoDataBinder::UnbindFromGizmo)
```

<a id="sym-1033103"></a>

## FEditorTransformGizmoDataBinder::BindToInitializedGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 70 · function

```
void FEditorTransformGizmoDataBinder::BindToInitializedGizmo(UTransformGizmo * InGizmo,UTransformProxy * InProxy)
```

AST · строки 70–110

```
72 Объявляет — const bool bHaveValidInput = InGizmo && InGizmo->ActiveTarget && InGizmo->ActiveTarget == InProxy;
73 Если (!ensure(bHaveValidInput && !BoundGizmos.Contains(InGizmo)))
75   Завершает вызов без значения
79 Если (!InProxy->OnBeginTransformEdit.IsBoundToObject(this))
81   Вызывает InProxy->OnBeginTransformEdit.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyBeginTransformEdit)
84 Если (!InProxy->OnTransformChanged.IsBoundToObject(this))
86   Вызывает InProxy->OnTransformChanged.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyTransformChanged)
89 Если (!InProxy->OnEndTransformEdit.IsBoundToObject(this))
91   Вызывает InProxy->OnEndTransformEdit.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyEndTransformEdit)
94 Если (!InProxy->OnBeginPivotEdit.IsBoundToObject(this))
96   Вызывает InProxy->OnBeginPivotEdit.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyBeginPivotEdit)
99 Если (!InProxy->OnPivotChanged.IsBoundToObject(this))
101   Вызывает InProxy->OnPivotChanged.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyPivotChanged)
104 Если (!InProxy->OnEndPivotEdit.IsBoundToObject(this))
106   Вызывает InProxy->OnEndPivotEdit.AddSP(this, &FEditorTransformGizmoDataBinder::OnProxyEndPivotEdit)
109 Вызывает BoundGizmos.Add(InGizmo)
```

<a id="sym-1033104"></a>

## FEditorTransformGizmoDataBinder::UnbindFromGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 112 · function

```
void FEditorTransformGizmoDataBinder::UnbindFromGizmo(UTransformGizmo * InGizmo,UTransformProxy * InProxy)
```

AST · строки 112–134

```
114 Если (!InGizmo)
116   Завершает вызов без значения
119 Объявляет — FEditorModeTools* ModeTools = WeakContext.IsValid() ? WeakContext->GetModeTools() : nullptr;
120 Если (ensure(ModeTools))
122   Вызывает ModeTools->OnWidgetModeChanged().RemoveAll(InGizmo)
126 Вызывает InProxy->OnBeginTransformEdit.RemoveAll(this)
127 Вызывает InProxy->OnEndTransformEdit.RemoveAll(this)
129 Вызывает InProxy->OnBeginPivotEdit.RemoveAll(this)
130 Вызывает InProxy->OnPivotChanged.RemoveAll(this)
131 Вызывает InProxy->OnEndPivotEdit.RemoveAll(this)
133 Вызывает BoundGizmos.Remove(InGizmo)
```

<a id="sym-1033105"></a>

## FEditorTransformGizmoDataBinder::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 136 · function

```
FEditorViewportClient * FEditorTransformGizmoDataBinder::GetViewportClient() const
```

AST · строки 136–143

```
138 Если (WeakContext.IsValid() && WeakContext->GetModeTools())
140   Возвращает WeakContext->GetModeTools()->GetFocusedViewportClient()
142 Возвращает GLevelEditorModeTools().GetFocusedViewportClient()
```

<a id="sym-1033106"></a>

## FEditorTransformGizmoDataBinder::OnProxyBeginTransformEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 145 · function

```
void FEditorTransformGizmoDataBinder::OnProxyBeginTransformEdit(UTransformProxy * InTransformProxy)
```

Выполняет присваивание bHasTransformChanged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в bHasTransformChanged значение false
```

<a id="sym-1033107"></a>

## FEditorTransformGizmoDataBinder::OnProxyTransformChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 150 · function

```
void FEditorTransformGizmoDataBinder::OnProxyTransformChanged(UTransformProxy * InTransformProxy,FTransform InTransform)
```

Выполняет присваивание bHasTransformChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–154

```
153 Записывает в bHasTransformChanged значение true
```

<a id="sym-1033108"></a>

## FEditorTransformGizmoDataBinder::OnProxyEndTransformEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 156 · function

```
void FEditorTransformGizmoDataBinder::OnProxyEndTransformEdit(UTransformProxy * InTransformProxy)
```

Выполняет присваивание bHasTransformChanged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в bHasTransformChanged значение false
```

<a id="sym-1033109"></a>

## FEditorTransformGizmoDataBinder::OnProxyBeginPivotEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 161 · function

```
void FEditorTransformGizmoDataBinder::OnProxyBeginPivotEdit(UTransformProxy * InTransformProxy)
```

AST · строки 161–167

```
163 Если (UEditorTransformGizmoContextObject* Context = WeakContext.Get())
165   Записывает в Context->bIsManipulatingPivot значение true
```

<a id="sym-1033110"></a>

## FEditorTransformGizmoDataBinder::OnProxyPivotChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 169 · function

```
void FEditorTransformGizmoDataBinder::OnProxyPivotChanged(UTransformProxy * InTransformProxy,FTransform InTransform)
```

AST · строки 169–172

```
170 Пустое тело функции.
```

<a id="sym-1033111"></a>

## FEditorTransformGizmoDataBinder::OnProxyEndPivotEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoDataBinder.cpp, строка 174 · function

```
void FEditorTransformGizmoDataBinder::OnProxyEndPivotEdit(UTransformProxy * InTransformProxy)
```

AST · строки 174–180

```
176 Если (UEditorTransformGizmoContextObject* Context = WeakContext.Get())
178   Записывает в Context->bIsManipulatingPivot значение false
```

<a id="sym-1033112"></a>

## FEditorTransformGizmoUtil::GetGizmoMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 17 · function

```
EGizmoTransformMode FEditorTransformGizmoUtil::GetGizmoMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 17–26

```
19 Выбор ветви — switch (InWidgetMode)
21   Ветка UE::Widget::EWidgetMode::WM_Translate
21     Возвращает EGizmoTransformMode::Translate
22   Ветка UE::Widget::EWidgetMode::WM_Rotate
22     Возвращает EGizmoTransformMode::Rotate
23   Ветка UE::Widget::EWidgetMode::WM_Scale
23     Возвращает EGizmoTransformMode::Scale
24   Ветка default
24     Возвращает EGizmoTransformMode::None
```

<a id="sym-1033113"></a>

## FEditorTransformGizmoUtil::GetWidgetMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 28 · function

```
UE::Widget::EWidgetMode FEditorTransformGizmoUtil::GetWidgetMode(EGizmoTransformMode InGizmoMode)
```

AST · строки 28–37

```
30 Выбор ветви — switch (InGizmoMode)
32   Ветка EGizmoTransformMode::Translate
32     Возвращает UE::Widget::EWidgetMode::WM_Translate
33   Ветка EGizmoTransformMode::Rotate
33     Возвращает UE::Widget::EWidgetMode::WM_Rotate
34   Ветка EGizmoTransformMode::Scale
34     Возвращает UE::Widget::EWidgetMode::WM_Scale
35   Ветка default
35     Возвращает UE::Widget::EWidgetMode::WM_None
```

<a id="sym-1033114"></a>

## UEditorTransformGizmoSource::GetGizmoMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 39 · function

```
EGizmoTransformMode UEditorTransformGizmoSource::GetGizmoMode() const
```

AST · строки 39–47

```
41 Если (const FEditorViewportClient* ViewportClient = GetViewportClient())
43   Объявляет — const UE::Widget::EWidgetMode WidgetMode = ViewportClient->GetWidgetMode();
44   Возвращает FEditorTransformGizmoUtil::GetGizmoMode(WidgetMode)
46 Возвращает EGizmoTransformMode::None
```

<a id="sym-1033115"></a>

## UEditorTransformGizmoSource::GetGizmoAxisToDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 49 · function

```
EAxisList::Type UEditorTransformGizmoSource::GetGizmoAxisToDraw(EGizmoTransformMode InGizmoMode) const
```

AST · строки 49–57

```
51 Если (const FEditorViewportClient* ViewportClient = GetViewportClient())
53   Объявляет — const UE::Widget::EWidgetMode WidgetMode = ViewportClient->GetWidgetMode();
54   Возвращает GetModeTools().GetWidgetAxisToDraw(WidgetMode)
56 Возвращает EAxisList::None
```

<a id="sym-1033116"></a>

## UEditorTransformGizmoSource::GetGizmoCoordSystemSpace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 59 · function

```
EToolContextCoordinateSystem UEditorTransformGizmoSource::GetGizmoCoordSystemSpace() const
```

AST · строки 59–64

```
61 Объявляет — const FEditorViewportClient* ViewportClient = GetViewportClient();
62 Объявляет — const ECoordSystem Space = ViewportClient ? ViewportClient->GetWidgetCoordSystemSpace() : COORD_World;
63 Возвращает Space == COORD_World ? EToolContextCoordinateSystem::World : EToolContextCoordinateSystem::Local
```

<a id="sym-1033117"></a>

## UEditorTransformGizmoSource::GetGizmoScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 66 · function

```
float UEditorTransformGizmoSource::GetGizmoScale() const
```

AST · строки 66–69

```
68 Возвращает GetModeTools().GetWidgetScale()
```

<a id="sym-1033118"></a>

## UEditorTransformGizmoSource::GetVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 71 · function

```
bool UEditorTransformGizmoSource::GetVisible(const EViewportContext InViewportContext) const
```

AST · строки 71–89

```
73 Если (const FEditorViewportClient* ViewportClient = GetViewportClient(InViewportContext))
75   Если (!ViewportClient->GetShowWidget())
77     Возвращает false
80   Объявляет — const bool bEngineShowFlagsModeWidget = ViewportClient->EngineShowFlags.ModeWidgets;
81   Если (!bEngineShowFlagsModeWidget)
83     Возвращает false
86   Возвращает CanInteract(InViewportContext)
88 Возвращает false
```

<a id="sym-1033119"></a>

## UEditorTransformGizmoSource::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 91 · function

```
bool UEditorTransformGizmoSource::CanInteract(const EViewportContext InViewportContext) const
```

AST · строки 91–108

```
93 Если (const FEditorViewportClient* ViewportClient = GetViewportClient(InViewportContext))
95   Объявляет — const FEditorModeTools& ModeTools = GetModeTools();
96   Если (ModeTools.GetShowWidget() && ModeTools.UsesTransformWidget())
98     Объявляет — const UE::Widget::EWidgetMode WidgetMode = ViewportClient->GetWidgetMode();
99     Объявляет — bool bUseLegacyWidget = (WidgetMode == UE::Widget::WM_TranslateRotateZ || WidgetMode == UE::Widget::WM_2D);
100     Если (!bUseLegacyWidget)
102       Записывает в bUseLegacyWidget значение !UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(&ModeTools)
104     Возвращает !bUseLegacyWidget
107 Возвращает false
```

<a id="sym-1033120"></a>

## UEditorTransformGizmoSource::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 110 · function

```
EGizmoTransformScaleType UEditorTransformGizmoSource::GetScaleType() const
```

AST · строки 110–129

```
112 Объявляет — EGizmoTransformScaleType ResolvedScaleType = FGizmoElementScaleInteraction::GetDefaultScaleType();
113 Если (const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>())
115   Записывает в ResolvedScaleType значение Settings->GizmosParameters.ScaleType
118 Если (ResolvedScaleType != EGizmoTransformScaleType::Legacy)
120   Возвращает ResolvedScaleType
123 Если (GEditor->UsePercentageBasedScaling())
125   Возвращает EGizmoTransformScaleType::PercentageBased
128 Возвращает EGizmoTransformScaleType::Default
```

<a id="sym-1033121"></a>

## UEditorTransformGizmoSource::GetRotationContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 131 · function

```
const FRotationContext & UEditorTransformGizmoSource::GetRotationContext() const
```

Границы Ctags · строки 131–135

```
133 Объявляет — static const FRotationContext DefaultContext;
134 Возвращает WeakContext.IsValid() ? WeakContext->RotationContext : DefaultContext
```

<a id="sym-1033122"></a>

## UEditorTransformGizmoSource::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 137 · function

```
UEditorTransformGizmoSource * UEditorTransformGizmoSource::CreateNew(UObject * Outer,const UEditorTransformGizmoContextObject * InContext)
```

AST · строки 137–142

```
139 Объявляет — UEditorTransformGizmoSource* NewSource = NewObject<UEditorTransformGizmoSource>(Outer);
140 Записывает в NewSource->WeakContext значение InContext
141 Возвращает NewSource
```

<a id="sym-1033123"></a>

## UEditorTransformGizmoSource::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 144 · function

```
const FEditorModeTools & UEditorTransformGizmoSource::GetModeTools() const
```

Границы Ctags · строки 144–151

```
146 Если (WeakContext.IsValid())
148   Возвращает *WeakContext->GetModeTools()
150 Возвращает GLevelEditorModeTools()
```

<a id="sym-1033124"></a>

## UEditorTransformGizmoSource::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoSource.cpp, строка 153 · function

```
const FEditorViewportClient * UEditorTransformGizmoSource::GetViewportClient(const EViewportContext InViewportContext) const
```

AST · строки 153–163

```
155 Если (InViewportContext == EViewportContext::Hovered)
157   Если (FEditorViewportClient* Hovered = GetModeTools().GetHoveredViewportClient())
159     Возвращает Hovered
162 Возвращает GetModeTools().GetFocusedViewportClient()
```

<a id="sym-1033125"></a>

## UE::EditorTransformGizmoUtil::RegisterTransformGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 23 · function

```
bool UE::EditorTransformGizmoUtil::RegisterTransformGizmoContextObject(FEditorModeTools * InModeTools)
```

Границы Ctags · строки 23–43

```
25 Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = InModeTools->GetInteractiveToolsContext();
26 Если (ensure(ToolsContext))
28   Объявляет — const UEditorTransformGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<UEditorTransformGizmoContextObject>();
29   Если (Found)
31     Возвращает true
34   Объявляет — UEditorTransformGizmoContextObject* GizmoContextObject = NewObject<UEditorTransformGizmoContextObject>(ToolsContext->ToolManager);
35   Если (ensure(GizmoContextObject))
37     Вызывает GizmoContextObject->RegisterGizmosWithManager(ToolsContext->ToolManager)
38     Вызывает GizmoContextObject->Initialize(InModeTools)
39     Возвращает true
42 Возвращает false
```

<a id="sym-1033126"></a>

## UE::EditorTransformGizmoUtil::UnregisterTransformGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 45 · function

```
bool UE::EditorTransformGizmoUtil::UnregisterTransformGizmoContextObject(FEditorModeTools * InModeTools)
```

Границы Ctags · строки 45–59

```
47 Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = InModeTools->GetInteractiveToolsContext();
48 Если (ensure(ToolsContext))
50   Объявляет — UEditorTransformGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<UEditorTransformGizmoContextObject>();
51   Если (Found != nullptr)
53     Вызывает Found->Shutdown()
54     Вызывает Found->UnregisterGizmosWithManager(ToolsContext->ToolManager)
56   Возвращает true
58 Возвращает false
```

<a id="sym-1033127"></a>

## UE::EditorTransformGizmoUtil::CreateTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 61 · function

```
UTransformGizmo * UE::EditorTransformGizmoUtil::CreateTransformGizmo(UInteractiveToolManager * InToolManager,const FString & InInstanceIdentifier,void * InOwner)
```

Границы Ctags · строки 61–82

```
64 Если (!InToolManager)
66   Возвращает nullptr
69 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(InToolManager->GetPairedGizmoManager());
70 Если (!GizmoManager)
72   Возвращает nullptr
75 Объявляет — const UEditorTransformGizmoContextObject* Found = GizmoManager->GetContextObjectStore()->FindContext<UEditorTransformGizmoContextObject>();
76 Если (!Found)
78   Возвращает nullptr
81 Возвращает Found->CreateTransformGizmo(GizmoManager, InInstanceIdentifier, InOwner)
```

<a id="sym-1033128"></a>

## UE::EditorTransformGizmoUtil::GetDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 84 · function

```
UTransformGizmo * UE::EditorTransformGizmoUtil::GetDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

Границы Ctags · строки 84–87

```
86 Возвращает CreateTransformGizmo(InToolManager, UEditorInteractiveGizmoManager::TransformInstanceIdentifier(), nullptr)
```

<a id="sym-1033129"></a>

## UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 89 · function

```
UTransformGizmo * UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

Границы Ctags · строки 89–104

```
91 Если (!InToolManager)
93   Возвращает nullptr
96 Объявляет — const UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(InToolManager->GetPairedGizmoManager());
97 Если (!GizmoManager)
99   Возвращает nullptr
102 Объявляет — UInteractiveGizmo* Found = GizmoManager->FindGizmoByInstanceIdentifier(UEditorInteractiveGizmoManager::TransformInstanceIdentifier());
103 Возвращает Cast<UTransformGizmo>(Found)
```

<a id="sym-1033130"></a>

## UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 106 · function

```
void UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

Границы Ctags · строки 106–124

```
108 Если (!InToolManager)
110   Завершает вызов без значения
113 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(InToolManager->GetPairedGizmoManager());
114 Если (!GizmoManager)
116   Завершает вызов без значения
119 Объявляет — UInteractiveGizmo* Found = GizmoManager->FindGizmoByInstanceIdentifier(UEditorInteractiveGizmoManager::TransformInstanceIdentifier());
120 Если (Found)
122   Вызывает GizmoManager->DestroyGizmo(Found)
```

<a id="sym-1033131"></a>

## UEditorTransformGizmoContextObject::RegisterGizmosWithManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 126 · function

```
void UEditorTransformGizmoContextObject::RegisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

AST · строки 126–150

```
128 Если (ensure(!bGizmosRegistered) == false)
130   Завершает вызов без значения
133 Вызывает InToolManager->GetContextObjectStore()->AddContextObject(this)
135 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(InToolManager->GetPairedGizmoManager());
136 Если (ensure(GizmoManager))
138   Если (UEditorInteractiveGizmoSubsystem* GizmoSubsystem = GEditor->GetEditorSubsystem<UEditorInteractiveGizmoSubsystem>())
140     Вызывает GizmoManager->RegisterGizmoType(UEditorInteractiveGizmoManager::TransformBuilderIdentifier(), GizmoSubsystem->GetTransformGizmoBuilder())
142   Иначе
144     Объявляет — UEditorTransformGizmoBuilder* GizmoBuilder = NewObject<UEditorTransformGizmoBuilder>(this);
145     Вызывает GizmoManager->RegisterGizmoType(UEditorInteractiveGizmoManager::TransformBuilderIdentifier(), GizmoBuilder)
149 Записывает в bGizmosRegistered значение true
```

<a id="sym-1033132"></a>

## UEditorTransformGizmoContextObject::UnregisterGizmosWithManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 152 · function

```
void UEditorTransformGizmoContextObject::UnregisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

AST · строки 152–162

```
154 Вызывает ensure(bGizmosRegistered)
156 Вызывает InToolManager->GetContextObjectStore()->RemoveContextObject(this)
158 Объявляет — UInteractiveGizmoManager* GizmoManager = InToolManager->GetPairedGizmoManager();
159 Вызывает GizmoManager->DeregisterGizmoType(UEditorInteractiveGizmoManager::TransformBuilderIdentifier())
161 Записывает в bGizmosRegistered значение false
```

<a id="sym-1033133"></a>

## UEditorTransformGizmoContextObject::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 164 · function

```
void UEditorTransformGizmoContextObject::Initialize(FEditorModeTools * InModeTools)
```

AST · строки 164–174

```
166 Если (ensure(InModeTools && !ModeTools))
168   Записывает в ModeTools значение InModeTools
169   Вызывает InitializeGizmoManagerBinding()
171   Записывает в DataBinder значение MakeShared<FEditorTransformGizmoDataBinder>()
172   Вызывает DataBinder->BindToGizmoContextObject(this)
```

<a id="sym-1033134"></a>

## UEditorTransformGizmoContextObject::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 176 · function

```
void UEditorTransformGizmoContextObject::Shutdown()
```

AST · строки 176–191

```
178 Если (ensure(DataBinder))
180   Вызывает DataBinder.Reset()
183 Если (ensure(ModeTools))
185   Вызывает UpdateGizmo({})
186   Вызывает RemoveViewportsBinding()
187   Вызывает RemoveGizmoManagerBinding()
189   Записывает в ModeTools значение nullptr
```

<a id="sym-1033135"></a>

## UEditorTransformGizmoContextObject::CreateTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 193 · function

```
UTransformGizmo * UEditorTransformGizmoContextObject::CreateTransformGizmo(UEditorInteractiveGizmoManager * InGizmoManager,const FString & InInstanceIdentifier,void * InOwner) const
```

AST · строки 193–215

```
196 Если (!InGizmoManager)
198   Возвращает nullptr
201 Объявляет — UTransformGizmo* NewGizmo = Cast<UTransformGizmo>( InGizmoManager->CreateGizmo( UEditorInteractiveGizmoManager::TransformBuilderIdentifier(), InInstanceIdentifier, InOwner) );
204 Если (ensure(NewGizmo))
206   Вызывает OnGizmoCreated.Broadcast(NewGizmo)
207   Вызывает InGizmoManager->OnGizmosParametersChangedDelegate().AddUObject(NewGizmo, &UTransformGizmo::OnParametersChanged)
208   Если (InGizmoManager->GetDefaultGizmosParameters())
210     Вызывает NewGizmo->OnParametersChanged(*InGizmoManager->GetDefaultGizmosParameters())
214 Возвращает NewGizmo
```

<a id="sym-1033136"></a>

## UEditorTransformGizmoContextObject::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 217 · function

```
FEditorModeTools * UEditorTransformGizmoContextObject::GetModeTools() const
```

AST · строки 217–220

```
219 Возвращает ModeTools
```

<a id="sym-1033137"></a>

## UEditorTransformGizmoContextObject::OnGizmoCreatedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 222 · function

```
UEditorTransformGizmoContextObject::FOnGizmoCreated & UEditorTransformGizmoContextObject::OnGizmoCreatedDelegate()
```

Границы Ctags · строки 222–225

```
224 Возвращает OnGizmoCreated
```

<a id="sym-1033138"></a>

## UEditorTransformGizmoContextObject::UpdateGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 227 · function

```
void UEditorTransformGizmoContextObject::UpdateGizmo(const TArray<FEditorViewportClient * > & InViewportClients) const
```

AST · строки 227–277

```
229 Если (!ModeTools)
231   Завершает вызов без значения
235 Объявляет — const TArray<FEditorViewportClient*> ViewportClients = InViewportClients.FilterByPredicate([this](const FEditorViewportClient* ViewportClient) { return ViewportClient && ViewportClient->GetModeTools() == ModeTools; });
241 Если (ViewportClients.IsEmpty())
243   Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext();
244   Объявляет — const TObjectPtr<UInteractiveToolManager> ToolManager = ToolsContext->ToolManager;
245   Вызывает UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo(ToolManager)
246   Завершает вызов без значения
251 Объявляет — const bool bIsFocusStillAvailable = ViewportClients.Contains(ModeTools->GetFocusedViewportClient());
252 Если (!bIsFocusStillAvailable)
254   Объявляет — const int32 Index = ViewportClients.IndexOfByPredicate([](const FEditorViewportClient* ViewportClient) { return ViewportClient->IsVisible(); });
258   Если (Index != INDEX_NONE)
260     Вызывает ModeTools->ReceivedFocus(ViewportClients[Index], ViewportClients[Index]->Viewport)
264 Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext();
265 Объявляет — const TObjectPtr<UInteractiveToolManager> ToolManager = ToolsContext->ToolManager;
267 Если (UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(ToolManager))
269   Завершает вызов без значения
273 Если (UTransformGizmo* TransformGizmo = UE::EditorTransformGizmoUtil::GetDefaultTransformGizmo(ToolManager))
275   Вызывает TransformGizmo->SetVisibility(!ModeTools->IsModeActive(FBuiltinEditorModes::EM_Default) ? ModeTools->UsesViewportITF() : false)
```

<a id="sym-1033139"></a>

## UEditorTransformGizmoContextObject::UpdateGizmo::__anond3d36bfc0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 236 · function

```
UEditorTransformGizmoContextObject::UpdateGizmo::__anond3d36bfc0102(const FEditorViewportClient* ViewportClient)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
237 Возвращает ViewportClient && ViewportClient->GetModeTools() == ModeTools
```

<a id="sym-1033140"></a>

## UEditorTransformGizmoContextObject::UpdateGizmo::__anond3d36bfc0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 255 · function

```
UEditorTransformGizmoContextObject::UpdateGizmo::__anond3d36bfc0202(const FEditorViewportClient* ViewportClient)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает ViewportClient->IsVisible()
```

<a id="sym-1033141"></a>

## UEditorTransformGizmoContextObject::SetGizmosEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 279 · function

```
void UEditorTransformGizmoContextObject::SetGizmosEnabled(bool bInEnabled)
```

AST · строки 279–300

```
281 Если (!bInEnabled)
284   Если (ModeTools->GetCoordSystem() > COORD_Local)
286     Вызывает ModeTools->SetCoordSystem(COORD_Local)
290   Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext();
291   Объявляет — const TObjectPtr<UInteractiveToolManager> ToolManager = ToolsContext->ToolManager;
292   Вызывает UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo(ToolManager)
294   Вызывает RemoveViewportsBinding()
296   Завершает вызов без значения
299 Вызывает InitializeViewportsBinding()
```

<a id="sym-1033142"></a>

## UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 302 · function

```
void UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding()
```

AST · строки 302–352

```
304 Объявляет — auto OnGizmoVariableChanged = [this](const bool bUseNewTRSGizmos) { bool bEnableGizmos = bUseNewTRSGizmos; if (UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext()) { if (UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(ToolsContext->GizmoManager)) { // When the full context of the manager is available, rely on its state. // The setting to allow `NewTRSGizmo` may be on while a particular mode manager has disabled them. bEnableGizmos = GizmoManager->AreEditorGizmosAllowed(); } } SetGizmosEnabled(bEnableGizmos); };
322 Если (!UseNewGizmosChangedHandled.IsValid())
324   Записывает в UseNewGizmosChangedHandled значение UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().AddLambda(OnGizmoVariableChanged)
328 Вызывает OnGizmoVariableChanged(UEditorInteractiveGizmoManager::UsesNewTRSGizmos())
331 Объявляет — auto OnGizmosParametersChanged = [this](const FGizmosParameters& InParameters) { if (!InParameters.bEnableExplicit) { // reset the coordinate system if explicit mode is not supported if (ModeTools->GetCoordSystem() == COORD_Explicit) { ModeTools->SetCoordSystem(COORD_Local); } } };
343 Если (!GizmosParametersChangedHandle.IsValid())
345   Записывает в GizmosParametersChangedHandle значение UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate().AddLambda(OnGizmosParametersChanged)
348 Если (UEditorInteractiveGizmoManager::GetDefaultGizmosParameters())
350   Вызывает OnGizmosParametersChanged(*UEditorInteractiveGizmoManager::GetDefaultGizmosParameters())
```

<a id="sym-1033143"></a>

## UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding::__anond3d36bfc0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 305 · function

```
UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding::__anond3d36bfc0302(const bool bUseNewTRSGizmos)
```

Лямбда AST · строки 305–319

```
304 Захват лямбды — [this]
306 Объявляет — bool bEnableGizmos = bUseNewTRSGizmos;
308 Если (UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext())
310   Если (UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(ToolsContext->GizmoManager))
314     Записывает в bEnableGizmos значение GizmoManager->AreEditorGizmosAllowed()
318 Вызывает SetGizmosEnabled(bEnableGizmos)
```

<a id="sym-1033144"></a>

## UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding::__anond3d36bfc0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 332 · function

```
UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding::__anond3d36bfc0402(const FGizmosParameters& InParameters)
```

Лямбда AST · строки 332–341

```
331 Захват лямбды — [this]
333 Если (!InParameters.bEnableExplicit)
336   Если (ModeTools->GetCoordSystem() == COORD_Explicit)
338     Вызывает ModeTools->SetCoordSystem(COORD_Local)
```

<a id="sym-1033145"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 354 · function

```
void UEditorTransformGizmoContextObject::InitializeViewportsBinding()
```

AST · строки 354–412

```
356 Если (GEditor)
359   Объявляет — auto OnViewportClientsChanged = [this]() { const TArray<FEditorViewportClient*> ViewportClients = GEditor->GetAllViewportClients().FilterByPredicate([this](const FEditorViewportClient* ViewportClient) { return ViewportClient && ViewportClient->GetModeTools() == ModeTools; }); UpdateGizmo(ViewportClients); };
371   Если (!ViewportClientsChangedHandle.IsValid())
373     Записывает в ViewportClientsChangedHandle значение GEditor->OnViewportClientListChanged().AddLambda(OnViewportClientsChanged)
377   Вызывает OnViewportClientsChanged()
379   Объявляет — auto OnLevelViewportClientsChanged = [this]() { if (!ModeTools) { return; } const bool bIsLevelViewportClient = GEditor->GetLevelViewportClients().ContainsByPredicate([this](const FLevelEditorViewportClient* ViewportClient) { return ViewportClient && ViewportClient->GetModeTools() == ModeTools; }); if (bIsLevelViewportClient) { // ensure level default mode ModeTools->RemoveDefaultMode(FAssetEdModes::EM_AssetDefault); ModeTools->AddDefaultMode(FBuiltinEditorModes::EM_Default); if (ModeTools->IsModeActive(FAssetEdModes::EM_AssetDefault)) { ModeTools->DeactivateMode(FAssetEdModes::EM_AssetDefault); ModeTools->ActivateMode(FBuiltinEditorModes::EM_Default); } } };
406   Если (!LevelViewportClientsChangedHandle.IsValid())
408     Записывает в LevelViewportClientsChangedHandle значение GEditor->OnLevelViewportClientListChanged().AddLambda(OnLevelViewportClientsChanged)
410   Вызывает OnLevelViewportClientsChanged()
```

<a id="sym-1033146"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 360 · function

```
UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0502()
```

Лямбда AST · строки 360–368

```
359 Захват лямбды — [this]
361 Объявляет — const TArray<FEditorViewportClient*> ViewportClients = GEditor->GetAllViewportClients().FilterByPredicate([this](const FEditorViewportClient* ViewportClient) { return ViewportClient && ViewportClient->GetModeTools() == ModeTools; });
367 Вызывает UpdateGizmo(ViewportClients)
```

<a id="sym-1033147"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0502::__anond3d36bfc0602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 363 · function

```
UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0502::__anond3d36bfc0602(const FEditorViewportClient* ViewportClient)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this]
364 Возвращает ViewportClient && ViewportClient->GetModeTools() == ModeTools
```

<a id="sym-1033148"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 380 · function

```
UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0702()
```

Лямбда AST · строки 380–404

```
379 Захват лямбды — [this]
381 Если (!ModeTools)
383   Завершает вызов без значения
386 Объявляет — const bool bIsLevelViewportClient = GEditor->GetLevelViewportClients().ContainsByPredicate([this](const FLevelEditorViewportClient* ViewportClient) { return ViewportClient && ViewportClient->GetModeTools() == ModeTools; });
392 Если (bIsLevelViewportClient)
395   Вызывает ModeTools->RemoveDefaultMode(FAssetEdModes::EM_AssetDefault)
396   Вызывает ModeTools->AddDefaultMode(FBuiltinEditorModes::EM_Default)
398   Если (ModeTools->IsModeActive(FAssetEdModes::EM_AssetDefault))
400     Вызывает ModeTools->DeactivateMode(FAssetEdModes::EM_AssetDefault)
401     Вызывает ModeTools->ActivateMode(FBuiltinEditorModes::EM_Default)
```

<a id="sym-1033149"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0702::__anond3d36bfc0802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 388 · function

```
UEditorTransformGizmoContextObject::InitializeViewportsBinding::__anond3d36bfc0702::__anond3d36bfc0802(const FLevelEditorViewportClient* ViewportClient)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [this]
389 Возвращает ViewportClient && ViewportClient->GetModeTools() == ModeTools
```

<a id="sym-1033150"></a>

## UEditorTransformGizmoContextObject::RemoveGizmoManagerBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 414 · function

```
void UEditorTransformGizmoContextObject::RemoveGizmoManagerBinding()
```

AST · строки 414–427

```
416 Если (UseNewGizmosChangedHandled.IsValid())
418   Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().Remove(UseNewGizmosChangedHandled)
419   Вызывает UseNewGizmosChangedHandled.Reset()
422 Если (GizmosParametersChangedHandle.IsValid())
424   Вызывает UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate().Remove(GizmosParametersChangedHandle)
425   Вызывает GizmosParametersChangedHandle.Reset()
```

<a id="sym-1033151"></a>

## UEditorTransformGizmoContextObject::RemoveViewportsBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformGizmoUtil.cpp, строка 429 · function

```
void UEditorTransformGizmoContextObject::RemoveViewportsBinding()
```

AST · строки 429–448

```
431 Если (ViewportClientsChangedHandle.IsValid())
433   Если (ensure(GEditor))
435     Вызывает GEditor->OnViewportClientListChanged().Remove(ViewportClientsChangedHandle)
437   Вызывает ViewportClientsChangedHandle.Reset()
440 Если (LevelViewportClientsChangedHandle.IsValid())
442   Если (ensure(GEditor))
444     Вызывает GEditor->OnLevelViewportClientListChanged().Remove(LevelViewportClientsChangedHandle)
446   Вызывает LevelViewportClientsChangedHandle.Reset()
```

<a id="sym-1033152"></a>

## UEditorTransformProxy::UEditorTransformProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 23 · function

```
UEditorTransformProxy::UEditorTransformProxy()
```

AST · строки 23–26

```
25 Записывает в ViewportInteraction значение NewObject<UTypedElementViewportInteraction>()
```

<a id="sym-1033153"></a>

## UEditorTransformProxy::GetTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 28 · function

```
FTransform UEditorTransformProxy::GetTransform() const
```

AST · строки 28–42

```
30 Если (const FEditorViewportClient* ViewportClient = GetViewportClient())
32   Объявляет — const FQuat Rotation(ViewportClient->GetWidgetCoordSystem());
33   Объявляет — const FVector Location = ViewportClient->GetWidgetLocation();
34   Объявляет — const FVector Scale( bUseLegacyWidgetScale ? FVector(WeakContext->GetModeTools()->GetWidgetScale()) : SharedTransform.GetScale3D());
38   Возвращает FTransform(Rotation, Location, Scale)
41 Возвращает FTransform::Identity
```

<a id="sym-1033154"></a>

## UEditorTransformProxy::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 44 · function

```
void UEditorTransformProxy::BeginTransformEditSequence()
```

AST · строки 44–54

```
46 Вызывает Super::BeginTransformEditSequence()
48 Если (!bUseLegacyWidgetScale)
50   Вызывает UpdateSharedTransform()
53 Записывает в InitialSharedTransform значение SharedTransform
```

<a id="sym-1033155"></a>

## UEditorTransformProxy::InputTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 56 · function

```
void UEditorTransformProxy::InputTranslateDelta(const FVector & InDeltaTranslate,EAxisList::Type InAxisList)
```

AST · строки 56–75

```
58 Если (InDeltaTranslate.IsNearlyZero(UE_DOUBLE_SMALL_NUMBER))
60   Завершает вызов без значения
63 Если (FEditorViewportClient* ViewportClient = GetViewportClient())
65   Объявляет — FVector Translate = InDeltaTranslate;
66   Объявляет — FRotator Rot = FRotator::ZeroRotator;
67   Объявляет — FVector Scale = FVector::ZeroVector;
70   Вызывает ViewportClient->SetCurrentWidgetAxis(InAxisList)
71   Вызывает ViewportClient->InputWidgetDelta(ViewportClient->Viewport, InAxisList, Translate, Rot, Scale)
72   Вызывает OnTransformChanged.Broadcast(this, FTransform(Rot, Translate, Scale))
73   Вызывает ViewportClient->SetCurrentWidgetAxis(EAxisList::None)
```

<a id="sym-1033156"></a>

## UEditorTransformProxy::InputScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 77 · function

```
void UEditorTransformProxy::InputScaleDelta(const FVector & InDeltaScale,EAxisList::Type InAxisList)
```

AST · строки 77–102

```
79 Если (InDeltaScale.IsNearlyZero(UE_DOUBLE_SMALL_NUMBER))
81   Завершает вызов без значения
84 Если (FEditorViewportClient* ViewportClient = GetViewportClient())
86   Объявляет — FVector Translate = FVector::ZeroVector;
87   Объявляет — FRotator Rot = FRotator::ZeroRotator;
88   Объявляет — FVector Scale = InDeltaScale;
91   Вызывает ViewportClient->SetCurrentWidgetAxis(InAxisList)
92   Вызывает ViewportClient->InputWidgetDelta(ViewportClient->Viewport, InAxisList, Translate, Rot, Scale)
93   Вызывает OnTransformChanged.Broadcast(this, FTransform(Rot, Translate, Scale))
94   Вызывает ViewportClient->SetCurrentWidgetAxis(EAxisList::None)
96   Если (!bUseLegacyWidgetScale)
99     Вызывает UpdateSharedTransform()
```

<a id="sym-1033157"></a>

## UEditorTransformProxy::InputRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 104 · function

```
void UEditorTransformProxy::InputRotateDelta(const FRotator & InDeltaRotate,EAxisList::Type InAxisList)
```

AST · строки 104–123

```
106 Если (InDeltaRotate.IsNearlyZero(UE_DOUBLE_SMALL_NUMBER))
108   Завершает вызов без значения
111 Если (FEditorViewportClient* ViewportClient = GetViewportClient())
113   Объявляет — FVector Translate = FVector::ZeroVector;
114   Объявляет — FRotator Rot = InDeltaRotate;
115   Объявляет — FVector Scale = FVector::ZeroVector;
118   Вызывает ViewportClient->SetCurrentWidgetAxis(InAxisList)
119   Вызывает ViewportClient->InputWidgetDelta(ViewportClient->Viewport, InAxisList, Translate, Rot, Scale)
120   Вызывает OnTransformChanged.Broadcast(this, FTransform(Rot, Translate, Scale))
121   Вызывает ViewportClient->SetCurrentWidgetAxis(EAxisList::None)
```

<a id="sym-1033158"></a>

## UEditorTransformProxy::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 125 · function

```
UEditorTransformProxy * UEditorTransformProxy::CreateNew(const UEditorTransformGizmoContextObject * InContext,IAssetEditorContextInterface * InAssetEditorContext)
```

AST · строки 125–138

```
127 Объявляет — UEditorTransformProxy* NewProxy = NewObject<UEditorTransformProxy>();
128 Записывает в NewProxy->WeakContext значение InContext
129 Записывает в NewProxy->WeakAssetEditorContext значение InAssetEditorContext
131 Если (!NewProxy->bUseLegacyWidgetScale)
133   Вызывает NewProxy->UpdateSharedTransform()
134   Записывает в NewProxy->InitialSharedTransform значение NewProxy->SharedTransform
137 Возвращает NewProxy
```

<a id="sym-1033159"></a>

## UEditorTransformProxy::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 140 · function

```
UEditorTransformProxy * UEditorTransformProxy::CreateNew(const UEditorTransformGizmoContextObject * InContext)
```

Возвращает результат CreateNew с аргументами InContext, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает CreateNew(InContext, nullptr)
```

<a id="sym-1033160"></a>

## UEditorTransformProxy::UpdateSharedTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 145 · function

```
void UEditorTransformProxy::UpdateSharedTransform()
```

AST · строки 145–153

```
147 Объявляет — const FTypedElementListConstRef ElementsToManipulate = GetElementsToManipulate();
149 Объявляет — FVector ElementScale = FVector::OneVector;
150 Вызывает ViewportInteraction->GetScaleForGizmo(ElementsToManipulate, ElementScale)
152 Вызывает SharedTransform.SetScale3D(ElementScale)
```

<a id="sym-1033161"></a>

## UEditorTransformProxy::GetElementsToManipulate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 155 · function

```
FTypedElementListConstRef UEditorTransformProxy::GetElementsToManipulate() const
```

AST · строки 155–174

```
157 Если (IAssetEditorContextInterface* StrongAssetEditorContext = WeakAssetEditorContext.Get())
160   Объявляет — FTypedElementListRef ElementsToManipulate = UEditorElementSubsystem::GetEditorNormalizedSelectionSet(*StrongAssetEditorContext->GetSelectionSet());
161   Если (const FEditorViewportClient* ViewportClient = GetViewportClient())
163     Объявляет — const UE::Widget::EWidgetMode WidgetMode = ViewportClient->GetWidgetMode();
164     Объявляет — const bool bIsSimulateInEditorViewport = ViewportClient->IsSimulateInEditorViewport();
166     Вызывает UEditorElementSubsystem::GetEditorManipulableElements(ElementsToManipulate, WidgetMode, bIsSimulateInEditorViewport ? GEditor->PlayWorld : GEditor->EditorWorld)
169   Возвращает ElementsToManipulate
172 Объявляет — FTypedElementListConstRef EmptyElements = UTypedElementRegistry::GetInstance()->CreateElementList();
173 Возвращает EmptyElements
```

<a id="sym-1033162"></a>

## UEditorTransformProxy::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 176 · function

```
FEditorViewportClient * UEditorTransformProxy::GetViewportClient() const
```

AST · строки 176–183

```
178 Если (WeakContext.IsValid() && WeakContext->GetModeTools())
180   Возвращает WeakContext->GetModeTools()->GetFocusedViewportClient()
182 Возвращает GLevelEditorModeTools().GetFocusedViewportClient()
```

<a id="sym-1033163"></a>

## UEditorTransformProxy::SetCurrentAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 185 · function

```
void UEditorTransformProxy::SetCurrentAxis(const EAxisList::Type InAxisList) const
```

AST · строки 185–191

```
187 Если (FEditorViewportClient* ViewportClient = GetViewportClient())
189   Вызывает ViewportClient->SetCurrentWidgetAxis(InAxisList)
```

<a id="sym-1033164"></a>

## UEditorTransformProxy::SetUseLegacyWidgetScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/EditorTransformProxy.cpp, строка 193 · function

```
void UEditorTransformProxy::SetUseLegacyWidgetScale(const bool bInUseLegacyWidgetScale)
```

AST · строки 193–204

```
195 Если (bUseLegacyWidgetScale != bInUseLegacyWidgetScale)
197   Записывает в bUseLegacyWidgetScale значение bInUseLegacyWidgetScale
199   Если (!bUseLegacyWidgetScale)
201     Вызывает UpdateSharedTransform()
```

<a id="sym-1033165"></a>

## UGizmoElementDashedLine::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 12 · function

```
void UGizmoElementDashedLine::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 12–112

```
14 Если (!ensure(RenderAPI))
16   Завершает вызов без значения
19 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
20 Объявляет — const bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Base, CurrentRenderState);
22 Если (bVisibleViewDependent)
24   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
26     Если (FMath::IsNearlyZero(CurrentRenderState.PixelToWorldScale))
28       Завершает вызов без значения
31     Объявляет — const double ScaledLength = Length / CurrentRenderState.PixelToWorldScale;
34     Если (FMath::IsNearlyZero(ScaledLength))
36       Завершает вызов без значения
39     Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromZ(Direction).ToQuat();
40     Объявляет — const double HalfLength = ScaledLength * 0.5;
41     Объявляет — const FVector OriginOffset = Direction * HalfLength;
43     Объявляет — const FTransform RenderLocalToWorldTransform = FTransform(Rotation, OriginOffset) * CurrentRenderState.LocalToWorldTransform;
47     Объявляет — FMatrix RenderLocalToWorldMatrix = RenderLocalToWorldTransform.ToMatrixWithScale();
48     Записывает в RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix * CurrentRenderState.SafeFlattenMatrix()
49     Вызывает RenderLocalToWorldMatrix.SetOrigin(RenderLocalToWorldTransform.GetTranslation())
51     Объявляет — const FVector WorldOrigin = CurrentRenderState.LocalToWorldTransform.GetLocation();
52     Объявляет — const FVector WorldDirection = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Direction);
53     Объявляет — const double WorldLength = ScaledLength * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
56     Объявляет — FVector ScreenStartPoint, ScreenEndPoint;
57     Объявляет — double LineFractionInView = 1.0;
58     Объявляет — double WorldStartFraction = 0.0;
60     Вызывает GizmoMath::GetScreenSpaceLineStartEnd( RenderAPI->GetSceneView(), WorldOrigin, WorldDirection, WorldLength, ScreenStartPoint, ScreenEndPoint, LineFractionInView, WorldStartFraction )
64     Объявляет — GizmoMath::FDashLineSettings DashLineSettings;
65     Записывает в DashLineSettings.MaterialInterface значение UseMaterial
66     Записывает в DashLineSettings.Radius значение GetLineThickness()
67     Записывает в DashLineSettings.Color значение CurrentRenderState.GetCurrentVertexColor().ToFColor(true)
68     Записывает в DashLineSettings.RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix
69     Записывает в DashLineSettings.DashGapLength значение DashGapLength
70     Записывает в DashLineSettings.DashLength значение DashLength
71     Записывает в DashLineSettings.ScreenStartPoint значение ScreenStartPoint
72     Записывает в DashLineSettings.ScreenEndPoint значение ScreenEndPoint
73     Записывает в DashLineSettings.ScaledLength значение ScaledLength
74     Записывает в DashLineSettings.LineFractionInView значение LineFractionInView
75     Записывает в DashLineSettings.WorldStartFraction значение WorldStartFraction
76     Записывает в DashLineSettings.NumSides значение 3
78     Если (bScreenSpaceLine)
81       Записывает в DashLineSettings.TotalLength значение FVector2D::Distance(FVector2D(ScreenStartPoint), FVector2D(ScreenEndPoint))
82       Записывает в DashLineSettings.ParamToWorldFunction значение [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z](const double& InParam) { // Converts a screen-space fraction (0-1) to a world-space fraction (0-1), so that, for example, // the mid-point will appear to correctly to the viewer even if it's not the actual world-space mid-point. // Clamp screen fraction to normalized range const double ClampedParam = FMath::Clamp(InParam, 0.0, 1.0); return (ClampedParam * StartDepth) / (((1.0 - ClampedParam) * EndDepth) + (ClampedParam * StartDepth)); }
94       Записывает в DashLineSettings.ParamToRadiusScaleFunction значение [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z](const double& InParam) { return GizmoMath::GetPixelToWorldScaleAtScreenFraction(StartDepth, EndDepth, InParam); }
100       Вызывает GizmoMath::BuildDashedLine(RenderAPI->GetPrimitiveDrawInterface(), DashLineSettings)
102     Иначе
104       Записывает в DashLineSettings.TotalLength значение ScaledLength * LineFractionInView
105       Записывает в DashLineSettings.ParamToWorldFunction значение [](const double& InParam) { return InParam; }
106       Записывает в DashLineSettings.ParamToRadiusScaleFunction значение [](const double&) { return 1.0; }
108       Вызывает GizmoMath::BuildDashedLine(RenderAPI->GetPrimitiveDrawInterface(), DashLineSettings)
```

<a id="sym-1033166"></a>

## UGizmoElementDashedLine::Render::__anon6faf78d60102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 84 · function

```
UGizmoElementDashedLine::Render::__anon6faf78d60102(const double& InParam)
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z]
89 Объявляет — const double ClampedParam = FMath::Clamp(InParam, 0.0, 1.0);
91 Возвращает (ClampedParam * StartDepth) / (((1.0 - ClampedParam) * EndDepth) + (ClampedParam * StartDepth))
```

<a id="sym-1033167"></a>

## UGizmoElementDashedLine::Render::__anon6faf78d60202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 96 · function

```
UGizmoElementDashedLine::Render::__anon6faf78d60202(const double& InParam)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z]
97 Возвращает GizmoMath::GetPixelToWorldScaleAtScreenFraction(StartDepth, EndDepth, InParam)
```

<a id="sym-1033168"></a>

## UGizmoElementDashedLine::Render::__anon6faf78d60302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 105 · function

```
UGizmoElementDashedLine::Render::__anon6faf78d60302(const double& InParam)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает InParam
```

<a id="sym-1033169"></a>

## UGizmoElementDashedLine::Render::__anon6faf78d60402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 106 · function

```
UGizmoElementDashedLine::Render::__anon6faf78d60402(const double&)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает 1.0
```

<a id="sym-1033170"></a>

## UGizmoElementDashedLine::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 114 · function

```
FInputRayHit UGizmoElementDashedLine::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 114–147

```
116 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
117 Объявляет — const bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Base, CurrentLineTraceState);
119 Если (bHittableViewDependent)
121   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
123   Объявляет — const FVector WorldStart = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
124   Объявляет — const FVector LocalEnd = Direction * Length;
125   Объявляет — const FVector WorldEnd = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(LocalEnd);
127   Объявляет — const FRay Ray(RayOrigin, RayDirection);
128   Объявляет — const FVector RayB = Ray.Origin + Ray.Direction * 100000.0f;
130   Объявляет — FVector HitPointA = Ray.Origin;
131   Объявляет — FVector HitPointB = WorldStart;
132   Вызывает FMath::SegmentDistToSegmentSafe(Ray.Origin, RayB, WorldStart, WorldEnd, HitPointA, HitPointB)
133   Если (HitPointA.Equals(Ray.Origin))
136     Возвращает FInputRayHit()
139   Объявляет — const double HitDepth = FVector::Distance(HitPointA, HitPointB);
140   Если (HitDepth < PixelHitThresholdAdjust)
142     Возвращает MakeRayHit(HitDepth, OutLineTraceOutput)
146 Возвращает FInputRayHit()
```

<a id="sym-1033171"></a>

## UGizmoElementDashedLine::SetBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 149 · function

```
void UGizmoElementDashedLine::SetBase(FVector InBase)
```

Выполняет присваивание Base из InBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в Base значение InBase
```

<a id="sym-1033172"></a>

## UGizmoElementDashedLine::GetBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 154 · function

```
FVector UGizmoElementDashedLine::GetBase() const
```

AST · строки 154–157

```
156 Возвращает Base
```

<a id="sym-1033173"></a>

## UGizmoElementDashedLine::SetLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 159 · function

```
void UGizmoElementDashedLine::SetLength(const float & InLength)
```

Выполняет присваивание Length из InLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в Length значение InLength
```

<a id="sym-1033174"></a>

## UGizmoElementDashedLine::GetLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 164 · function

```
float UGizmoElementDashedLine::GetLength() const
```

AST · строки 164–167

```
166 Возвращает Length
```

<a id="sym-1033175"></a>

## UGizmoElementDashedLine::SetDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 169 · function

```
void UGizmoElementDashedLine::SetDirection(const FVector & InDirection)
```

AST · строки 169–172

```
171 Записывает в Direction значение InDirection.GetSafeNormal()
```

<a id="sym-1033176"></a>

## UGizmoElementDashedLine::GetDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 174 · function

```
FVector UGizmoElementDashedLine::GetDirection() const
```

AST · строки 174–177

```
176 Возвращает Direction
```

<a id="sym-1033177"></a>

## UGizmoElementDashedLine::SetDashParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 179 · function

```
void UGizmoElementDashedLine::SetDashParameters(const float InDashLength,const TOptional<float> & InGapLength)
```

AST · строки 179–183

```
181 Записывает в DashLength значение InDashLength
182 Записывает в DashGapLength значение InGapLength.Get(InDashLength)
```

<a id="sym-1033178"></a>

## UGizmoElementDashedLine::GetDashParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.cpp, строка 185 · function

```
void UGizmoElementDashedLine::GetDashParameters(float & OutDashLength,float & OutGapLength) const
```

AST · строки 185–189

```
187 Записывает в OutDashLength значение DashLength
188 Записывает в OutGapLength значение DashGapLength
```

<a id="sym-1033179"></a>

## UGizmoElementDashedLine::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 22 · prototype

```
void UGizmoElementDashedLine::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033165)

Комментарий исходника

```
~ Begin UGizmoElementBase Interface.
```

<a id="sym-1033180"></a>

## UGizmoElementDashedLine::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 23 · prototype

```
FInputRayHit UGizmoElementDashedLine::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033170)

<a id="sym-1033181"></a>

## UGizmoElementDashedLine::SetBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 27 · prototype

```
void UGizmoElementDashedLine::SetBase(FVector InBase)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033171)

Комментарий исходника

```
Set the world-space base (start) location of the line.
```

<a id="sym-1033182"></a>

## UGizmoElementDashedLine::GetBase

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 30 · prototype

```
FVector UGizmoElementDashedLine::GetBase() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033172)

Комментарий исходника

```
Get the world-space base (start) location of the line.
```

<a id="sym-1033183"></a>

## UGizmoElementDashedLine::SetLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 33 · prototype

```
void UGizmoElementDashedLine::SetLength(const float & InLength)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033173)

Комментарий исходника

```
Set the length of the line in world units.
```

<a id="sym-1033184"></a>

## UGizmoElementDashedLine::GetLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 36 · prototype

```
float UGizmoElementDashedLine::GetLength() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033174)

Комментарий исходника

```
Get the length of the line in world units.
```

<a id="sym-1033185"></a>

## UGizmoElementDashedLine::SetDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 39 · prototype

```
void UGizmoElementDashedLine::SetDirection(const FVector & InDirection)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033175)

Комментарий исходника

```
Set the direction of the line (unit vector).
```

<a id="sym-1033186"></a>

## UGizmoElementDashedLine::GetDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 42 · prototype

```
FVector UGizmoElementDashedLine::GetDirection() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033176)

Комментарий исходника

```
Get the direction of the line.
```

<a id="sym-1033187"></a>

## UGizmoElementDashedLine::SetDashParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 49 · prototype

```
void UGizmoElementDashedLine::SetDashParameters(const float InDashLength=10.0f,const TOptional<float> & InGapLength=TOptional<float> ())
```

[Разбор связанной реализации](symbols-1034.md#sym-1033177)

Комментарий исходника

```
Set the dash pattern parameters.
@param InDashLength Length of each dash segment in world units.
@param InGapLength Length of each gap between dashes. Defaults to half of InDashLength if not specified.
```

<a id="sym-1033188"></a>

## UGizmoElementDashedLine::GetDashParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementDashedLine.h, строка 52 · prototype

```
void UGizmoElementDashedLine::GetDashParameters(float & OutDashLength,float & OutGapLength) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033178)

Комментарий исходника

```
Get the current dash and gap lengths.
```

<a id="sym-1033189"></a>

## UGizmoElementGimbal::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementGimbal.cpp, строка 9 · function

```
void UGizmoElementGimbal::Render(IToolsContextRenderAPI * InRenderAPI,const FRenderTraversalState & InRenderState)
```

AST · строки 9–39

```
11 Объявляет — using namespace UE::GizmoRotationUtil;
13 Если (Elements.Num() != 3)
15   Завершает вызов без значения
18 Объявляет — FRenderTraversalState CurrentRenderState(InRenderState);
19 Объявляет — const bool bVisible = UpdateRenderState(InRenderAPI, FVector::ZeroVector, CurrentRenderState);
20 Если (!bVisible)
22   Завершает вызов без значения
26 Объявляет — FRotationDecomposition Decomposition;
27 Вызывает DecomposeRotations(CurrentRenderState.LocalToWorldTransform, RotationContext, Decomposition)
29 Объявляет — int32 Index = 0;
30 Перебор — for (UGizmoElementBase* Element : Elements)
32   Вызывает CurrentRenderState.LocalToWorldTransform.SetRotation(Decomposition.R[Index++])
34   Если (Element)
36     Вызывает Element->Render(InRenderAPI, CurrentRenderState)
```

<a id="sym-1033190"></a>

## UGizmoElementGimbal::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementGimbal.cpp, строка 41 · function

```
FInputRayHit UGizmoElementGimbal::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 41–80

```
43 Объявляет — using namespace UE::GizmoRotationUtil;
45 Объявляет — FInputRayHit Hit;
46 Если (Elements.Num() != 3)
48   Возвращает Hit
51 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
52 Объявляет — const bool bHittable = UpdateLineTraceState(ViewContext, FVector::ZeroVector, CurrentLineTraceState);
54 Если (!bHittable)
56   Возвращает Hit
60 Объявляет — FRotationDecomposition Decomposition;
61 Вызывает DecomposeRotations(CurrentLineTraceState.LocalToWorldTransform, RotationContext, Decomposition)
63 Объявляет — int32 Index = 0;
64 Перебор — for (UGizmoElementBase* Element : Elements)
66   Вызывает CurrentLineTraceState.LocalToWorldTransform.SetRotation(Decomposition.R[Index++])
67   Если (Element)
69     Объявляет — FLineTraceOutput NewLineTraceOutput;
70     Объявляет — FInputRayHit NewHit = Element->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, NewLineTraceOutput);
71     Если (!Hit.bHit || NewHit.HitDepth < Hit.HitDepth)
73       Записывает в OutLineTraceOutput значение NewLineTraceOutput
74       Записывает в Hit значение NewHit
79 Возвращает Hit
```

<a id="sym-1033191"></a>

## UGizmoElementGimbal::Add

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementGimbal.cpp, строка 82 · function

```
void UGizmoElementGimbal::Add(UGizmoElementBase * InElement)
```

AST · строки 82–88

```
84 Если (Elements.Num() < 3)
86   Вызывает UGizmoElementGroup::Add(InElement)
```

<a id="sym-1033192"></a>

## FGizmoElementRotateAxisStyle::FGizmoElementRotateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotate.cpp, строка 7 · function

```
FGizmoElementRotateAxisStyle::FGizmoElementRotateAxisStyle()
```

Выполняет присваивание PixelHitDistanceThreshold из 10.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в PixelHitDistanceThreshold значение 10.0f
```

<a id="sym-1033193"></a>

## FGizmoElementRotateArcballStyle::FGizmoElementRotateArcballStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotate.cpp, строка 12 · function

```
FGizmoElementRotateArcballStyle::FGizmoElementRotateArcballStyle()
```

AST · строки 12–17

```
14 Записывает в Colors.Default значение FLinearColor(0.9f, 0.9f, 0.9f, 0.1f)
15 Записывает в LineColors.Default значение (Colors.Default.GetValue() * 0.25f).CopyWithNewOpacity(1.0f)
16 Записывает в PixelHitDistanceThreshold значение 15.0f
```

<a id="sym-1033194"></a>

## FGizmoElementRotateInteraction::GetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotate.cpp, строка 19 · function

```
EAxisRotateMode::Type FGizmoElementRotateInteraction::GetRotateMode() const
```

AST · строки 19–32

```
21 Если (RotateMode.IsSet())
23   Возвращает RotateMode.GetValue()
26 Если (const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>())
28   Возвращает Settings->GizmosParameters.RotateMode
31 Возвращает GetDefaultRotateMode()
```

<a id="sym-1033195"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementRotateAxis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033196"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisLocals::GetTextOffsetFromCircle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 29 · function

```
FVector2d UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisLocals::GetTextOffsetFromCircle(const Geometry::FCircle2d & InCircle,const double InAngleOnCircle,const FBox2d & InTextBox)
```

AST · строки 29–43

```
31 Объявляет — FVector2d::FReal SinTheta = 0.0;
32 Объявляет — FVector2d::FReal CosTheta = 0.0;
33 Вызывает FMath::SinCos(&SinTheta, &CosTheta, InAngleOnCircle)
35 Объявляет — const FVector2d TextBoxSizeHalf = InTextBox.GetExtent();
38 Объявляет — const FVector2d TextOffset = FVector2d( InCircle.Center.X + CosTheta * InCircle.Radius + FMath::Sign(CosTheta) * TextBoxSizeHalf.Y, InCircle.Center.Y + (InCircle.Radius + TextBoxSizeHalf.X) * SinTheta);
42 Возвращает TextOffset
```

<a id="sym-1033197"></a>

## UGizmoElementRotateAxis::UGizmoElementRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 47 · function

```
UGizmoElementRotateAxis::UGizmoElementRotateAxis()
```

AST · строки 47–59

```
48 Инициализирует — : Axis() , NormalAxis() , SideAxis() , UpAxis() , DebugData()
54 Записывает в TextNumberFormattingOptions.AlwaysSign значение true
55 Записывает в TextNumberFormattingOptions.UseGrouping значение false
56 Записывает в TextNumberFormattingOptions.RoundingMode значение ERoundingMode::HalfFromZero
57 Записывает в TextNumberFormattingOptions.MinimumFractionalDigits значение 1
58 Записывает в TextNumberFormattingOptions.MaximumFractionalDigits значение 1
```

<a id="sym-1033198"></a>

## UGizmoElementRotateAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 61 · function

```
void UGizmoElementRotateAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 61–126

```
63 Если (!ensure(RenderAPI))
65   Завершает вызов без значения
69 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
70 Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
74   Записывает в DebugData.LastRenderTransform значение CurrentRenderState.LocalToWorldTransform
77   Вызывает ApplyUniformConstantScaleToTransform(CurrentRenderState.PixelToWorldScale, CurrentRenderState.LocalToWorldTransform)
79   Если (AxisRingElement)
81     Вызывает AxisRingElement->Render(RenderAPI, RenderState)
85 Если (bIsShowingDelta)
88   Объявляет — FRenderTraversalState DeltaRenderState(RenderState);
89   Если (UpdateDeltaRenderState(RenderAPI, FVector::ZeroVector, DeltaRenderState))
93     Записывает в DebugData.LastDeltaTransform значение DeltaRenderState.LocalToWorldTransform
96     Вызывает ApplyUniformConstantScaleToTransform(DeltaRenderState.PixelToWorldScale, DeltaRenderState.LocalToWorldTransform)
98     Объявляет — auto RenderDeltaElementWithState = [&](UGizmoElementBase* InElement, const FRenderTraversalState& InRenderState) { if (InElement) { InElement->Render(RenderAPI, InRenderState); } };
106     Объявляет — auto RenderDeltaElement = [&](UGizmoElementBase* InElement) { RenderDeltaElementWithState(InElement, DeltaRenderState); };
111     Вызывает RenderDeltaElement(DeltaArcElement)
113     Если (CurrentState.bShowCursor)
117       Объявляет — FRenderTraversalState CursorLineRenderState = DeltaRenderState;
118       Вызывает CursorLineRenderState.LocalToWorldTransform.SetRotation(FQuat::Identity)
119       Записывает в CursorLineRenderState.PixelToWorldScale значение CursorLineRenderState.LocalToWorldTransform.GetScale3D().X
120       Вызывает RenderDeltaElementWithState(OriginToCursorLineElement, CursorLineRenderState)
123     Вызывает RenderDeltaElement(OriginElement)
```

<a id="sym-1033199"></a>

## UGizmoElementRotateAxis::Render::__anon921374c90102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 99 · function

```
UGizmoElementRotateAxis::Render::__anon921374c90102(UGizmoElementBase* InElement, const FRenderTraversalState& InRenderState)
```

Лямбда AST · строки 99–104

```
98 Захват лямбды — [&]
100 Если (InElement)
102   Вызывает InElement->Render(RenderAPI, InRenderState)
```

<a id="sym-1033200"></a>

## UGizmoElementRotateAxis::Render::__anon921374c90202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 107 · function

```
UGizmoElementRotateAxis::Render::__anon921374c90202(UGizmoElementBase* InElement)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&]
108 Вызывает RenderDeltaElementWithState(InElement, DeltaRenderState)
```

<a id="sym-1033201"></a>

## UGizmoElementRotateAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 128 · function

```
void UGizmoElementRotateAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 128–140

```
130 Если (bIsShowingDelta)
132   Объявляет — FRenderTraversalState DeltaRenderState(RenderState);
133   Вызывает UpdateDeltaRenderState(RenderAPI, FVector::ZeroVector, DeltaRenderState)
135   Если (DeltaWidgetElement)
137     Вызывает DeltaWidgetElement->DrawHUD(Canvas, RenderAPI, DeltaRenderState)
```

<a id="sym-1033202"></a>

## UGizmoElementRotateAxis::SetViewAlignType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 142 · function

```
void UGizmoElementRotateAxis::SetViewAlignType(EGizmoElementViewAlignType InViewAlignType)
```

AST · строки 142–172

```
146 Объявляет — const bool bIsAxial = (InViewAlignType == EGizmoElementViewAlignType::Axial);
147 Если (!bIsAxial)
149   Вызывает Super::SetViewAlignType(InViewAlignType)
152 Если (AxisRingElement)
154   Вызывает AxisRingElement->SetViewAlignType(InViewAlignType)
157   Вызывает AxisRingElement->SetPartialEndAngle(bIsAxial ? UE_PI : UE_PI * 2.0f)
161 Если (!bIsAxial)
163   Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : std::initializer_list<TObjectPtr<UGizmoElementBase>>{ DeltaArcElement })
166     Если (Element)
168       Вызывает Element->SetViewAlignType(InViewAlignType)
```

<a id="sym-1033203"></a>

## UGizmoElementRotateAxis::SetViewAlignNormal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 174 · function

```
void UGizmoElementRotateAxis::SetViewAlignNormal(FVector InAxis)
```

AST · строки 174–187

```
179 Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : std::initializer_list<TObjectPtr<UGizmoElementBase>>{ AxisRingElement, DeltaArcElement })
182   Если (Element)
184     Вызывает Element->SetViewAlignNormal(InAxis)
```

<a id="sym-1033204"></a>

## UGizmoElementRotateAxis::SetViewAlignAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 189 · function

```
void UGizmoElementRotateAxis::SetViewAlignAxis(FVector InAxis)
```

AST · строки 189–202

```
194 Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : std::initializer_list<TObjectPtr<UGizmoElementBase>>{ AxisRingElement, DeltaArcElement })
197   Если (Element)
199     Вызывает Element->SetViewAlignAxis(InAxis)
```

<a id="sym-1033205"></a>

## UGizmoElementRotateAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 204 · function

```
const FGizmoElementRotateAxisStyle & UGizmoElementRotateAxis::GetStyle() const
```

Границы Ctags · строки 204–207

```
206 Возвращает Style
```

<a id="sym-1033206"></a>

## UGizmoElementRotateAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 209 · function

```
void UGizmoElementRotateAxis::SetStyle(const FGizmoElementRotateAxisStyle & InStyle)
```

AST · строки 209–213

```
211 Записывает в Style значение InStyle
212 Вызывает ApplyStyle()
```

<a id="sym-1033207"></a>

## UGizmoElementRotateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 215 · function

```
UE::Geometry::FFrame3d UGizmoElementRotateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

AST · строки 215–230

```
217 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
219 Если (Axis == EAxisList::Screen)
221   Возвращает MakeScreenAlignedPlane(InTransform.GetLocation(), InViewContext)
224 Возвращает MakeTransformedPlane( InTransform, InCoordinateSystem, NormalAxis, UpAxis, SideAxis)
```

<a id="sym-1033208"></a>

## UGizmoElementRotateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 232 · function

```
UE::Geometry::FFrame3d UGizmoElementRotateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const FRotationContext & InRotationContext,const EAxisList::Type InAxisList) const
```

AST · строки 232–257

```
234 Объявляет — UE::Geometry::FFrame3d Plane;
236 Если (InRotationContext.bUseExplicitRotator)
238   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
241   Объявляет — UE::GizmoRotationUtil::FRotationDecomposition Decomposition;
242   Вызывает DecomposeRotations(InTransform, InRotationContext, Decomposition)
244   Объявляет — FTransform LocationOnlyTransform = FTransform::Identity;
245   Вызывает LocationOnlyTransform.SetLocation(InTransform.GetLocation())
247   Записывает в Plane значение MakePlane(LocationOnlyTransform, InViewContext, InCoordinateSystem, Axis)
249   Вызывает Plane.Rotate(UE::Geometry::TQuaternion<double>(Decomposition.R[AxisIndex]))
251 Иначе
253   Записывает в Plane значение MakePlane(InTransform, InViewContext, InCoordinateSystem, Axis)
256 Возвращает Plane
```

<a id="sym-1033209"></a>

## UGizmoElementRotateAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 259 · function

```
void UGizmoElementRotateAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

AST · строки 259–425

```
261 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
263 Если (bIsShowingDelta || GetElementInteractionState() == EGizmoElementInteractionState::Selected)
265   Объявляет — FToolDataVisualizer Draw;
266   Вызывает Draw.BeginFrame(RenderAPI)
268   Объявляет — auto DrawAxis = [&](const FVector& InDirection, const FLinearColor& InColor) { Draw.DrawDirectionalArrow( DebugData.TransformStart.GetLocation(), DebugData.TransformStart.GetLocation() + (InDirection * 50), InDirection, InColor, 5.0f, 0.0f, false); };
280   Объявляет — auto DrawTransform = [&](const FTransform& InTransform, const float InAxisLength) { const FVector TransformX = InTransform.GetUnitAxis(EAxis::X); const FVector TransformY = InTransform.GetUnitAxis(EAxis::Y); const FVector TransformZ = InTransform.GetUnitAxis(EAxis::Z); Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformX * InAxisLength), TransformX, FLinearColor::Red, 5.0f, 0.0f, false); Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformY * InAxisLength), TransformY, FLinearColor::Green, 5.0f, 0.0f, false); Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformZ * InAxisLength), TransformZ, FLinearColor::Blue, 5.0f, 0.0f, false); };
314   Если (InSettings.bDrawCursorRay)
316     Вызывает Draw.DrawPoint(DebugData.HitPointStart, FLinearColor::Red, 15.0f, false)
317     Вызывает Draw.DrawPoint(DebugData.HitPointCurrent, FLinearColor::Blue, 17.0f, false)
320   Объявляет — constexpr bool bDrawCursorLocal = false;
321   Если (InSettings.bDrawCursor && bDrawCursorLocal)
323     Вызывает Draw.DrawLine(DebugData.HitPointCurrent, DebugData.HitPointCurrent + (DebugData.CursorDirection * 50))
327   Если (InSettings.bDrawElementTransform)
329     Объявляет — FVector Origin = StartState.RotatedTransform.GetLocation();
331     Объявляет — FVector Axis0 = StartState.RotatedTransform.TransformVectorNoScale(DeltaArcElement->GetAxisBitangent());
332     Объявляет — FVector Axis1 = StartState.RotatedTransform.TransformVectorNoScale(DeltaArcElement->GetAxisTangent());
333     Объявляет — FVector Normal = StartState.RotatedTransform.TransformVectorNoScale(NormalAxis);
336     Объявляет — UE::Geometry::FFrame3d P1 = MakePlane(DebugData.LastRenderTransform, GizmoViewContext, EToolContextCoordinateSystem::Local);
337     Объявляет — UE::Geometry::FFrame3d P2 = MakePlane(DebugData.LastDeltaTransform, GizmoViewContext, EToolContextCoordinateSystem::Local);
339     Объявляет — using namespace UE::InteractiveToolsFramework;
340     Объявляет — UE::Geometry::FFrame3d ElementPlane = MakePlaneFrame( Origin, Normal, UpAxis, SideAxis);
346     Вызывает DrawTransform(ElementPlane.ToFTransform(), 30.0f)
350     Вызывает GetAxisBasis( Axis, Normal, Axis0, Axis1)
356     Объявляет — const FQuat ElementQuat = FQuat(ElementPlane.Rotation);
358     Объявляет — const FVector AxisX = Axis0;
359     Объявляет — const FVector AxisY = Axis1;
362     Записывает в Normal значение StartState.RotatedTransform.TransformVectorNoScale(Normal)
363     Записывает в Axis0 значение StartState.RotatedTransform.TransformVectorNoScale(AxisX)
364     Записывает в Axis1 значение StartState.RotatedTransform.TransformVectorNoScale(AxisY)
366     Вызывает Draw.DrawLine(Origin, Origin + (Normal * 100.0f), FLinearColor::Blue, 0.0f, false)
367     Вызывает Draw.DrawLine(Origin, Origin - (Normal * 100.0f), FLinearColor::White, 0.0f, false)
369     Объявляет — const double RadialSpacingRad = FMath::DegreesToRadians(30.0f);
370     Объявляет — const double Radius = FVector::Distance(StartState.RotatedTransform.GetLocation(), DebugData.HitPointCurrent) * 1.1f;
372     Объявляет — const int32 NumSpokePoints = FMath::FloorToInt32(UE_DOUBLE_TWO_PI / RadialSpacingRad) + 1;
374     Цикл — for (int32 SpokeIndex = 0; SpokeIndex < NumSpokePoints; ++SpokeIndex)
376       Объявляет — const FVector LocalSpokePoint( 0.0f, FMath::Cos(RadialSpacingRad * SpokeIndex), FMath::Sin(RadialSpacingRad * SpokeIndex));
381       Объявляет — const FVector SpokePoint = Origin + ElementQuat.RotateVector(LocalSpokePoint) * Radius;
384       Вызывает Draw.DrawLine( Origin, SpokePoint, FLinearColor::White, 0.0f, false)
394     Объявляет — const double RotationSpeed = 1.0;
395     Объявляет — const double TimeOffset = FPlatformTime::Seconds() * RotationSpeed;
397     Объявляет — const FVector LocalSpokePoint( 0.0f, FMath::Cos(RadialSpacingRad + TimeOffset), FMath::Sin(RadialSpacingRad + TimeOffset));
402     Объявляет — const FVector SpokePoint = Origin + ElementQuat.RotateVector(LocalSpokePoint) * Radius;
404     Вызывает Draw.DrawLine( Origin, SpokePoint, FLinearColor::Red, 4.5f, false)
412     Вызывает Draw.DrawCircle( Origin, Normal, static_cast<float>(Radius), 128, FLinearColor::White, 0.0f, false)
423   Вызывает Draw.EndFrame()
```

<a id="sym-1033210"></a>

## UGizmoElementRotateAxis::DrawDebug::__anon921374c90302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 269 · function

```
UGizmoElementRotateAxis::DrawDebug::__anon921374c90302(const FVector& InDirection, const FLinearColor& InColor)
```

Лямбда AST · строки 269–278

```
268 Захват лямбды — [&]
270 Вызывает Draw.DrawDirectionalArrow( DebugData.TransformStart.GetLocation(), DebugData.TransformStart.GetLocation() + (InDirection * 50), InDirection, InColor, 5.0f, 0.0f, false)
```

<a id="sym-1033211"></a>

## UGizmoElementRotateAxis::DrawDebug::__anon921374c90402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 281 · function

```
UGizmoElementRotateAxis::DrawDebug::__anon921374c90402(const FTransform& InTransform, const float InAxisLength)
```

Лямбда AST · строки 281–312

```
280 Захват лямбды — [&]
282 Объявляет — const FVector TransformX = InTransform.GetUnitAxis(EAxis::X);
283 Объявляет — const FVector TransformY = InTransform.GetUnitAxis(EAxis::Y);
284 Объявляет — const FVector TransformZ = InTransform.GetUnitAxis(EAxis::Z);
286 Вызывает Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformX * InAxisLength), TransformX, FLinearColor::Red, 5.0f, 0.0f, false)
295 Вызывает Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformY * InAxisLength), TransformY, FLinearColor::Green, 5.0f, 0.0f, false)
304 Вызывает Draw.DrawDirectionalArrow( InTransform.GetLocation(), InTransform.GetLocation() + (TransformZ * InAxisLength), TransformZ, FLinearColor::Blue, 5.0f, 0.0f, false)
```

<a id="sym-1033212"></a>

## UGizmoElementRotateAxis::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 427 · function

```
void UGizmoElementRotateAxis::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

Выполняет присваивание GizmoViewContext из InGizmoViewContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 427–430

```
429 Записывает в GizmoViewContext значение InGizmoViewContext
```

<a id="sym-1033213"></a>

## UGizmoElementRotateAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 432 · function

```
void UGizmoElementRotateAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 432–438

```
434 Если (DeltaWidgetElement)
436   Вызывает DeltaWidgetElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033214"></a>

## UGizmoElementRotateAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 440 · function

```
void UGizmoElementRotateAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementRotateAxisStyle & InStyle)
```

AST · строки 440–600

```
445 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
446 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
447 Объявляет — using namespace GizmoElementRotateAxisLocals;
449 Если (AxisRingElement && DeltaArcElement && DeltaWidgetElement && OriginElement && OriginToCursorLineElement)
451   Завершает вызов без значения
454 Записывает в Axis значение InAxis
455 Записывает в AxisIndex значение GetAxisIndex(InAxis)
457 Вызывает GetAxisBasis<FVector::FReal>(InAxis, NormalAxis, UpAxis, SideAxis)
460 Если (!AxisRingElement)
462   Записывает в AxisRingElement значение NewObject<UGizmoElementTorus>()
463   Вызывает AxisRingElement->SetPartIdentifier(InPartId)
464   Вызывает AxisRingElement->SetCenter(FVector::ZeroVector)
465   Вызывает AxisRingElement->SetAxisBitangent(UpAxis)
466   Вызывает AxisRingElement->SetAxisTangent(SideAxis)
467   Вызывает AxisRingElement->SetPartialType(EGizmoElementPartialType::PartialViewDependent)
468   Вызывает AxisRingElement->SetPartialStartAngle(0.0f)
469   Вызывает AxisRingElement->SetPartialEndAngle(UE_PI)
470   Вызывает AxisRingElement->SetViewDependentAxis(NormalAxis)
471   Вызывает AxisRingElement->SetViewAlignType(EGizmoElementViewAlignType::Axial)
472   Вызывает AxisRingElement->SetViewAlignNormal(UpAxis)
473   Вызывает AxisRingElement->SetViewAlignAxialAngleTol(static_cast<float>(UE_DOUBLE_SMALL_NUMBER))
474   Вызывает AxisRingElement->SetViewAlignAxis(NormalAxis)
476   Вызывает Add(AxisRingElement)
480 Объявляет — auto ApplyDeltaElementSettings = [&, InPartId](UGizmoElementBase* InElement) { InElement->SetPartIdentifier(InPartId); InElement->SetHittableState(false); InElement->SetEnabledForDefaultState(false); InElement->SetEnabledForHoveringState(false); InElement->SetEnabledForInteractingState(true); InElement->SetEnabledForSelectedState(false); InElement->SetEnabledForSubduedState(false); };
493 Если (!DeltaArcElement)
495   Записывает в DeltaArcElement значение NewObject<UGizmoElementArc>()
496   Вызывает DeltaArcElement->SetCenter(FVector::ZeroVector)
497   Вызывает DeltaArcElement->SetAxisBitangent(UpAxis)
498   Вызывает DeltaArcElement->SetAxisTangent(SideAxis)
499   Вызывает DeltaArcElement->SetPartialType(EGizmoElementPartialType::Partial)
500   Вызывает DeltaArcElement->SetPartialStartAngle(0.0f)
501   Вызывает DeltaArcElement->SetPartialEndAngle(0.0f)
503   Вызывает ApplyDeltaElementSettings(DeltaArcElement)
505   Вызывает DeltaArcElement->SetVisibleState(false)
507   Вызывает Add(DeltaArcElement)
511 Если (!DeltaWidgetElement)
513   Записывает в DeltaWidgetElement значение NewObject<UGizmoElementValueWidget>()
515   Вызывает DeltaWidgetElement->SetPartIdentifier(InPartId)
516   Вызывает DeltaWidgetElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
517   Вызывает DeltaWidgetElement->SetViewAlignAxis(FVector::UpVector)
518   Вызывает DeltaWidgetElement->SetViewAlignNormal(-FVector::ForwardVector)
519   Вызывает DeltaWidgetElement->SetClampToScreen(true)
521   Вызывает DeltaWidgetElement->SetLocation(FVector::ZeroVector)
523   Вызывает ApplyDeltaElementSettings(DeltaWidgetElement)
525   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
526   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
528   Вызывает DeltaWidgetElement->SetVisibleState(false)
530   Вызывает Add(DeltaWidgetElement)
534 Если (!OriginElement)
536   Записывает в OriginElement значение NewObject<UGizmoElementCircle>()
537   Вызывает OriginElement->SetCenter(FVector::ZeroVector)
538   Вызывает OriginElement->SetAxisBitangent(FVector::UpVector)
539   Вызывает OriginElement->SetAxisTangent(FVector::RightVector)
540   Вызывает OriginElement->SetViewAlignType(EGizmoElementViewAlignType::PointOnly)
541   Вызывает OriginElement->SetViewAlignNormal(-FVector::ForwardVector)
543   Вызывает ApplyDeltaElementSettings(OriginElement)
545   Вызывает OriginElement->SetDrawMesh(true)
546   Вызывает OriginElement->SetHitMesh(false)
547   Вызывает OriginElement->SetVertexColor(FLinearColor::Transparent)
549   Вызывает OriginElement->SetDrawLine(true)
550   Вызывает OriginElement->SetHitLine(false)
552   Объявляет — constexpr float OtherStateLineThickness = 1.0f;
553   Вызывает OriginElement->SetHoverLineThicknessMultiplier(OtherStateLineThickness)
554   Вызывает OriginElement->SetInteractLineThicknessMultiplier(OtherStateLineThickness)
556   Вызывает OriginElement->SetLineColor(FLinearColor::Black)
557   Вызывает OriginElement->SetHoverLineColor(FLinearColor::Black)
558   Вызывает OriginElement->SetInteractLineColor(FLinearColor::Black)
560   Вызывает Add(OriginElement)
564 Если (!OriginToCursorLineElement)
566   Записывает в OriginToCursorLineElement значение NewObject<UGizmoElementDashedLine>()
567   Вызывает OriginToCursorLineElement->SetBase(FVector::ZeroVector)
568   Вызывает OriginToCursorLineElement->SetDirection(FVector::UpVector)
569   Вызывает OriginToCursorLineElement->SetScreenSpaceLine(true)
571   Вызывает OriginToCursorLineElement->SetViewAlignType(EGizmoElementViewAlignType::None)
573   Вызывает OriginToCursorLineElement->SetIsVisibleFunction([]( const FSceneView*, EViewInteractionState InCurrentViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&) { const bool bIsFocusedView = !!(InCurrentViewInteractionState & EViewInteractionState::Focused); // We only draw in the single focused/active/primary viewport return bIsFocusedView; })
583   Вызывает ApplyDeltaElementSettings(OriginToCursorLineElement)
585   Вызывает OriginToCursorLineElement->SetVisibleState(false)
587   Вызывает Add(OriginToCursorLineElement)
590 Вызывает SetViewAlignType(EGizmoElementViewAlignType::Axial)
591 Вызывает SetViewAlignNormal(SideAxis)
593 Вызывает SetPartIdentifier(InPartId, true)
595 Записывает в bIsValid значение true
597 Вызывает SetStyle(InStyle)
599 Вызывает UpdateElements()
```

<a id="sym-1033215"></a>

## UGizmoElementRotateAxis::Setup::__anon921374c90502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 481 · function

```
UGizmoElementRotateAxis::Setup::__anon921374c90502(UGizmoElementBase* InElement)
```

Лямбда AST · строки 481–490

```
480 Захват лямбды — [&, InPartId]
482 Вызывает InElement->SetPartIdentifier(InPartId)
484 Вызывает InElement->SetHittableState(false)
485 Вызывает InElement->SetEnabledForDefaultState(false)
486 Вызывает InElement->SetEnabledForHoveringState(false)
487 Вызывает InElement->SetEnabledForInteractingState(true)
488 Вызывает InElement->SetEnabledForSelectedState(false)
489 Вызывает InElement->SetEnabledForSubduedState(false)
```

<a id="sym-1033216"></a>

## UGizmoElementRotateAxis::Setup::__anon921374c90602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 576 · function

```
UGizmoElementRotateAxis::Setup::__anon921374c90602( const FSceneView*, EViewInteractionState InCurrentViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&)
```

Лямбда AST · строки 576–581

```
573 Захват лямбды — []
577 Объявляет — const bool bIsFocusedView = !!(InCurrentViewInteractionState & EViewInteractionState::Focused);
580 Возвращает bIsFocusedView
```

<a id="sym-1033217"></a>

## UGizmoElementRotateAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 602 · function

```
void UGizmoElementRotateAxis::UpdateElements()
```

AST · строки 602–627

```
604 Если (!bIsValid)
606   Завершает вызов без значения
610 Если (DeltaArcElement)
612   Вызывает DeltaArcElement->SetViewDepthOffset(10.0f)
613   Вызывает DeltaArcElement->SetInnerRadius(0.0f)
617 Если (OriginElement)
619   Вызывает OriginElement->SetViewDepthOffset(-50.0f)
623 Если (OriginToCursorLineElement)
625   Вызывает OriginToCursorLineElement->SetViewDepthOffset(-100.0f)
```

<a id="sym-1033218"></a>

## UGizmoElementRotateAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 629 · function

```
void UGizmoElementRotateAxis::BeginDelta(const FDeltaParameters & InParameters)
```

AST · строки 629–663

```
631 Вызывает UE_CLOGF( UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisLocals::bLog, LogGizmoElementRotateAxis, Verbose, "BeginDelta: Angle: %.1f", FMath::RadiansToDegrees(InParameters.Angle))
635 Записывает в bIsShowingDelta значение true
636 Вызывает StartState.Initialize(InParameters, AxisIndex)
637 Записывает в CurrentState значение StartState
639 Если (OriginToCursorLineElement && StartState.bShowCursor)
641   Вызывает OriginToCursorLineElement->SetVisibleState(!InParameters.bIsIndirectManipulation)
644 Если (DeltaArcElement)
646   Вызывает DeltaArcElement->SetVisibleState(EnumHasAnyFlags(Style.ShowFlags, EGizmoElementRotateShowFlags::DeltaArc))
649 Если (DeltaWidgetElement)
651   Вызывает DeltaWidgetElement->SetVisibleState(EnumHasAnyFlags(Style.ShowFlags, EGizmoElementRotateShowFlags::DeltaLabel))
652   Вызывает DeltaWidgetElement->SetClampToScreen(InParameters.bIsCursorInViewport)
657 Записывает в DebugData.TransformStart значение StartState.RotatedTransform
658 Записывает в DebugData.HitPointCurrent значение DebugData.HitPointStart = InParameters.CursorLocation
662 Вызывает UpdateDelta(InParameters)
```

<a id="sym-1033219"></a>

## UGizmoElementRotateAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 665 · function

```
void UGizmoElementRotateAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

AST · строки 665–752

```
667 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisLocals;
669 Если (!DeltaArcElement || !DeltaWidgetElement)
671   Завершает вызов без значения
676 Если (!ensure(FMath::IsFinite(InParameters.Angle)))
678   Завершает вызов без значения
681 Объявляет — double ScaledRadius = 0.0;
683 Вызывает CurrentState.Update(InParameters)
685 Объявляет — const double StartAngle = StartState.Angle;
686 Объявляет — const double CurrentAngle = CurrentState.Angle;
688 Объявляет — FVector DeltaNextNormal = FVector::UpVector;
691 Если (DeltaArcElement)
693   Записывает в ScaledRadius значение DeltaArcElement->GetRadius()
695   Записывает в DeltaNextNormal значение UpAxis.RotateAngleAxisRad(CurrentAngle, NormalAxis)
698   Объявляет — double ArcStartAngle = StartAngle * -1;
699   Объявляет — double ArcEndAngle = CurrentAngle * -1;
701   Вызывает FMath::GetMinMax(ArcStartAngle, ArcEndAngle)
704   Записывает в ArcEndAngle значение FMath::Min(ArcEndAngle, ArcStartAngle + UE_TWO_PI)
706   Вызывает UE_CLOGF(bLog, LogGizmoElementRotateAxis, Verbose, "[%lli] Start Angle: %.1f | Current Angle: %.1f", GFrameCounter, FMath::RadiansToDegrees(StartAngle), FMath::RadiansToDegrees(CurrentAngle))
711   Вызывает DeltaArcElement->SetPartialStartAngle(ArcStartAngle)
712   Вызывает DeltaArcElement->SetPartialEndAngle(ArcEndAngle)
715 Объявляет — FVector DirectionToCursor = InParameters.CursorLocation - StartState.Transform.GetLocation();
716 Объявляет — const double DistanceToCursor = DirectionToCursor.Length();
719 Объявляет — const FVector CursorDirection = DirectionToCursor ^ StartState.PlaneNormal;
720 Записывает в DebugData.CursorDirection значение CursorDirection
723 Если (DeltaWidgetElement)
726   Объявляет — constexpr int32 TextBoxWidthGlyphCount = 5;
727   Объявляет — const float TextBoxHeight = FMath::Min(1.0f, 28.0f);
728   Объявляет — const FVector2d TextBoxSize(TextBoxHeight * TextBoxWidthGlyphCount, TextBoxHeight);
730   Объявляет — const double TextOffsetFromCircle = 20.0f + (TextBoxSize * 0.5f).Length();
732   Объявляет — const FVector TextCenter = DeltaNextNormal * (ScaledRadius + TextOffsetFromCircle);
733   Вызывает DeltaWidgetElement->SetLocation(TextCenter)
736   Объявляет — const double DeltaAngle = CurrentState.Angle - StartState.Angle;
738   Вызывает DeltaWidgetElement->SetUnitText(StartState.DisplaySign * DeltaAngle, EUnitType::Angle, TextNumberFormattingOptions)
743 Вызывает OriginToCursorLineElement->SetDirection(DirectionToCursor)
744 Вызывает OriginToCursorLineElement->SetLength(static_cast<float>(DistanceToCursor))
745 Вызывает OriginToCursorLineElement->SetViewDepthOffset(0.0f)
750 Записывает в DebugData.HitPointCurrent значение InParameters.CursorLocation
```

<a id="sym-1033220"></a>

## UGizmoElementRotateAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 754 · function

```
void UGizmoElementRotateAxis::EndDelta()
```

AST · строки 754–763

```
756 Если (DeltaWidgetElement)
758   Вызывает DeltaWidgetElement->SetVisibleState(false)
761 Записывает в bIsShowingDelta значение false
762 Записывает в StartState значение CurrentState
```

<a id="sym-1033221"></a>

## UGizmoElementRotateAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 765 · function

```
void UGizmoElementRotateAxis::ApplyStyle()
```

AST · строки 765–895

```
767 Если (!bIsValid)
769   Завершает вызов без значения
772 Вызывает SetVertexColor(Style.Colors.Default.Get(GetVertexColor()))
774 Объявляет — const float SizeCoefficient = Style.SizeCoefficient.Get(1.0f);
776 Объявляет — const float MinLineRadius = Style.MinLineThickness * 0.5f;
777 Объявляет — const float LineRadius = Style.LineThickness * 0.5f;
780 Если (AxisRingElement)
782   Вызывает AxisRingElement->SetNumSegments(Style.NumSegments)
783   Вызывает AxisRingElement->SetNumInnerSlices(Style.NumInnerSlices)
784   Вызывает AxisRingElement->SetRadius((Style.Radius * Style.RadiusMultiplier) * SizeCoefficient)
785   Вызывает AxisRingElement->SetInnerRadius(FMath::Max(MinLineRadius, (LineRadius * Style.LineThicknessMultiplier)) * SizeCoefficient)
786   Вызывает AxisRingElement->SetHoverInnerRadiusMultiplier(Style.HoverLineThicknessMultiplier)
788   Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(AxisRingElement, Style.Materials)
789   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(AxisRingElement, Style.Colors)
791   Вызывает AxisRingElement->SetPixelHitDistanceThreshold(Style.PixelHitDistanceThreshold)
795 Объявляет — auto ApplyDeltaElementSettings = [&](UGizmoElementBase* InElement) { UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.Materials); UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.Colors); InElement->SetHoverMaterial(Style.DeltaMaterial); InElement->SetInteractMaterial(Style.DeltaMaterial); };
805 Если (DeltaArcElement)
807   Вызывает DeltaArcElement->SetNumSegments(Style.NumSegments)
808   Вызывает DeltaArcElement->SetRadius((Style.Radius * Style.RadiusMultiplier) * SizeCoefficient)
809   Вызывает DeltaArcElement->SetInnerRadius(0.0f)
811   Вызывает ApplyDeltaElementSettings(DeltaArcElement)
813   Вызывает DeltaArcElement->SetMaterial(Style.DeltaMaterial)
814   Вызывает DeltaArcElement->SetSelectMaterial(Style.DeltaMaterial)
815   Вызывает DeltaArcElement->SetSubdueMaterial(Style.DeltaMaterial)
817   Объявляет — auto AdjustHSV = [](FLinearColor& InOutColor, const FLinearColor& InHSV) { InOutColor = InOutColor.LinearRGBToHSV(); InOutColor.R += InHSV.R; InOutColor.G *= InHSV.G; InOutColor.B *= InHSV.B; InOutColor.R = FMath::Fmod(InOutColor.R, 360.0f); // Ensure Hue is in [0, 360] range InOutColor.G = FMath::Clamp(InOutColor.G, 0.0f, 1.0f); InOutColor.B = FMath::Clamp(InOutColor.B, 0.0f, 1.0f); InOutColor = InOutColor.HSVToLinearRGB(); };
832   Объявляет — FLinearColor LineColor = Style.Colors.Default.Get(FLinearColor::White);
833   Вызывает AdjustHSV(LineColor, Style.DeltaFillHSVModifier)
834   Записывает в LineColor значение LineColor.CopyWithNewOpacity(Style.DeltaStrokeOpacity)
836   Вызывает DeltaArcElement->SetHoverLineColor(LineColor)
837   Вызывает DeltaArcElement->SetInteractLineColor(LineColor)
839   Объявляет — const float DeltaArcLineThickness = Style.DeltaStrokeThickness * Style.LineThicknessMultiplier * SizeCoefficient;
840   Вызывает DeltaArcElement->SetLineThickness(FMath::Max(Style.MinLineThickness, DeltaArcLineThickness))
844 Если (DeltaWidgetElement)
846   Объявляет — const FLinearColor BackgroundColor = Style.DeltaTextBackgroundColor;
848   Вызывает DeltaWidgetElement->SetMaterial(Style.VertexColorMaterial)
849   Вызывает DeltaWidgetElement->SetHoverMaterial(Style.VertexColorMaterial)
850   Вызывает DeltaWidgetElement->SetInteractMaterial(Style.VertexColorMaterial)
852   Вызывает DeltaWidgetElement->SetVertexColor(BackgroundColor)
853   Вызывает DeltaWidgetElement->SetHoverVertexColor(BackgroundColor)
854   Вызывает DeltaWidgetElement->SetInteractVertexColor(BackgroundColor)
856   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
857   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
861 Если (OriginElement)
863   Вызывает ApplyDeltaElementSettings(OriginElement)
865   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(OriginElement, Style.Colors)
867   Вызывает OriginElement->SetRadius(Style.OriginRadius * SizeCoefficient)
869   Вызывает OriginElement->SetMaterial(Style.VertexColorMaterial)
870   Вызывает OriginElement->SetHoverMaterial(Style.VertexColorMaterial)
871   Вызывает OriginElement->SetInteractMaterial(Style.VertexColorMaterial)
873   Вызывает OriginElement->SetLineThickness(FMath::Max(Style.MinLineThickness, Style.OriginLineThickness * Style.LineThicknessMultiplier))
877 Если (OriginToCursorLineElement)
879   Объявляет — const float Radius = Style.OriginToCursorLineThickness * 0.5f;
880   Вызывает OriginToCursorLineElement->SetLineThickness(FMath::Max(MinLineRadius, (Radius * Style.LineThicknessMultiplier)) * SizeCoefficient)
882   Объявляет — const float DashLength = FMath::Max(Style.MinLineThickness, Style.OriginToCursorLineDashSpacing * Style.LineThicknessMultiplier) * SizeCoefficient;
883   Объявляет — const float GapLength = FMath::Max(Style.MinLineThickness, Style.OriginToCursorLineDashGapSpacing * Style.LineThicknessMultiplier) * SizeCoefficient;
884   Вызывает OriginToCursorLineElement->SetDashParameters(DashLength, GapLength)
886   Вызывает OriginToCursorLineElement->SetHoverVertexColor(Style.CursorColor)
887   Вызывает OriginToCursorLineElement->SetInteractVertexColor(Style.CursorColor)
889   Вызывает OriginToCursorLineElement->SetInteractMaterial(Style.VertexColorMaterial)
891   Вызывает OriginToCursorLineElement->SetLineColor(FLinearColor::Black)
892   Вызывает OriginToCursorLineElement->SetHoverLineColor(FLinearColor::Black)
893   Вызывает OriginToCursorLineElement->SetInteractLineColor(FLinearColor::Black)
```

<a id="sym-1033222"></a>

## UGizmoElementRotateAxis::ApplyStyle::__anon921374c90702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 796 · function

```
UGizmoElementRotateAxis::ApplyStyle::__anon921374c90702(UGizmoElementBase* InElement)
```

Лямбда AST · строки 796–802

```
795 Захват лямбды — [&]
797 Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.Materials)
798 Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.Colors)
800 Вызывает InElement->SetHoverMaterial(Style.DeltaMaterial)
801 Вызывает InElement->SetInteractMaterial(Style.DeltaMaterial)
```

<a id="sym-1033223"></a>

## UGizmoElementRotateAxis::ApplyStyle::__anon921374c90802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 818 · function

```
UGizmoElementRotateAxis::ApplyStyle::__anon921374c90802(FLinearColor& InOutColor, const FLinearColor& InHSV)
```

Лямбда AST · строки 818–830

```
817 Захват лямбды — []
819 Записывает в InOutColor значение InOutColor.LinearRGBToHSV()
821 Обновляет InOutColor.R операцией += с InHSV.R
822 Обновляет InOutColor.G операцией *= с InHSV.G
823 Обновляет InOutColor.B операцией *= с InHSV.B
825 Записывает в InOutColor.R значение FMath::Fmod(InOutColor.R, 360.0f)
826 Записывает в InOutColor.G значение FMath::Clamp(InOutColor.G, 0.0f, 1.0f)
827 Записывает в InOutColor.B значение FMath::Clamp(InOutColor.B, 0.0f, 1.0f)
829 Записывает в InOutColor значение InOutColor.HSVToLinearRGB()
```

<a id="sym-1033224"></a>

## UGizmoElementRotateAxis::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 897 · function

```
bool UGizmoElementRotateAxis::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

AST · строки 897–902

```
899 Вызывает InOutRenderState.LocalToWorldTransform.SetRotation(StartState.RotatedTransform.GetRotation())
901 Возвращает UpdateRenderState(RenderAPI, InLocalOrigin, InOutRenderState)
```

<a id="sym-1033225"></a>

## UGizmoElementRotateAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 904 · function

```
void UGizmoElementRotateAxis::FState::Initialize(const FDeltaParameters & InParameters,const int32 InAxisIndex)
```

Границы Ctags · строки 904–923

```
906 Записывает в Transform значение InParameters.Transform
907 Записывает в RotatedTransform значение InParameters.Transform
908 Записывает в RotationContext значение InParameters.RotationContext
909 Записывает в Angle значение InParameters.Angle
910 Записывает в PlaneNormal значение InParameters.PlaneNormal
911 Записывает в bShowCursor значение !InParameters.bIsIndirectManipulation && InParameters.RotateMode != EAxisRotateMode::Pull
912 Записывает в DisplaySign значение InParameters.DisplaySign
915 Если (RotationContext.bUseExplicitRotator)
918   Объявляет — UE::GizmoRotationUtil::FRotationDecomposition Decomposition;
919   Вызывает DecomposeRotations(Transform, RotationContext, Decomposition)
921   Вызывает RotatedTransform.SetRotation(-Decomposition.R[InAxisIndex])
```

<a id="sym-1033226"></a>

## UGizmoElementRotateAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.cpp, строка 925 · function

```
void UGizmoElementRotateAxis::FState::Update(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 925–930

```
927 Записывает в Transform значение InParameters.Transform
928 Записывает в Angle значение InParameters.Angle
929 Записывает в bShowCursor значение !InParameters.bIsIndirectManipulation && InParameters.RotateMode != EAxisRotateMode::Pull
```

<a id="sym-1033227"></a>

## UGizmoElementRotateAxis::UGizmoElementRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 80 · prototype

```
UGizmoElementRotateAxis::UGizmoElementRotateAxis()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033197)

<a id="sym-1033228"></a>

## UGizmoElementRotateAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 82 · prototype

```
void UGizmoElementRotateAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033198)

<a id="sym-1033229"></a>

## UGizmoElementRotateAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 83 · prototype

```
void UGizmoElementRotateAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033201)

<a id="sym-1033230"></a>

## UGizmoElementRotateAxis::SetViewAlignType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 85 · prototype

```
void UGizmoElementRotateAxis::SetViewAlignType(EGizmoElementViewAlignType InViewAlignType)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033202)

<a id="sym-1033231"></a>

## UGizmoElementRotateAxis::SetViewAlignNormal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 86 · prototype

```
void UGizmoElementRotateAxis::SetViewAlignNormal(FVector InAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033203)

<a id="sym-1033232"></a>

## UGizmoElementRotateAxis::SetViewAlignAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 87 · prototype

```
void UGizmoElementRotateAxis::SetViewAlignAxis(FVector InAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033204)

<a id="sym-1033233"></a>

## UGizmoElementRotateAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 90 · prototype

```
const FGizmoElementRotateAxisStyle & UGizmoElementRotateAxis::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033205)

Комментарий исходника

```
Returns the current visual style for this rotation axis element.
```

<a id="sym-1033234"></a>

## UGizmoElementRotateAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 93 · prototype

```
void UGizmoElementRotateAxis::SetStyle(const FGizmoElementRotateAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033206)

Комментарий исходника

```
Sets and applies the given Style.
```

<a id="sym-1033235"></a>

## UGizmoElementRotateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 97 · prototype

```
UE::Geometry::FFrame3d UGizmoElementRotateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList=EAxisList::None) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033207)

Комментарий исходника

```
Creates the interaction plane for this rotation axis, transformed into the provided coordinate space.
```

<a id="sym-1033236"></a>

## UGizmoElementRotateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 104 · prototype

```
UE::Geometry::FFrame3d UGizmoElementRotateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const FRotationContext & InRotationContext,const EAxisList::Type InAxisList=EAxisList::None) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033208)

Комментарий исходника

```
Creates the interaction plane using the rotation context for gimbal-aware coordinate space transformation.
```

<a id="sym-1033237"></a>

## UGizmoElementRotateAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 113 · prototype

```
void UGizmoElementRotateAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033209)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033238"></a>

## UGizmoElementRotateAxis::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 116 · prototype

```
void UGizmoElementRotateAxis::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033212)

Комментарий исходника

```
Sets the Gizmo view context, needed for screen space interactions
```

<a id="sym-1033239"></a>

## UGizmoElementRotateAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 120 · prototype

```
void UGizmoElementRotateAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033213)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033240"></a>

## UGizmoElementRotateAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 129 · prototype

```
void UGizmoElementRotateAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementRotateAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033214)

Комментарий исходника

```
Initialize the rotation axis element with a part identifier, axis, and visual style.
Must be called before the element can render or receive interactions.
@param InPartId Unique identifier for hit-testing this axis.
@param InAxis The axis this element represents (e.g. EAxisList::X).
@param InStyle Visual style parameters for the axis.
```

<a id="sym-1033241"></a>

## UGizmoElementRotateAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 135 · prototype

```
void UGizmoElementRotateAxis::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033217)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033242"></a>

## UGizmoElementRotateAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 138 · prototype

```
void UGizmoElementRotateAxis::BeginDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033218)

Комментарий исходника

```
Begin a delta interaction, recording the start state.
```

<a id="sym-1033243"></a>

## UGizmoElementRotateAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 141 · prototype

```
void UGizmoElementRotateAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033219)

Комментарий исходника

```
Update the delta arc and value label with the current angle and cursor location.
```

<a id="sym-1033244"></a>

## UGizmoElementRotateAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 144 · prototype

```
void UGizmoElementRotateAxis::EndDelta()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033220)

Комментарий исходника

```
End the current delta interaction and hide delta visuals.
```

<a id="sym-1033245"></a>

## UGizmoElementRotateAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 173 · prototype

```
void UGizmoElementRotateAxis::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033221)

Комментарий исходника

```
Applies the current Style properties to all child visual elements.
```

<a id="sym-1033246"></a>

## UGizmoElementRotateAxis::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 179 · prototype

```
bool UGizmoElementRotateAxis::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033224)

Комментарий исходника

```
Updates render state for delta elements during render traversal, using the start transform rather than the current.
@return View-dependent visibility; true if this element is visible in the current view.
```

<a id="sym-1033247"></a>

## UGizmoElementRotateAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 225 · prototype

```
void UGizmoElementRotateAxis::FState::Initialize(const FDeltaParameters & InParameters,const int32 InAxisIndex)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033225)

Комментарий исходника

```
Initializes this state from the given delta parameters and axis index.
```

<a id="sym-1033248"></a>

## UGizmoElementRotateAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxis.h, строка 227 · prototype

```
void UGizmoElementRotateAxis::FState::Update(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033226)

Комментарий исходника

```
Updates this state with new delta parameters.
```

<a id="sym-1033249"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisSetLocals::EnsureRequiredFunc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 12 · function

```
bool UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisSetLocals::EnsureRequiredFunc(const Func & InFunc,const FString & InFuncName)
```

AST · строки 12–15

```
14 Возвращает ensureMsgf(InFunc.IsSet(), TEXT("%s is required to be set."), *InFuncName)
```

<a id="sym-1033250"></a>

## FGizmoElementRotateAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 19 · function

```
void FGizmoElementRotateAxisStyleOverride::ApplyTo(FGizmoElementRotateAxisStyle & InOutStyle) const
```

AST · строки 19–42

```
21 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
23 Если (Colors.IsSet())
25   Вызывает ApplyColorOverrides(InOutStyle.Colors, Colors.GetValue())
28 Если (Materials.IsSet())
30   Вызывает ApplyMaterialOverrides(InOutStyle.Materials, Materials.GetValue())
33 Если (DeltaMaterial.IsSet())
35   Записывает в InOutStyle.DeltaMaterial значение DeltaMaterial.GetValue()
38 Если (VertexColorMaterial.IsSet())
40   Записывает в InOutStyle.VertexColorMaterial значение VertexColorMaterial.GetValue()
```

<a id="sym-1033251"></a>

## UGizmoElementRotateAxisSet::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 44 · function

```
void UGizmoElementRotateAxisSet::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId)
```

AST · строки 44–67

```
46 Если (InPartId == 0)
48   Вызывает ForEachAxisElement([&](UGizmoElementRotateAxis* InAxisElement) { if (InAxisElement) { InAxisElement->DrawDebug(RenderAPI, InSettings); } })
56 Иначе
58   Вызывает ForEachSubElementRecursive([&](UGizmoElementBase* InElement) { if (UGizmoElementRotateAxis* RotateAxisElement = Cast<UGizmoElementRotateAxis>(InElement)) { RotateAxisElement->DrawDebug(RenderAPI, InSettings); } }, InPartId)
```

<a id="sym-1033252"></a>

## UGizmoElementRotateAxisSet::DrawDebug::__anon22382a550102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 49 · function

```
UGizmoElementRotateAxisSet::DrawDebug::__anon22382a550102(UGizmoElementRotateAxis* InAxisElement)
```

Лямбда AST · строки 49–54

```
48 Захват лямбды — [&]
50 Если (InAxisElement)
52   Вызывает InAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033253"></a>

## UGizmoElementRotateAxisSet::DrawDebug::__anon22382a550202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 59 · function

```
UGizmoElementRotateAxisSet::DrawDebug::__anon22382a550202(UGizmoElementBase* InElement)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [&]
60 Если (UGizmoElementRotateAxis* RotateAxisElement = Cast<UGizmoElementRotateAxis>(InElement))
62   Вызывает RotateAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033254"></a>

## UGizmoElementRotateAxisSet::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 69 · function

```
void UGizmoElementRotateAxisSet::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 69–80

```
71 Если (!bIsValid)
73   Завершает вызов без значения
76 Вызывает ForEachAxisElement([&](UGizmoElementRotateAxis* InAxisElement) { InAxisElement->SetWidgetHost(InWidgetHost); })
```

<a id="sym-1033255"></a>

## UGizmoElementRotateAxisSet::SetWidgetHost::__anon22382a550302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 77 · function

```
UGizmoElementRotateAxisSet::SetWidgetHost::__anon22382a550302(UGizmoElementRotateAxis* InAxisElement)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&]
78 Вызывает InAxisElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033256"></a>

## UGizmoElementRotateAxisSet::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 82 · function

```
void UGizmoElementRotateAxisSet::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

AST · строки 82–95

```
84 Объявляет — auto SetAxisEnabled = [&](UGizmoElementRotateAxis* InAxisElement, const EAxisList::Type InSingleAxis) -> bool { const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis); InAxisElement->SetEnabled(bEnableAxis); return bEnableAxis; };
92 Вызывает SetAxisEnabled(AxisElementX, EAxisList::X)
93 Вызывает SetAxisEnabled(AxisElementY, EAxisList::Y)
94 Вызывает SetAxisEnabled(AxisElementZ, EAxisList::Z)
```

<a id="sym-1033257"></a>

## UGizmoElementRotateAxisSet::SetAxisEnabled::__anon22382a550402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 85 · function

```
bool UGizmoElementRotateAxisSet::SetAxisEnabled::__anon22382a550402(UGizmoElementRotateAxis* InAxisElement, const EAxisList::Type InSingleAxis)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [&]
86 Объявляет — const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis);
87 Вызывает InAxisElement->SetEnabled(bEnableAxis)
89 Возвращает bEnableAxis
```

<a id="sym-1033258"></a>

## UGizmoElementRotateAxisSet::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 97 · function

```
const FGizmoElementRotateAxisStyle & UGizmoElementRotateAxisSet::GetStyle() const
```

Границы Ctags · строки 97–100

```
99 Возвращает Style
```

<a id="sym-1033259"></a>

## UGizmoElementRotateAxisSet::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 102 · function

```
void UGizmoElementRotateAxisSet::SetStyle(const FGizmoElementRotateAxisStyle & InStyle,const FGizmoElementRotateAxisStyleOverride & InAxisStyleX,const FGizmoElementRotateAxisStyleOverride & InAxisStyleY,const FGizmoElementRotateAxisStyleOverride & InAxisStyleZ)
```

AST · строки 102–114

```
108 Записывает в Style значение InStyle
109 Записывает в StyleX значение InAxisStyleX
110 Записывает в StyleY значение InAxisStyleY
111 Записывает в StyleZ значение InAxisStyleZ
113 Вызывает ApplyStyle()
```

<a id="sym-1033260"></a>

## UGizmoElementRotateAxisSet::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 116 · function

```
void UGizmoElementRotateAxisSet::ApplyStyle()
```

AST · строки 116–144

```
118 Если (!bIsValid)
120   Завершает вызов без значения
123 Если (Style.Colors.Default.IsSet())
125   Вызывает SetVertexColor(Style.Colors.Default.GetValue())
128 Объявляет — auto UpdateAxisElement = [&](UGizmoElementRotateAxis* InAxisElement, const FGizmoElementRotateAxisStyleOverride& InAxisStyleOverride) { if (!ensure(InAxisElement)) { return; } FGizmoElementRotateAxisStyle AxisStyle = Style; InAxisStyleOverride.ApplyTo(AxisStyle); InAxisElement->SetStyle(AxisStyle); };
141 Вызывает UpdateAxisElement(AxisElementX, StyleX)
142 Вызывает UpdateAxisElement(AxisElementY, StyleY)
143 Вызывает UpdateAxisElement(AxisElementZ, StyleZ)
```

<a id="sym-1033261"></a>

## UGizmoElementRotateAxisSet::ApplyStyle::__anon22382a550502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 129 · function

```
UGizmoElementRotateAxisSet::ApplyStyle::__anon22382a550502(UGizmoElementRotateAxis* InAxisElement, const FGizmoElementRotateAxisStyleOverride& InAxisStyleOverride)
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [&]
130 Если (!ensure(InAxisElement))
132   Завершает вызов без значения
135 Объявляет — FGizmoElementRotateAxisStyle AxisStyle = Style;
136 Вызывает InAxisStyleOverride.ApplyTo(AxisStyle)
138 Вызывает InAxisElement->SetStyle(AxisStyle)
```

<a id="sym-1033262"></a>

## UGizmoElementRotateAxisSet::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 146 · function

```
void UGizmoElementRotateAxisSet::Setup(const EAxisList::Type InAxisList,const FGizmoElementRotateAxisStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ)
```

AST · строки 146–188

```
153 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementRotateAxisSetLocals;
155 Если (AxisElementX && AxisElementY && AxisElementZ)
157   Завершает вызов без значения
160 Объявляет — auto MakeAxisElement = [&](const FAxisParameters& InParameters) { FGizmoElementRotateAxisStyle AxisStyle = InStyle; InParameters.StyleOverride.ApplyTo(AxisStyle); UGizmoElementRotateAxis* AxisElement = NewObject<UGizmoElementRotateAxis>(); AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle); return AxisElement; };
175 Записывает в AxisElementX значение MakeAxisElement(InAxisX)
176 Записывает в AxisElementY значение MakeAxisElement(InAxisY)
177 Записывает в AxisElementZ значение MakeAxisElement(InAxisZ)
179 Вызывает Add(AxisElementX)
180 Вызывает Add(AxisElementY)
181 Вызывает Add(AxisElementZ)
183 Записывает в bIsValid значение true
185 Вызывает SetStyle(InStyle, StyleX, StyleY, StyleZ)
187 Вызывает UpdateElements()
```

<a id="sym-1033263"></a>

## UGizmoElementRotateAxisSet::Setup::__anon22382a550602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 161 · function

```
UGizmoElementRotateAxisSet::Setup::__anon22382a550602(const FAxisParameters& InParameters)
```

Лямбда AST · строки 161–173

```
160 Захват лямбды — [&]
162 Объявляет — FGizmoElementRotateAxisStyle AxisStyle = InStyle;
163 Вызывает InParameters.StyleOverride.ApplyTo(AxisStyle)
165 Объявляет — UGizmoElementRotateAxis* AxisElement = NewObject<UGizmoElementRotateAxis>();
167 Вызывает AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle)
172 Возвращает AxisElement
```

<a id="sym-1033264"></a>

## UGizmoElementRotateAxisSet::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 190 · function

```
void UGizmoElementRotateAxisSet::UpdateElements()
```

AST · строки 190–210

```
192 Если (!bIsValid)
194   Завершает вызов без значения
197 Объявляет — auto UpdateAxisElement = [&](UGizmoElementRotateAxis* InAxisElement) { if (!ensure(InAxisElement)) { return; } InAxisElement->UpdateElements(); };
207 Вызывает UpdateAxisElement(AxisElementX)
208 Вызывает UpdateAxisElement(AxisElementY)
209 Вызывает UpdateAxisElement(AxisElementZ)
```

<a id="sym-1033265"></a>

## UGizmoElementRotateAxisSet::UpdateElements::__anon22382a550702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 198 · function

```
UGizmoElementRotateAxisSet::UpdateElements::__anon22382a550702(UGizmoElementRotateAxis* InAxisElement)
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [&]
199 Если (!ensure(InAxisElement))
201   Завершает вызов без значения
204 Вызывает InAxisElement->UpdateElements()
```

<a id="sym-1033266"></a>

## UGizmoElementRotateAxisSet::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 212 · function

```
UGizmoElementRotateAxis * UGizmoElementRotateAxisSet::GetAxisElement(const EAxis::Type InAxis) const
```

AST · строки 212–243

```
214 Выбор ветви — switch (InAxis)
216   Ветка EAxis::X
217     Если (ensure(AxisElementX))
219       Возвращает AxisElementX
221     Выходит из ближайшего цикла или switch — break;
224   Ветка EAxis::Y
225     Если (ensure(AxisElementY))
227       Возвращает AxisElementY
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EAxis::Z
232     Если (ensure(AxisElementZ))
234       Возвращает AxisElementZ
236     Выходит из ближайшего цикла или switch — break;
238   Ветка default
239     Возвращает nullptr
242 Возвращает nullptr
```

<a id="sym-1033267"></a>

## UGizmoElementRotateAxisSet::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.cpp, строка 245 · function

```
void UGizmoElementRotateAxisSet::ForEachAxisElement(const TFunctionRef<void (UGizmoElementRotateAxis * InElement)> & InFunc)
```

AST · строки 245–261

```
247 Если (AxisElementX)
249   Вызывает InFunc(AxisElementX)
252 Если (AxisElementY)
254   Вызывает InFunc(AxisElementY)
257 Если (AxisElementZ)
259   Вызывает InFunc(AxisElementZ)
```

<a id="sym-1033268"></a>

## FGizmoElementRotateAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 36 · prototype

```
void FGizmoElementRotateAxisStyleOverride::ApplyTo(FGizmoElementRotateAxisStyle & InOutStyle) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033250)

Комментарий исходника

```
Applies the overrides, if set, to the given Style.
```

<a id="sym-1033269"></a>

## UGizmoElementRotateAxisSet::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 61 · prototype

```
void UGizmoElementRotateAxisSet::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId=0)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033251)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033270"></a>

## UGizmoElementRotateAxisSet::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 65 · prototype

```
void UGizmoElementRotateAxisSet::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033254)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033271"></a>

## UGizmoElementRotateAxisSet::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 68 · prototype

```
void UGizmoElementRotateAxisSet::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033256)

Комментарий исходника

```
Enables the elements specified in the provided AxisList, and disables those that aren't.
```

<a id="sym-1033272"></a>

## UGizmoElementRotateAxisSet::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 71 · prototype

```
const FGizmoElementRotateAxisStyle & UGizmoElementRotateAxisSet::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033258)

Комментарий исходника

```
Returns the current shared style used by this rotation axis set.
```

<a id="sym-1033273"></a>

## UGizmoElementRotateAxisSet::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 74 · prototype

```
void UGizmoElementRotateAxisSet::SetStyle(const FGizmoElementRotateAxisStyle & InStyle,const FGizmoElementRotateAxisStyleOverride & InAxisStyleX,const FGizmoElementRotateAxisStyleOverride & InAxisStyleY,const FGizmoElementRotateAxisStyleOverride & InAxisStyleZ)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033259)

Комментарий исходника

```
Sets and applies the given Style + Overrides.
```

<a id="sym-1033274"></a>

## UGizmoElementRotateAxisSet::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 88 · prototype

```
void UGizmoElementRotateAxisSet::Setup(const EAxisList::Type InAxisList,const FGizmoElementRotateAxisStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033262)

Комментарий исходника

```
Initialize the rotation axis set with all three axis elements.
@param InAxisList Which axes to initially enable.
@param InStyle Shared visual style for all rotation axis elements.
@param InAxisX Parameters for the X axis element.
@param InAxisY Parameters for the Y axis element.
@param InAxisZ Parameters for the Z axis element.
```

<a id="sym-1033275"></a>

## UGizmoElementRotateAxisSet::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 96 · prototype

```
void UGizmoElementRotateAxisSet::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033264)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033276"></a>

## UGizmoElementRotateAxisSet::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 99 · prototype

```
UGizmoElementRotateAxis * UGizmoElementRotateAxisSet::GetAxisElement(const EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033266)

Комментарий исходника

```
Get the rotation axis element for the given single axis (X, Y, or Z). Returns nullptr if not set up.
```

<a id="sym-1033277"></a>

## UGizmoElementRotateAxisSet::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 103 · prototype

```
void UGizmoElementRotateAxisSet::ForEachAxisElement(const TFunctionRef<void (UGizmoElementRotateAxis * InElement)> & InFunc)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033267)

Комментарий исходника

```
Invokes the given function on each axis element (X, Y, Z).
```

<a id="sym-1033278"></a>

## UGizmoElementRotateAxisSet::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementRotateAxisSet.h, строка 106 · prototype

```
void UGizmoElementRotateAxisSet::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033260)

Комментарий исходника

```
Applies the current style and per-axis overrides to all axis elements.
```

<a id="sym-1033279"></a>

## FGizmoElementScaleAxisStyle::FGizmoElementScaleAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScale.cpp, строка 8 · function

```
FGizmoElementScaleAxisStyle::FGizmoElementScaleAxisStyle()
```

Выполняет присваивание PixelHitDistanceThreshold из 8.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в PixelHitDistanceThreshold значение 8.0f
```

<a id="sym-1033280"></a>

## FGizmoElementScaleAxisStyle::GetDeltaTextPrefixForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScale.cpp, строка 13 · function

```
const FText & FGizmoElementScaleAxisStyle::GetDeltaTextPrefixForScaleType(const EGizmoTransformScaleType InScaleType) const
```

Границы Ctags · строки 13–29

```
16 Объявляет — static FText DefaultPrefix;
18 Если (InScaleType == EGizmoTransformScaleType::Default)
20   Возвращает DeltaOffsetTextPrefix.Get(DefaultPrefix)
22 Иначе
22   Если (InScaleType == EGizmoTransformScaleType::PercentageBased)
24     Возвращает DeltaPercentageTextPrefix.Get(DefaultPrefix)
28 Возвращает DefaultPrefix
```

<a id="sym-1033281"></a>

## FGizmoElementScaleAxisStyle::GetDeltaTextSuffixForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScale.cpp, строка 31 · function

```
const FText & FGizmoElementScaleAxisStyle::GetDeltaTextSuffixForScaleType(const EGizmoTransformScaleType InScaleType) const
```

Границы Ctags · строки 31–47

```
33 Если (InScaleType == EGizmoTransformScaleType::Default)
36   Объявляет — static FText DefaultOffsetSuffix;
37   Возвращает DeltaOffsetTextSuffix.Get(DefaultOffsetSuffix)
39 Иначе
39   Если (InScaleType == EGizmoTransformScaleType::PercentageBased)
41     Объявляет — static FText DefaultPercentageSuffix = FText::FromString(TEXT("x"));
42     Возвращает DeltaPercentageTextSuffix.Get(DefaultPercentageSuffix)
46 Возвращает FText::GetEmpty()
```

<a id="sym-1033282"></a>

## FGizmoElementScalePlanarStyle::FGizmoElementScalePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScale.cpp, строка 49 · function

```
FGizmoElementScalePlanarStyle::FGizmoElementScalePlanarStyle()
```

Выполняет присваивание PixelHitDistanceThreshold из 5.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в PixelHitDistanceThreshold значение 5.0f
```

<a id="sym-1033283"></a>

## FGizmoElementScaleUniformStyle::FGizmoElementScaleUniformStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScale.cpp, строка 54 · function

```
FGizmoElementScaleUniformStyle::FGizmoElementScaleUniformStyle()
```

AST · строки 54–58

```
56 Записывает в Colors.Default значение FLinearColor(0.418984f, 0.745564f, 0.835069f)
57 Записывает в PixelHitDistanceThreshold значение 2.0f
```

<a id="sym-1033284"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementScaleAxis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033285"></a>

## UGizmoElementScaleAxis::UGizmoElementScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 32 · function

```
UGizmoElementScaleAxis::UGizmoElementScaleAxis()
```

AST · строки 32–44

```
33 Инициализирует — : Axis() , NormalDirection() , UpDirection() , SideDirection() , DebugData()
39 Записывает в TextNumberFormattingOptions.AlwaysSign значение true
40 Записывает в TextNumberFormattingOptions.UseGrouping значение false
41 Записывает в TextNumberFormattingOptions.RoundingMode значение ERoundingMode::HalfToEven
42 Записывает в TextNumberFormattingOptions.MinimumFractionalDigits значение 2
43 Записывает в TextNumberFormattingOptions.MaximumFractionalDigits значение 2
```

<a id="sym-1033286"></a>

## UGizmoElementScaleAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 46 · function

```
void UGizmoElementScaleAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 46–119

```
48 Если (!ensure(RenderAPI))
50   Завершает вызов без значения
53 Записывает в CurrentState.DPIScale значение static_cast<float>(FMath::Max(UE_DOUBLE_KINDA_SMALL_NUMBER, RenderAPI->GetCameraState().DPIScale))
56 Объявляет — float DeltaLineLength = 0.0f;
58 Если (bIsShowingDelta)
61   Объявляет — FRenderTraversalState DeltaRenderState(RenderState);
62   Если (UpdateDeltaRenderState(RenderAPI, FVector::ZeroVector, DeltaRenderState))
64     Вызывает ApplyUniformConstantScaleToTransform(DeltaRenderState.PixelToWorldScale, DeltaRenderState.LocalToWorldTransform, true)
66     Объявляет — auto RenderDeltaElement = [&](UGizmoElementBase* InElement) { if (InElement) { InElement->Render(RenderAPI, DeltaRenderState); } };
74     Записывает в DeltaLineLength значение GetDeltaAxisLength(DeltaRenderState.LocalToWorldTransform)
77     Объявляет — const float DeltaLineLengthChop = CurrentState.AxisSign < 0 ? GetTotalAxisLength() * CurrentState.DPIScale : 0.0f;
78     Объявляет — const float DeltaLineLengthMultiplier = (CurrentState.DeltaSign == 1 || (CurrentState.DeltaSign == -1 && CurrentState.AxisSign == -1)) ? 1.0f : 0.0f;
79     Объявляет — const float AppliedDeltaLineLength = FMath::Abs((DeltaLineLength - DeltaLineLengthChop) * DeltaLineLengthMultiplier);
81     Если (DeltaLineElement)
83       Вызывает DeltaLineElement->SetHeight(AppliedDeltaLineLength)
86     Вызывает RenderDeltaElement(DeltaLineElement)
91 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
92 Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
94   Если (ArrowBodyElement && CurrentState.AxisSign > 0)
96     Если (bIsShowingDelta)
99       Объявляет — const float DeltaLineLengthToSubtract = FMath::Abs( FMath::Min(0.0f, (DeltaLineLength / CurrentState.DPIScale) * CurrentState.DeltaSign));
103       Вызывает ArrowBodyElement->SetHeight(FMath::Max(0.0f, GetAxisLength() - DeltaLineLengthToSubtract))
106     Если (CurrentState.AxisSign > 0)
108       Вызывает ArrowBodyElement->Render(RenderAPI, CurrentRenderState)
112   Если (ArrowHeadElement)
114     Вызывает ArrowHeadElement->SetCenter(GetHeadCenter(CurrentState.DPIScale))
116     Вызывает ArrowHeadElement->Render(RenderAPI, CurrentRenderState)
```

<a id="sym-1033287"></a>

## UGizmoElementScaleAxis::Render::__anon5c2c5e220102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 67 · function

```
UGizmoElementScaleAxis::Render::__anon5c2c5e220102(UGizmoElementBase* InElement)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [&]
68 Если (InElement)
70   Вызывает InElement->Render(RenderAPI, DeltaRenderState)
```

<a id="sym-1033288"></a>

## UGizmoElementScaleAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 121 · function

```
void UGizmoElementScaleAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 121–143

```
123 Если (bIsShowingDelta)
128   Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
129   Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
131     Если (DeltaWidgetElement)
133       Объявляет — const double TextOffsetFromCircle = 0.0;
135       Объявляет — const FVector TextCenter = GetHeadCenter() + (SideDirection * TextOffsetFromCircle);
137       Вызывает DeltaWidgetElement->SetLocation(TextCenter)
139       Вызывает DeltaWidgetElement->DrawHUD(Canvas, RenderAPI, CurrentRenderState)
```

<a id="sym-1033289"></a>

## UGizmoElementScaleAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 145 · function

```
void UGizmoElementScaleAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

AST · строки 145–154

```
147 Если (bIsShowingDelta || GetElementInteractionState() == EGizmoElementInteractionState::Selected)
149   Объявляет — FToolDataVisualizer Draw;
150   Вызывает Draw.BeginFrame(RenderAPI)
152   Вызывает Draw.EndFrame()
```

<a id="sym-1033290"></a>

## UGizmoElementScaleAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 156 · function

```
void UGizmoElementScaleAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 156–162

```
158 Если (DeltaWidgetElement)
160   Вызывает DeltaWidgetElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033291"></a>

## UGizmoElementScaleAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 164 · function

```
const FGizmoElementScaleAxisStyle & UGizmoElementScaleAxis::GetStyle() const
```

Границы Ctags · строки 164–167

```
166 Возвращает Style
```

<a id="sym-1033292"></a>

## UGizmoElementScaleAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 169 · function

```
void UGizmoElementScaleAxis::SetStyle(const FGizmoElementScaleAxisStyle & InStyle)
```

AST · строки 169–173

```
171 Записывает в Style значение InStyle
172 Вызывает ApplyStyle()
```

<a id="sym-1033293"></a>

## UGizmoElementScaleAxis::GetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 175 · function

```
const FGizmoElementScaleInteraction & UGizmoElementScaleAxis::GetInteraction() const
```

Границы Ctags · строки 175–178

```
177 Возвращает Interaction
```

<a id="sym-1033294"></a>

## UGizmoElementScaleAxis::SetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 180 · function

```
void UGizmoElementScaleAxis::SetInteraction(const FGizmoElementScaleInteraction & InInteraction)
```

AST · строки 180–184

```
182 Записывает в Interaction значение InInteraction
183 Вызывает ApplyInteraction()
```

<a id="sym-1033295"></a>

## UGizmoElementScaleAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 186 · function

```
UE::Geometry::FFrame3d UGizmoElementScaleAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

AST · строки 186–196

```
188 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
190 Возвращает MakeTransformedPlane( InTransform, InCoordinateSystem, NormalDirection, UpDirection, SideDirection)
```

<a id="sym-1033296"></a>

## UGizmoElementScaleAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 198 · function

```
void UGizmoElementScaleAxis::ApplyStyle()
```

AST · строки 198–285

```
200 Если (!bIsValid)
202   Завершает вызов без значения
205 Вызывает SetVertexColor(Style.Colors.Default.Get(GetVertexColor()))
207 Объявляет — const float SizeCoefficient = Style.SizeCoefficient.Get(1.0f);
209 Объявляет — const float HeadSize = Style.HeadSize * Style.HandleSizeMultiplier;
211 Объявляет — const float MinLineRadius = Style.MinLineThickness * 0.5f;
212 Объявляет — const float MaxLineRadius = HeadSize * 0.5f;
213 Объявляет — const float LineRadius = Style.LineThickness * 0.5f;
215 Объявляет — const FVector BaseLocation = NormalDirection * Style.AxisOffsetFromCenter * SizeCoefficient;
218 Если (ArrowBodyElement)
220   Вызывает ArrowBodyElement->SetNumSides(Style.NumSegments)
221   Вызывает ArrowBodyElement->SetBase(BaseLocation)
222   Вызывает ArrowBodyElement->SetHeight(GetAxisLength())
223   Вызывает ArrowBodyElement->SetRadius(FMath::Clamp(LineRadius * Style.LineThicknessMultiplier, MinLineRadius, MaxLineRadius) * SizeCoefficient)
225   Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(ArrowBodyElement, Style.Materials)
226   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(ArrowBodyElement, Style.Colors)
228   Вызывает ArrowBodyElement->SetPixelHitDistanceThreshold(Style.PixelHitDistanceThreshold)
232 Если (ArrowHeadElement)
234   Вызывает ArrowHeadElement->SetCenter(GetHeadCenter())
236   Вызывает ArrowHeadElement->SetNumSides(Style.NumSegments)
237   Вызывает ArrowHeadElement->SetSideDirection(SideDirection)
238   Вызывает ArrowHeadElement->SetLength(HeadSize * SizeCoefficient)
240   Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(ArrowHeadElement, Style.Materials)
241   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(ArrowHeadElement, Style.Colors)
243   Вызывает ArrowHeadElement->SetPixelHitDistanceThreshold(Style.PixelHitDistanceThreshold)
247 Объявляет — auto ApplyDeltaElementSettings = [&](UGizmoElementBase* InElement) { UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.Materials); UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.Colors); };
254 Если (DeltaLineElement)
256   Вызывает DeltaLineElement->SetNumSides(Style.NumSegments)
257   Вызывает DeltaLineElement->SetBase(BaseLocation + NormalDirection * GetAxisLength())
258   Вызывает DeltaLineElement->SetHeight(0.0f)
259   Вызывает DeltaLineElement->SetRadius(FMath::Max(Style.MinLineThickness * 0.5f, Style.DeltaLineThickness.Get(Style.LineThickness) * 0.5f * Style.LineThicknessMultiplier) * SizeCoefficient)
261   Вызывает DeltaLineElement->SetIsDashed(true)
262   Вызывает DeltaLineElement->SetDashParameters(Style.DeltaLineDashSpacing, Style.DeltaLineDashGapSpacing)
264   Вызывает DeltaLineElement->SetScreenSpace(true)
266   Вызывает ApplyDeltaElementSettings(DeltaLineElement)
270 Если (DeltaWidgetElement)
272   Объявляет — const FLinearColor BackgroundColor = Style.DeltaTextBackgroundColor;
274   Вызывает DeltaWidgetElement->SetMaterial(Style.VertexColorMaterial)
275   Вызывает DeltaWidgetElement->SetHoverMaterial(Style.VertexColorMaterial)
276   Вызывает DeltaWidgetElement->SetInteractMaterial(Style.VertexColorMaterial)
278   Вызывает DeltaWidgetElement->SetVertexColor(BackgroundColor)
279   Вызывает DeltaWidgetElement->SetHoverVertexColor(BackgroundColor)
280   Вызывает DeltaWidgetElement->SetInteractVertexColor(BackgroundColor)
282   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
283   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
```

<a id="sym-1033297"></a>

## UGizmoElementScaleAxis::ApplyStyle::__anon5c2c5e220202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 248 · function

```
UGizmoElementScaleAxis::ApplyStyle::__anon5c2c5e220202(UGizmoElementBase* InElement)
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [&]
249 Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.Materials)
250 Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.Colors)
```

<a id="sym-1033298"></a>

## UGizmoElementScaleAxis::ApplyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 287 · function

```
void UGizmoElementScaleAxis::ApplyInteraction()
```

AST · строки 287–289

```
288 Пустое тело функции.
```

<a id="sym-1033299"></a>

## UGizmoElementScaleAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 291 · function

```
void UGizmoElementScaleAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementScaleAxisStyle & InStyle)
```

AST · строки 291–426

```
296 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
297 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisLocals;
299 Если (ArrowBodyElement)
301   Завершает вызов без значения
304 Записывает в Axis значение InAxis
306 Вызывает GetAxisBasis<double>(InAxis, NormalDirection, UpDirection, SideDirection)
309 Если (!ArrowBodyElement)
311   Записывает в ArrowBodyElement значение NewObject<UGizmoElementCylinder>()
312   Вызывает ArrowBodyElement->SetPartIdentifier(InPartId, true, true)
313   Вызывает ArrowBodyElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
314   Вызывает ArrowBodyElement->SetViewDependentAxis(NormalDirection)
316   Вызывает Add(ArrowBodyElement)
320 Если (!ArrowHeadElement)
322   Записывает в ArrowHeadElement значение NewObject<UGizmoElementArrowHead>()
323   Вызывает ArrowHeadElement->SetPartIdentifier(InPartId, true, true)
324   Вызывает ArrowHeadElement->SetType(EGizmoElementArrowHeadType::Cube)
325   Вызывает ArrowHeadElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
326   Вызывает ArrowHeadElement->SetViewDependentAxis(NormalDirection)
328   Вызывает Add(ArrowHeadElement)
332 Объявляет — auto ApplyDeltaElementSettings = [&, InPartId](UGizmoElementBase* InElement) { InElement->SetPartIdentifier(InPartId); InElement->SetHittableState(false); InElement->SetEnabledForDefaultState(false); InElement->SetEnabledForHoveringState(false); InElement->SetEnabledForInteractingState(true); InElement->SetEnabledForSelectedState(false); InElement->SetEnabledForSubduedState(false); };
345 Если (!DeltaLineElement)
347   Записывает в DeltaLineElement значение NewObject<UGizmoElementCylinder>()
348   Вызывает DeltaLineElement->SetPartIdentifier(InPartId)
349   Вызывает DeltaLineElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
350   Вызывает DeltaLineElement->SetViewDependentAxis(NormalDirection)
352   Вызывает ApplyDeltaElementSettings(DeltaLineElement)
354   Вызывает DeltaLineElement->SetVisibleState(false)
356   Вызывает Add(DeltaLineElement)
360 Если (!DeltaWidgetElement)
362   Записывает в DeltaWidgetElement значение NewObject<UGizmoElementValueWidget>()
364   Вызывает DeltaWidgetElement->SetPartIdentifier(InPartId)
365   Вызывает DeltaWidgetElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
366   Вызывает DeltaWidgetElement->SetViewAlignAxis(FVector::UpVector)
367   Вызывает DeltaWidgetElement->SetViewAlignNormal(-FVector::ForwardVector)
369   Вызывает DeltaWidgetElement->SetLocation(FVector::ZeroVector)
370   Вызывает DeltaWidgetElement->SetClampToScreen(true)
371   Вызывает DeltaWidgetElement->SetClampToScreenFunction( [&](const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect) -> FVector2D { const FVector2d HalfViewSize = FVector2d(InViewRect.Size()) / 2.0; const FVector2d HalfWidgetSize = InWidgetSize / 2.0; // Assumes center alignment in canvas @see UGizmoElementWidget::UGizmoElementWidget() const FVector2d ExtraPadding(8.0f); const FVector2d PaddedViewMin = -HalfViewSize + HalfWidgetSize + ExtraPadding; const FVector2d PaddedViewMax = HalfViewSize - HalfWidgetSize - ExtraPadding; const bool bNeedsClamping = (InWidgetLocation.X < PaddedViewMin.X) || (InWidgetLocation.X > PaddedViewMax.X) || (InWidgetLocation.Y < PaddedViewMin.Y) || (InWidgetLocation.Y > PaddedViewMax.Y); const FVector2d Origin = StartState.TransformLocation2D - HalfViewSize; if (!bNeedsClamping) { return InWidgetLocation; } FBox2d PaddedViewBox(PaddedViewMin, PaddedViewMax); FVector2d::FReal ClippedStart, ClippedEnd; if (UE::Editor::GizmoMath::ClipLineToBox( Origin, InWidgetLocation, PaddedViewBox, ClippedStart, ClippedEnd)) { return FVector2D(Origin + (InWidgetLocation - Origin) * ClippedEnd); } return InWidgetLocation; })
409   Вызывает ApplyDeltaElementSettings(DeltaWidgetElement)
411   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
412   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
414   Вызывает DeltaWidgetElement->SetVisibleState(false)
416   Вызывает Add(DeltaWidgetElement)
419 Вызывает SetPartIdentifier(InPartId, true)
421 Записывает в bIsValid значение true
423 Вызывает SetStyle(InStyle)
425 Вызывает UpdateElements()
```

<a id="sym-1033300"></a>

## UGizmoElementScaleAxis::Setup::__anon5c2c5e220302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 333 · function

```
UGizmoElementScaleAxis::Setup::__anon5c2c5e220302(UGizmoElementBase* InElement)
```

Лямбда AST · строки 333–342

```
332 Захват лямбды — [&, InPartId]
334 Вызывает InElement->SetPartIdentifier(InPartId)
336 Вызывает InElement->SetHittableState(false)
337 Вызывает InElement->SetEnabledForDefaultState(false)
338 Вызывает InElement->SetEnabledForHoveringState(false)
339 Вызывает InElement->SetEnabledForInteractingState(true)
340 Вызывает InElement->SetEnabledForSelectedState(false)
341 Вызывает InElement->SetEnabledForSubduedState(false)
```

<a id="sym-1033301"></a>

## UGizmoElementScaleAxis::Setup::__anon5c2c5e220402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 373 · function

```
FVector2D UGizmoElementScaleAxis::Setup::__anon5c2c5e220402(const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect)
```

Лямбда AST · строки 373–407

```
372 Захват лямбды — [&]
374 Объявляет — const FVector2d HalfViewSize = FVector2d(InViewRect.Size()) / 2.0;
375 Объявляет — const FVector2d HalfWidgetSize = InWidgetSize / 2.0;
378 Объявляет — const FVector2d ExtraPadding(8.0f);
380 Объявляет — const FVector2d PaddedViewMin = -HalfViewSize + HalfWidgetSize + ExtraPadding;
381 Объявляет — const FVector2d PaddedViewMax = HalfViewSize - HalfWidgetSize - ExtraPadding;
383 Объявляет — const bool bNeedsClamping = (InWidgetLocation.X < PaddedViewMin.X) || (InWidgetLocation.X > PaddedViewMax.X) || (InWidgetLocation.Y < PaddedViewMin.Y) || (InWidgetLocation.Y > PaddedViewMax.Y);
387 Объявляет — const FVector2d Origin = StartState.TransformLocation2D - HalfViewSize;
389 Если (!bNeedsClamping)
391   Возвращает InWidgetLocation
394 Объявляет — FBox2d PaddedViewBox(PaddedViewMin, PaddedViewMax);
395 Объявляет — FVector2d::FReal ClippedStart, ClippedEnd;
396 Если (UE::Editor::GizmoMath::ClipLineToBox( Origin, InWidgetLocation, PaddedViewBox, ClippedStart, ClippedEnd))
403   Возвращает FVector2D(Origin + (InWidgetLocation - Origin) * ClippedEnd)
406 Возвращает InWidgetLocation
```

<a id="sym-1033302"></a>

## UGizmoElementScaleAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 428 · function

```
void UGizmoElementScaleAxis::UpdateElements()
```

AST · строки 428–458

```
430 Если (!bIsValid)
432   Завершает вызов без значения
436 Если (ArrowBodyElement)
438   Вызывает ArrowBodyElement->SetDirection(NormalDirection)
442 Если (ArrowHeadElement)
444   Вызывает ArrowHeadElement->SetDirection(NormalDirection)
448 Если (DeltaLineElement)
450   Вызывает DeltaLineElement->SetDirection(NormalDirection)
454 Если (DeltaWidgetElement)
456   Вызывает DeltaWidgetElement->SetOffset2D(FVector2D(0.0f, 28.0f))
```

<a id="sym-1033303"></a>

## UGizmoElementScaleAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 460 · function

```
void UGizmoElementScaleAxis::BeginDelta(const FDeltaParameters & InParameters)
```

AST · строки 460–485

```
462 Записывает в bIsShowingDelta значение true
463 Вызывает StartState.Initialize(InParameters)
464 Записывает в StartState.AxisSign значение InParameters.Scale > -GetTotalAxisLength() ? 1 : -1
465 Записывает в CurrentState значение StartState
467 Если (DeltaLineElement)
469   Вызывает DeltaLineElement->SetVisibleState(EnumHasAnyFlags(Style.ShowFlags, EGizmoElementScaleShowFlags::DeltaLine))
472 Если (DeltaWidgetElement)
474   Вызывает DeltaWidgetElement->SetVisibleState(InParameters.bIsTrustworthy && StartState.bIsSingleAxis && EnumHasAnyFlags(Style.ShowFlags, EGizmoElementScaleShowFlags::DeltaLabel))
475   Вызывает DeltaWidgetElement->SetClampToScreen(InParameters.bIsCursorInViewport)
480 Записывает в DebugData.TransformStart значение StartState.Transform
484 Вызывает UpdateDelta(InParameters)
```

<a id="sym-1033304"></a>

## UGizmoElementScaleAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 487 · function

```
void UGizmoElementScaleAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

AST · строки 487–547

```
489 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisLocals;
491 Если (!DeltaWidgetElement)
493   Завершает вызов без значения
496 Вызывает CurrentState.Update(InParameters)
497 Записывает в CurrentState.AxisSign значение InParameters.Scale > -GetTotalAxisLength() ? 1 : -1
499 Если (ArrowHeadElement)
501   Вызывает ArrowHeadElement->SetDirection(GetSignedDeltaDirection())
505 Если (DeltaLineElement)
508   Если (CurrentState.DeltaSign < 0 || CurrentState.AxisSign < 0)
510     Вызывает DeltaLineElement->SetBase(FVector::ZeroVector)
512   Иначе
514     Вызывает DeltaLineElement->SetBase(NormalDirection * GetTotalAxisLength() * CurrentState.DPIScale )
517   Вызывает DeltaLineElement->SetDirection(GetSignedDeltaDirection())
521 Если (DeltaWidgetElement)
523   Вызывает DeltaWidgetElement->SetVisibleState(InParameters.bIsTrustworthy && CurrentState.bIsSingleAxis && EnumHasAnyFlags(Style.ShowFlags, EGizmoElementScaleShowFlags::DeltaLabel))
526   Объявляет — const double ScaleBase = InParameters.ScaleType == EGizmoTransformScaleType::PercentageBased ? 1.0 : 0.0;
530   Объявляет — const double LabelDivisor = Style.AxisOffsetFromCenter + Style.AxisLength * Style.AxisLengthMultiplier * Style.SizeCoefficient.Get(1.0f);
533   Объявляет — double ScaleFraction = ScaleBase + ((CurrentState.DeltaRadius * CurrentState.DeltaSign) / LabelDivisor);
534   Записывает в ScaleFraction значение FMath::IsNearlyZero(ScaleFraction) ? UE_DOUBLE_SMALL_NUMBER : ScaleFraction
536   Объявляет — const FText Prefix = Style.GetDeltaTextPrefixForScaleType(InParameters.ScaleType);
537   Объявляет — const FText Suffix = Style.GetDeltaTextSuffixForScaleType(InParameters.ScaleType);
539   Объявляет — const FText ScaleText = FText::Format( FText::FromString(TEXT("{0}{1}{2}")), Prefix, FText::AsNumber(ScaleFraction, &TextNumberFormattingOptions), Suffix);
545   Вызывает DeltaWidgetElement->SetText(ScaleText)
```

<a id="sym-1033305"></a>

## UGizmoElementScaleAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 549 · function

```
void UGizmoElementScaleAxis::EndDelta()
```

AST · строки 549–576

```
551 Записывает в bIsShowingDelta значение false
553 Вызывает CurrentState.Reset()
554 Записывает в StartState значение CurrentState
556 Если (DeltaLineElement)
558   Вызывает DeltaLineElement->SetVisibleState(false)
561 Если (DeltaWidgetElement)
563   Вызывает DeltaWidgetElement->SetVisibleState(false)
566 Если (ArrowBodyElement)
568   Вызывает ArrowBodyElement->SetHeight(GetAxisLength())
571 Если (ArrowHeadElement)
573   Вызывает ArrowHeadElement->SetCenter(GetHeadCenter())
574   Вызывает ArrowHeadElement->SetDirection(GetSignedDeltaDirection())
```

<a id="sym-1033306"></a>

## UGizmoElementScaleAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 578 · function

```
void UGizmoElementScaleAxis::FState::Initialize(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 578–587

```
580 Записывает в Transform значение InParameters.Transform
581 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
582 Записывает в DeltaRadius значение FMath::Abs(InParameters.Scale)
583 Записывает в DeltaSign значение InParameters.Scale >= 0.0 ? 1 : -1
584 Записывает в AxisSign значение InParameters.Scale > -1.0 ? 1 : -1
585 Записывает в bIsSingleAxis значение UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(InParameters.AxisList)
586 Записывает в PlaneIntersectionPoint значение InParameters.PlaneIntersectionPoint
```

<a id="sym-1033307"></a>

## UGizmoElementScaleAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 589 · function

```
void UGizmoElementScaleAxis::FState::Update(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 589–597

```
591 Записывает в Transform значение InParameters.Transform
592 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
593 Записывает в DeltaRadius значение FMath::Abs(InParameters.Scale)
594 Записывает в DeltaSign значение InParameters.Scale > 0 ? 1 : -1
595 Записывает в AxisSign значение InParameters.Scale > -1 ? 1 : -1
596 Записывает в PlaneIntersectionPoint значение InParameters.PlaneIntersectionPoint
```

<a id="sym-1033308"></a>

## UGizmoElementScaleAxis::FState::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 599 · function

```
void UGizmoElementScaleAxis::FState::Reset()
```

Границы Ctags · строки 599–607

```
601 Записывает в Transform значение FTransform::Identity
602 Записывает в TransformLocation2D значение FVector2D::ZeroVector
603 Записывает в DeltaRadius значение 0.0
604 Записывает в DeltaSign значение 1
605 Записывает в AxisSign значение 1
606 Записывает в PlaneIntersectionPoint значение FVector::ZeroVector
```

<a id="sym-1033309"></a>

## UGizmoElementScaleAxis::GetHeadCenter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 609 · function

```
FVector UGizmoElementScaleAxis::GetHeadCenter(const float InPixelToWorldScale) const
```

AST · строки 609–614

```
611 Объявляет — const FVector BaseLocation = NormalDirection * ((Style.AxisOffsetFromCenter + Style.AxisLength * Style.AxisLengthMultiplier) * Style.SizeCoefficient.Get(1.0f));
612 Объявляет — const FVector DeltaLocationOffset = NormalDirection * (CurrentState.DeltaSign * (GetDeltaAxisLength(StartState.Transform) / InPixelToWorldScale));
613 Возвращает BaseLocation + DeltaLocationOffset
```

<a id="sym-1033310"></a>

## UGizmoElementScaleAxis::GetAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 616 · function

```
float UGizmoElementScaleAxis::GetAxisLength() const
```

AST · строки 616–619

```
618 Возвращает Style.AxisLength * Style.AxisLengthMultiplier * Style.SizeCoefficient.Get(1.0f)
```

<a id="sym-1033311"></a>

## UGizmoElementScaleAxis::GetTotalAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 621 · function

```
float UGizmoElementScaleAxis::GetTotalAxisLength() const
```

AST · строки 621–624

```
623 Возвращает (Style.AxisOffsetFromCenter + Style.AxisLength * Style.AxisLengthMultiplier) * Style.SizeCoefficient.Get(1.0f)
```

<a id="sym-1033312"></a>

## UGizmoElementScaleAxis::GetDeltaAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 626 · function

```
float UGizmoElementScaleAxis::GetDeltaAxisLength(const FTransform & InTransform) const
```

AST · строки 626–629

```
628 Возвращает static_cast<float>(CurrentState.DeltaRadius)
```

<a id="sym-1033313"></a>

## UGizmoElementScaleAxis::GetSignedDeltaDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 631 · function

```
FVector UGizmoElementScaleAxis::GetSignedDeltaDirection() const
```

AST · строки 631–634

```
633 Возвращает NormalDirection * CurrentState.DeltaSign
```

<a id="sym-1033314"></a>

## UGizmoElementScaleAxis::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.cpp, строка 636 · function

```
bool UGizmoElementScaleAxis::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

AST · строки 636–649

```
638 Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
639 Вызывает check(SceneView)
640 Объявляет — const UE::GizmoRenderingUtil::FSceneViewWrapper SceneViewInterface(*SceneView);
642 Записывает в InOutRenderState.PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale<double>(&SceneViewInterface, StartState.Transform.GetLocation())
643 Объявляет — const FVector4 ScreenSpaceStart = SceneView->WorldToScreen(StartState.Transform.GetLocation());
644 Записывает в InOutRenderState.DepthAtPixelToWorldReferencePoint значение ScreenSpaceStart.W
645 Вызывает InOutRenderState.LocalToWorldTransform.SetLocation(StartState.Transform.GetLocation())
646 Вызывает InOutRenderState.LocalToWorldTransform.SetScale3D(FVector::OneVector)
648 Возвращает UpdateRenderState(RenderAPI, InLocalOrigin, InOutRenderState)
```

<a id="sym-1033315"></a>

## UGizmoElementScaleAxis::UGizmoElementScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 88 · prototype

```
UGizmoElementScaleAxis::UGizmoElementScaleAxis()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033285)

<a id="sym-1033316"></a>

## UGizmoElementScaleAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 91 · prototype

```
void UGizmoElementScaleAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033286)

Комментарий исходника

```
~ Begin UGizmoElementBase
```

<a id="sym-1033317"></a>

## UGizmoElementScaleAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 92 · prototype

```
void UGizmoElementScaleAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033288)

<a id="sym-1033318"></a>

## UGizmoElementScaleAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 96 · prototype

```
void UGizmoElementScaleAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033289)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033319"></a>

## UGizmoElementScaleAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 100 · prototype

```
void UGizmoElementScaleAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033290)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033320"></a>

## UGizmoElementScaleAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 103 · prototype

```
const FGizmoElementScaleAxisStyle & UGizmoElementScaleAxis::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033291)

Комментарий исходника

```
Returns the current visual style for this scale axis element.
```

<a id="sym-1033321"></a>

## UGizmoElementScaleAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 106 · prototype

```
void UGizmoElementScaleAxis::SetStyle(const FGizmoElementScaleAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033292)

Комментарий исходника

```
Sets and applies the given Style.
```

<a id="sym-1033322"></a>

## UGizmoElementScaleAxis::GetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 109 · prototype

```
const FGizmoElementScaleInteraction & UGizmoElementScaleAxis::GetInteraction() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033293)

Комментарий исходника

```
Returns the current interaction options for this scale axis element.
```

<a id="sym-1033323"></a>

## UGizmoElementScaleAxis::SetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 112 · prototype

```
void UGizmoElementScaleAxis::SetInteraction(const FGizmoElementScaleInteraction & InInteraction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033294)

Комментарий исходника

```
Sets and applies the given Interaction options.
```

<a id="sym-1033324"></a>

## UGizmoElementScaleAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 116 · prototype

```
UE::Geometry::FFrame3d UGizmoElementScaleAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033295)

Комментарий исходника

```
Creates the interaction plane for this scale axis, transformed into the provided coordinate space.
```

<a id="sym-1033325"></a>

## UGizmoElementScaleAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 126 · prototype

```
void UGizmoElementScaleAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementScaleAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033299)

Комментарий исходника

```
Initialize the scale axis element with a part identifier, axis, and visual style.
Must be called before the element can render or receive interactions.
@param InPartId Unique identifier for hit-testing this axis.
@param InAxis The axis this element represents (e.g. EAxisList::X).
@param InStyle Visual style parameters for the axis.
```

<a id="sym-1033326"></a>

## UGizmoElementScaleAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 132 · prototype

```
void UGizmoElementScaleAxis::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033302)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033327"></a>

## UGizmoElementScaleAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 135 · prototype

```
void UGizmoElementScaleAxis::BeginDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033303)

Комментарий исходника

```
Begin a delta interaction, recording the start state.
```

<a id="sym-1033328"></a>

## UGizmoElementScaleAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 138 · prototype

```
void UGizmoElementScaleAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033304)

Комментарий исходника

```
Update the delta visualization with the current scale factor.
```

<a id="sym-1033329"></a>

## UGizmoElementScaleAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 141 · prototype

```
void UGizmoElementScaleAxis::EndDelta()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033305)

Комментарий исходника

```
End the current delta interaction and hide delta visuals.
```

<a id="sym-1033330"></a>

## UGizmoElementScaleAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 170 · prototype

```
void UGizmoElementScaleAxis::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033296)

Комментарий исходника

```
Applies the current Style to all child visual elements.
```

<a id="sym-1033331"></a>

## UGizmoElementScaleAxis::ApplyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 172 · prototype

```
void UGizmoElementScaleAxis::ApplyInteraction()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033298)

Комментарий исходника

```
Applies the current Interaction options to all child elements.
```

<a id="sym-1033332"></a>

## UGizmoElementScaleAxis::GetHeadCenter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 175 · prototype

```
FVector UGizmoElementScaleAxis::GetHeadCenter(const float InPixelToWorldScale=1.0f) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033309)

Комментарий исходника

```
Returns the world-space center of the arrow head, optionally scaled by a pixel-to-world factor.
```

<a id="sym-1033333"></a>

## UGizmoElementScaleAxis::GetAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 178 · prototype

```
float UGizmoElementScaleAxis::GetAxisLength() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033310)

Комментарий исходника

```
Returns the visual length of the axis body (excluding offset from center).
```

<a id="sym-1033334"></a>

## UGizmoElementScaleAxis::GetTotalAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 181 · prototype

```
float UGizmoElementScaleAxis::GetTotalAxisLength() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033311)

Комментарий исходника

```
Get the axis length with offset-from-center.
```

<a id="sym-1033335"></a>

## UGizmoElementScaleAxis::GetDeltaAxisLength

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 184 · prototype

```
float UGizmoElementScaleAxis::GetDeltaAxisLength(const FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033312)

Комментарий исходника

```
Returns the length of the delta line for the given transform, accounting for pixel-to-world scaling.
```

<a id="sym-1033336"></a>

## UGizmoElementScaleAxis::GetSignedDeltaDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 187 · prototype

```
FVector UGizmoElementScaleAxis::GetSignedDeltaDirection() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033313)

Комментарий исходника

```
Returns the axis direction vector, signed according to the current delta direction.
```

<a id="sym-1033337"></a>

## UGizmoElementScaleAxis::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 193 · prototype

```
bool UGizmoElementScaleAxis::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033314)

Комментарий исходника

```
Updates the render state for delta elements during render traversal, using the start transform rather than the current.
@return View-dependent visibility; true if this element is visible in the current view.
```

<a id="sym-1033338"></a>

## UGizmoElementScaleAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 242 · prototype

```
void UGizmoElementScaleAxis::FState::Initialize(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033306)

Комментарий исходника

```
Initializes the state from the given delta parameters at the start of an interaction.
```

<a id="sym-1033339"></a>

## UGizmoElementScaleAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 245 · prototype

```
void UGizmoElementScaleAxis::FState::Update(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033307)

Комментарий исходника

```
Updates the state from the given delta parameters during an ongoing interaction.
```

<a id="sym-1033340"></a>

## UGizmoElementScaleAxis::FState::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleAxis.h, строка 248 · prototype

```
void UGizmoElementScaleAxis::FState::Reset()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033308)

Комментарий исходника

```
Resets all members to their default values.
```

<a id="sym-1033341"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementScaleGroup,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033342"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::MakeAxisDeltaParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 19 · function

```
UGizmoElementScaleAxis::FDeltaParameters UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::MakeAxisDeltaParameters(const UGizmoElementScaleGroup::FDeltaParameters & InGroupParameters,const EAxis::Type InAxis)
```

AST · строки 19–39

```
21 Объявляет — UGizmoElementScaleAxis::FDeltaParameters AxisDeltaParameters;
22 Записывает в AxisDeltaParameters.Transform значение InGroupParameters.Transform
23 Записывает в AxisDeltaParameters.TransformLocation2D значение InGroupParameters.TransformLocation2D
24 Записывает в AxisDeltaParameters.Scale значение InGroupParameters.DeltaScale.GetComponentForAxis(InAxis)
25 Записывает в AxisDeltaParameters.CoordinateSystem значение InGroupParameters.CoordinateSystem
26 Записывает в AxisDeltaParameters.ScaleType значение InGroupParameters.ScaleType
27 Записывает в AxisDeltaParameters.PlaneNormal значение InGroupParameters.PlaneNormal
28 Записывает в AxisDeltaParameters.PlaneIntersectionPoint значение InGroupParameters.PlaneIntersectionPoint
29 Записывает в AxisDeltaParameters.bIsIndirectInteraction значение InGroupParameters.bIsIndirectInteraction
30 Записывает в AxisDeltaParameters.AxisList значение InGroupParameters.AxisList
31 Записывает в AxisDeltaParameters.bIsTrustworthy значение InGroupParameters.bIsTrustworthy
33 Записывает в AxisDeltaParameters.AxisDirection значение InGroupParameters.CoordinateSystem == EToolContextCoordinateSystem::Local ? InGroupParameters.Transform.GetUnitAxis(InAxis) : Internal::GetAxisVector(InAxis)
38 Возвращает AxisDeltaParameters
```

<a id="sym-1033343"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::ShouldShowElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 41 · function

```
bool UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::ShouldShowElement(const bool bInIsAlternateElement,const TFunctionRef<FToolContextSnappingConfiguration ()> & InGetCurrentSnappingSettingsFunction)
```

AST · строки 41–80

```
43 Объявляет — auto GetCVarValue = []() -> int32 { constexpr const TCHAR* CVarName = TEXT("Editor.Gizmo.AlternateSnappingElements"); if (const IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false)) { return FMath::Clamp(DebugDrawCVar->GetInt(), 0, 2); } constexpr int32 DefaultValue = 0; return DefaultValue; };
55 Объявляет — const int32 AlternateSnappingElementsOption = GetCVarValue();
58 Если (AlternateSnappingElementsOption == 0)
60   Возвращает !bInIsAlternateElement
63 Объявляет — const FToolContextSnappingConfiguration& CurrentSnappingSettings = InGetCurrentSnappingSettingsFunction();
64 Объявляет — const bool bIsSnappingEnabled = CurrentSnappingSettings.bEnableScaleGridSnapping;
67 Если (AlternateSnappingElementsOption == 1)
69   Возвращает bIsSnappingEnabled == bInIsAlternateElement
73 Если (AlternateSnappingElementsOption == 2)
75   Возвращает bIsSnappingEnabled != bInIsAlternateElement
79 Возвращает false
```

<a id="sym-1033344"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::ShouldShowElement::__anonea2c933a0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 44 · function

```
int32 UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals::ShouldShowElement::__anonea2c933a0102()
```

Лямбда AST · строки 44–53

```
43 Захват лямбды — []
45 Объявляет — constexpr const TCHAR* CVarName = TEXT("Editor.Gizmo.AlternateSnappingElements");
46 Если (const IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
48   Возвращает FMath::Clamp(DebugDrawCVar->GetInt(), 0, 2)
51 Объявляет — constexpr int32 DefaultValue = 0;
52 Возвращает DefaultValue
```

<a id="sym-1033345"></a>

## FGizmoElementScaleAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 84 · function

```
void FGizmoElementScaleAxisStyleOverride::ApplyTo(FGizmoElementScaleAxisStyle & InOutStyle) const
```

AST · строки 84–102

```
86 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
88 Если (Colors.IsSet())
90   Вызывает ApplyColorOverrides(InOutStyle.Colors, Colors.GetValue())
93 Если (Materials.IsSet())
95   Вызывает ApplyMaterialOverrides(InOutStyle.Materials, Materials.GetValue())
98 Если (VertexColorMaterial.IsSet())
100   Записывает в InOutStyle.VertexColorMaterial значение VertexColorMaterial.GetValue()
```

<a id="sym-1033346"></a>

## FGizmoElementScalePlanarStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 104 · function

```
void FGizmoElementScalePlanarStyleOverride::ApplyTo(FGizmoElementScalePlanarStyle & InOutStyle) const
```

AST · строки 104–122

```
106 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
108 Если (Colors.IsSet())
110   Вызывает ApplyColorOverrides(InOutStyle.Colors, Colors.GetValue())
113 Если (Materials.IsSet())
115   Вызывает ApplyMaterialOverrides(InOutStyle.Materials, Materials.GetValue())
118 Если (VertexColorMaterial.IsSet())
120   Записывает в InOutStyle.VertexColorMaterial значение VertexColorMaterial.GetValue()
```

<a id="sym-1033347"></a>

## UGizmoElementScaleGroup::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 124 · function

```
void UGizmoElementScaleGroup::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId)
```

AST · строки 124–147

```
126 Если (InPartId == 0)
128   Вызывает ForEachAxisElement([&](UGizmoElementScaleAxis* InAxisElement) { if (InAxisElement && InAxisElement->GetElementInteractionState() != EGizmoElementInteractionState::None) { InAxisElement->DrawDebug(RenderAPI, InSettings); } })
136 Иначе
138   Вызывает ForEachSubElementRecursive([&](UGizmoElementBase* InElement) { if (UGizmoElementScaleAxis* ScaleAxisElement = Cast<UGizmoElementScaleAxis>(InElement)) { ScaleAxisElement->DrawDebug(RenderAPI, InSettings); } }, InPartId)
```

<a id="sym-1033348"></a>

## UGizmoElementScaleGroup::DrawDebug::__anonea2c933a0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 129 · function

```
UGizmoElementScaleGroup::DrawDebug::__anonea2c933a0202(UGizmoElementScaleAxis* InAxisElement)
```

Лямбда AST · строки 129–134

```
128 Захват лямбды — [&]
130 Если (InAxisElement && InAxisElement->GetElementInteractionState() != EGizmoElementInteractionState::None)
132   Вызывает InAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033349"></a>

## UGizmoElementScaleGroup::DrawDebug::__anonea2c933a0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 139 · function

```
UGizmoElementScaleGroup::DrawDebug::__anonea2c933a0302(UGizmoElementBase* InElement)
```

Лямбда AST · строки 139–144

```
138 Захват лямбды — [&]
140 Если (UGizmoElementScaleAxis* ScaleAxisElement = Cast<UGizmoElementScaleAxis>(InElement))
142   Вызывает ScaleAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033350"></a>

## UGizmoElementScaleGroup::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 149 · function

```
void UGizmoElementScaleGroup::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 149–160

```
151 Если (!bIsValid)
153   Завершает вызов без значения
156 Вызывает ForEachAxisElement([&](UGizmoElementScaleAxis* InAxisElement) { InAxisElement->SetWidgetHost(InWidgetHost); })
```

<a id="sym-1033351"></a>

## UGizmoElementScaleGroup::SetWidgetHost::__anonea2c933a0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 157 · function

```
UGizmoElementScaleGroup::SetWidgetHost::__anonea2c933a0402(UGizmoElementScaleAxis* InAxisElement)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [&]
158 Вызывает InAxisElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033352"></a>

## UGizmoElementScaleGroup::SetGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 162 · function

```
void UGizmoElementScaleGroup::SetGetCurrentSnappingSettingsFunction(const TFunction<FToolContextSnappingConfiguration ()> & InFunction)
```

AST · строки 162–172

```
164 Записывает в GetCurrentSnappingSettingsFunction значение InFunction
166 Если (!bIsValid)
168   Завершает вызов без значения
171 Вызывает ApplyGetCurrentSnappingSettingsFunction()
```

<a id="sym-1033353"></a>

## UGizmoElementScaleGroup::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 174 · function

```
void UGizmoElementScaleGroup::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

AST · строки 174–185

```
176 Объявляет — auto SetAxisEnabled = [&](UGizmoElementScaleAxis* InAxisElement, const EAxisList::Type InSingleAxis) { const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis); InAxisElement->SetEnabled(bEnableAxis); };
182 Вызывает SetAxisEnabled(AxisXElement, EAxisList::X)
183 Вызывает SetAxisEnabled(AxisYElement, EAxisList::Y)
184 Вызывает SetAxisEnabled(AxisZElement, EAxisList::Z)
```

<a id="sym-1033354"></a>

## UGizmoElementScaleGroup::SetAxisEnabled::__anonea2c933a0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 177 · function

```
UGizmoElementScaleGroup::SetAxisEnabled::__anonea2c933a0502(UGizmoElementScaleAxis* InAxisElement, const EAxisList::Type InSingleAxis)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [&]
178 Объявляет — const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis);
179 Вызывает InAxisElement->SetEnabled(bEnableAxis)
```

<a id="sym-1033355"></a>

## UGizmoElementScaleGroup::SetPlanarEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 187 · function

```
void UGizmoElementScaleGroup::SetPlanarEnabled(const EAxisList::Type InAxisListToEnable)
```

AST · строки 187–203

```
189 Объявляет — auto SetPlanarEnabled = [&](UGizmoElementBox* InPlanarElement, const EAxisList::Type InPlaneAxisPair) { if (!ensure(InPlanarElement)) { return; } const bool bEnablePlanar = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InPlaneAxisPair); InPlanarElement->SetEnabled(bEnablePlanar); };
200 Вызывает SetPlanarEnabled(PlanarXYElement, EAxisList::XY)
201 Вызывает SetPlanarEnabled(PlanarYZElement, EAxisList::YZ)
202 Вызывает SetPlanarEnabled(PlanarXZElement, EAxisList::XZ)
```

<a id="sym-1033356"></a>

## UGizmoElementScaleGroup::SetPlanarEnabled::__anonea2c933a0602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 190 · function

```
UGizmoElementScaleGroup::SetPlanarEnabled::__anonea2c933a0602(UGizmoElementBox* InPlanarElement, const EAxisList::Type InPlaneAxisPair)
```

Лямбда AST · строки 190–198

```
189 Захват лямбды — [&]
191 Если (!ensure(InPlanarElement))
193   Завершает вызов без значения
196 Объявляет — const bool bEnablePlanar = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InPlaneAxisPair);
197 Вызывает InPlanarElement->SetEnabled(bEnablePlanar)
```

<a id="sym-1033357"></a>

## UGizmoElementScaleGroup::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 205 · function

```
const FGizmoElementScaleStyle & UGizmoElementScaleGroup::GetStyle() const
```

Границы Ctags · строки 205–208

```
207 Возвращает Style
```

<a id="sym-1033358"></a>

## UGizmoElementScaleGroup::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 210 · function

```
void UGizmoElementScaleGroup::SetStyle(const FGizmoElementScaleStyle & InStyle,const FGizmoElementScaleAxisStyleOverride & InAxisStyleX,const FGizmoElementScaleAxisStyleOverride & InAxisStyleY,const FGizmoElementScaleAxisStyleOverride & InAxisStyleZ,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleXY,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleYZ,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleXZ)
```

AST · строки 210–228

```
219 Записывает в Style значение InStyle
220 Записывает в AxisXStyle значение InAxisStyleX
221 Записывает в AxisYStyle значение InAxisStyleY
222 Записывает в AxisZStyle значение InAxisStyleZ
223 Записывает в PlanarXYStyle значение InPlanarStyleXY
224 Записывает в PlanarYZStyle значение InPlanarStyleYZ
225 Записывает в PlanarXZStyle значение InPlanarStyleXZ
227 Вызывает ApplyStyle()
```

<a id="sym-1033359"></a>

## UGizmoElementScaleGroup::GetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 230 · function

```
const FGizmoElementScaleInteraction & UGizmoElementScaleGroup::GetInteraction() const
```

Границы Ctags · строки 230–233

```
232 Возвращает Interaction
```

<a id="sym-1033360"></a>

## UGizmoElementScaleGroup::SetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 235 · function

```
void UGizmoElementScaleGroup::SetInteraction(const FGizmoElementScaleInteraction & InInteraction)
```

AST · строки 235–240

```
237 Записывает в Interaction значение InInteraction
239 Вызывает ApplyInteraction()
```

<a id="sym-1033361"></a>

## UGizmoElementScaleGroup::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 242 · function

```
UE::Geometry::FFrame3d UGizmoElementScaleGroup::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

AST · строки 242–259

```
244 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
246 Возвращает MakeTransformedPlaneForAxisList( InTransform, InViewContext, InCoordinateSystem, InAxisList, [this](const EAxisList::Type AxisList) -> const UGizmoElementBox* { return GetPlanarElement(AxisList); }, [this](const EAxisList::Type AxisList) -> const IPlaneProvider* { return GetAxisElement(EAxis::FromAxisList(AxisList)); })
```

<a id="sym-1033362"></a>

## UGizmoElementScaleGroup::MakePlane::__anonea2c933a0702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 252 · function

```
const UGizmoElementBox * UGizmoElementScaleGroup::MakePlane::__anonea2c933a0702(const EAxisList::Type AxisList)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this]
253 Возвращает GetPlanarElement(AxisList)
```

<a id="sym-1033363"></a>

## UGizmoElementScaleGroup::MakePlane::__anonea2c933a0802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 256 · function

```
const IPlaneProvider * UGizmoElementScaleGroup::MakePlane::__anonea2c933a0802(const EAxisList::Type AxisList)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [this]
257 Возвращает GetAxisElement(EAxis::FromAxisList(AxisList))
```

<a id="sym-1033364"></a>

## UGizmoElementScaleGroup::SetUniformEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 261 · function

```
void UGizmoElementScaleGroup::SetUniformEnabled(const bool bInEnable)
```

AST · строки 261–272

```
263 Если (UniformElement)
265   Вызывает UniformElement->SetEnabled(bInEnable)
268 Если (UniformElementAlternate)
270   Вызывает UniformElementAlternate->SetEnabled(bInEnable)
```

<a id="sym-1033365"></a>

## UGizmoElementScaleGroup::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 274 · function

```
void UGizmoElementScaleGroup::Setup(const uint32 InPartId,const FGizmoElementScaleStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ,const FPlanarParameters & InPlanarXY,const FPlanarParameters & InPlanarYZ,const FPlanarParameters & InPlanarXZ,const uint32 InUniformPartId)
```

AST · строки 274–392

```
285 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals;
287 Если (AxisXElement && AxisYElement && AxisZElement)
289   Завершает вызов без значения
294 Объявляет — auto MakeAxisElement = [&](const FAxisParameters& InParameters) { FGizmoElementScaleAxisStyle AxisStyle = InStyle.AxisStyle; InParameters.StyleOverride.ApplyTo(AxisStyle); UGizmoElementScaleAxis* AxisElement = NewObject<UGizmoElementScaleAxis>(); AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle); return AxisElement; };
308 Записывает в AxisXElement значение MakeAxisElement(InAxisX)
309 Записывает в AxisYElement значение MakeAxisElement(InAxisY)
310 Записывает в AxisZElement значение MakeAxisElement(InAxisZ)
312 Вызывает Add(AxisXElement)
313 Вызывает Add(AxisYElement)
314 Вызывает Add(AxisZElement)
319 Объявляет — auto MakePlanarElement = [&](const FPlanarParameters& InParameters) { using namespace UE::Editor::InteractiveToolsFramework::Internal; FGizmoElementScalePlanarStyle PlanarStyle = InStyle.PlanarStyle; InParameters.StyleOverride.ApplyTo(PlanarStyle); const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InParameters.Axis); FVector Normal; FVector Up; FVector Side; GetAxisBasis<FVector::FReal>(PlaneNormalAxis, Normal, Up, Side); UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>(); BoxElement->SetPartIdentifier(InParameters.PartId, true); BoxElement->SetUpDirection(Up); BoxElement->SetSideDirection(Side); BoxElement->SetViewDependentType(EGizmoElementViewDependentType::Plane); BoxElement->SetViewDependentAxis(Normal); return BoxElement; };
343 Записывает в PlanarXYElement значение MakePlanarElement(InPlanarXY)
344 Записывает в PlanarYZElement значение MakePlanarElement(InPlanarYZ)
345 Записывает в PlanarXZElement значение MakePlanarElement(InPlanarXZ)
347 Вызывает Add(PlanarXYElement)
348 Вызывает Add(PlanarYZElement)
349 Вызывает Add(PlanarXZElement)
352 Объявляет — constexpr int32 UniformHitPriority = 10;
356 Записывает в UniformElement значение NewObject<UGizmoElementBox>()
357 Вызывает UniformElement->SetPartIdentifier(InUniformPartId, true)
358 Вызывает UniformElement->SetHitPriority(UniformHitPriority)
359 Вызывает UniformElement->SetCenter(FVector::ZeroVector)
360 Вызывает UniformElement->SetUpDirection(FVector::UpVector)
361 Вызывает UniformElement->SetSideDirection(FVector::RightVector)
363 Вызывает Add(UniformElement)
368 Записывает в UniformElementAlternate значение NewObject<UGizmoElementSphere>()
369 Вызывает UniformElementAlternate->SetPartIdentifier(InUniformPartId, true)
370 Вызывает UniformElementAlternate->SetHitPriority(UniformHitPriority)
371 Вызывает UniformElementAlternate->SetCenter(FVector::ZeroVector)
373 Вызывает Add(UniformElementAlternate)
376 Вызывает SetPartIdentifier(InPartId, true)
378 Вызывает ApplyGetCurrentSnappingSettingsFunction()
380 Записывает в bIsValid значение true
382 Вызывает SetStyle( InStyle, InAxisX.StyleOverride, InAxisY.StyleOverride, InAxisZ.StyleOverride, InPlanarXY.StyleOverride, InPlanarYZ.StyleOverride, InPlanarXZ.StyleOverride)
391 Вызывает UpdateElements()
```

<a id="sym-1033366"></a>

## UGizmoElementScaleGroup::Setup::__anonea2c933a0902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 295 · function

```
UGizmoElementScaleGroup::Setup::__anonea2c933a0902(const FAxisParameters& InParameters)
```

Лямбда AST · строки 295–306

```
294 Захват лямбды — [&]
296 Объявляет — FGizmoElementScaleAxisStyle AxisStyle = InStyle.AxisStyle;
297 Вызывает InParameters.StyleOverride.ApplyTo(AxisStyle)
299 Объявляет — UGizmoElementScaleAxis* AxisElement = NewObject<UGizmoElementScaleAxis>();
300 Вызывает AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle)
305 Возвращает AxisElement
```

<a id="sym-1033367"></a>

## UGizmoElementScaleGroup::Setup::__anonea2c933a0a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 320 · function

```
UGizmoElementScaleGroup::Setup::__anonea2c933a0a02(const FPlanarParameters& InParameters)
```

Лямбда AST · строки 320–341

```
319 Захват лямбды — [&]
321 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
323 Объявляет — FGizmoElementScalePlanarStyle PlanarStyle = InStyle.PlanarStyle;
324 Вызывает InParameters.StyleOverride.ApplyTo(PlanarStyle)
326 Объявляет — const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InParameters.Axis);
328 Объявляет — FVector Normal;
329 Объявляет — FVector Up;
330 Объявляет — FVector Side;
331 Вызывает GetAxisBasis<FVector::FReal>(PlaneNormalAxis, Normal, Up, Side)
333 Объявляет — UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>();
334 Вызывает BoxElement->SetPartIdentifier(InParameters.PartId, true)
335 Вызывает BoxElement->SetUpDirection(Up)
336 Вызывает BoxElement->SetSideDirection(Side)
337 Вызывает BoxElement->SetViewDependentType(EGizmoElementViewDependentType::Plane)
338 Вызывает BoxElement->SetViewDependentAxis(Normal)
340 Возвращает BoxElement
```

<a id="sym-1033368"></a>

## UGizmoElementScaleGroup::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 394 · function

```
void UGizmoElementScaleGroup::UpdateElements()
```

AST · строки 394–400

```
396 Если (!bIsValid)
398   Завершает вызов без значения
```

<a id="sym-1033369"></a>

## UGizmoElementScaleGroup::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 402 · function

```
void UGizmoElementScaleGroup::BeginDelta(const FDeltaParameters & InParameters)
```

AST · строки 402–422

```
404 Записывает в bIsShowingDelta значение true
405 Вызывает StartState.Initialize(InParameters)
406 Записывает в CurrentState значение StartState
408 Вызывает ForEachAxisElementByList([&](UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals; const UGizmoElementScaleAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis); InAxisElement->BeginDelta(AxisDeltaParameters); } }, StartState.AxisList)
421 Вызывает UpdateDelta(InParameters)
```

<a id="sym-1033370"></a>

## UGizmoElementScaleGroup::BeginDelta::__anonea2c933a0b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 409 · function

```
UGizmoElementScaleGroup::BeginDelta::__anonea2c933a0b02(UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 409–417

```
408 Захват лямбды — [&]
410 Если (InAxisElement)
412   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals;
413   Объявляет — const UGizmoElementScaleAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis);
415   Вызывает InAxisElement->BeginDelta(AxisDeltaParameters)
```

<a id="sym-1033371"></a>

## UGizmoElementScaleGroup::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 424 · function

```
void UGizmoElementScaleGroup::UpdateDelta(const FDeltaParameters & InParameters)
```

AST · строки 424–439

```
426 Вызывает CurrentState.Update(InParameters)
428 Вызывает ForEachAxisElementByList([&](UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals; const UGizmoElementScaleAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis); InAxisElement->UpdateDelta(AxisDeltaParameters); } }, StartState.AxisList)
```

<a id="sym-1033372"></a>

## UGizmoElementScaleGroup::UpdateDelta::__anonea2c933a0c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 429 · function

```
UGizmoElementScaleGroup::UpdateDelta::__anonea2c933a0c02(UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 429–437

```
428 Захват лямбды — [&]
430 Если (InAxisElement)
432   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals;
433   Объявляет — const UGizmoElementScaleAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis);
435   Вызывает InAxisElement->UpdateDelta(AxisDeltaParameters)
```

<a id="sym-1033373"></a>

## UGizmoElementScaleGroup::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 441 · function

```
void UGizmoElementScaleGroup::EndDelta()
```

AST · строки 441–454

```
443 Записывает в bIsShowingDelta значение false
444 Записывает в StartState значение CurrentState
446 Вызывает ForEachAxisElementByList([&](UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { InAxisElement->EndDelta(); } }, StartState.AxisList)
```

<a id="sym-1033374"></a>

## UGizmoElementScaleGroup::EndDelta::__anonea2c933a0d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 447 · function

```
UGizmoElementScaleGroup::EndDelta::__anonea2c933a0d02(UGizmoElementScaleAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 447–452

```
446 Захват лямбды — [&]
448 Если (InAxisElement)
450   Вызывает InAxisElement->EndDelta()
```

<a id="sym-1033375"></a>

## UGizmoElementScaleGroup::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 456 · function

```
void UGizmoElementScaleGroup::FState::Initialize(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 456–465

```
458 Записывает в Transform значение InParameters.Transform
459 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
460 Записывает в Scale значение InParameters.DeltaScale
461 Записывает в PlaneNormal значение InParameters.PlaneNormal
462 Записывает в PlaneIntersectionPoint значение InParameters.PlaneIntersectionPoint
463 Записывает в AxisList значение InParameters.AxisList
464 Записывает в bIsSingleAxis значение UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(AxisList)
```

<a id="sym-1033376"></a>

## UGizmoElementScaleGroup::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 467 · function

```
void UGizmoElementScaleGroup::FState::Update(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 467–473

```
469 Записывает в Transform значение InParameters.Transform
470 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
471 Записывает в Scale значение InParameters.DeltaScale
472 Записывает в PlaneIntersectionPoint значение InParameters.PlaneIntersectionPoint
```

<a id="sym-1033377"></a>

## UGizmoElementScaleGroup::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 475 · function

```
UGizmoElementScaleAxis * UGizmoElementScaleGroup::GetAxisElement(const EAxis::Type InAxis) const
```

AST · строки 475–505

```
477 Выбор ветви — switch (InAxis)
479   Ветка EAxis::X
480     Если (ensure(AxisXElement))
482       Возвращает AxisXElement
484     Выходит из ближайшего цикла или switch — break;
486   Ветка EAxis::Y
487     Если (ensure(AxisYElement))
489       Возвращает AxisYElement
491     Выходит из ближайшего цикла или switch — break;
493   Ветка EAxis::Z
494     Если (ensure(AxisZElement))
496       Возвращает AxisZElement
498     Выходит из ближайшего цикла или switch — break;
500   Ветка default
501     Возвращает nullptr
504 Возвращает nullptr
```

<a id="sym-1033378"></a>

## UGizmoElementScaleGroup::GetPlanarElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 507 · function

```
UGizmoElementBox * UGizmoElementScaleGroup::GetPlanarElement(const EAxisList::Type InAxis) const
```

AST · строки 507–537

```
509 Выбор ветви — switch (InAxis)
511   Ветка EAxisList::XY
512     Если (ensure(PlanarXYElement))
514       Возвращает PlanarXYElement
516     Выходит из ближайшего цикла или switch — break;
518   Ветка EAxisList::YZ
519     Если (ensure(PlanarYZElement))
521       Возвращает PlanarYZElement
523     Выходит из ближайшего цикла или switch — break;
525   Ветка EAxisList::XZ
526     Если (ensure(PlanarXZElement))
528       Возвращает PlanarXZElement
530     Выходит из ближайшего цикла или switch — break;
532   Ветка default
533     Возвращает nullptr
536 Возвращает nullptr
```

<a id="sym-1033379"></a>

## UGizmoElementScaleGroup::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 539 · function

```
void UGizmoElementScaleGroup::ForEachAxisElement(const TFunctionRef<void (UGizmoElementScaleAxis * InElement)> & InFunc)
```

AST · строки 539–555

```
541 Если (AxisXElement)
543   Вызывает InFunc(AxisXElement)
546 Если (AxisYElement)
548   Вызывает InFunc(AxisYElement)
551 Если (AxisZElement)
553   Вызывает InFunc(AxisZElement)
```

<a id="sym-1033380"></a>

## UGizmoElementScaleGroup::ForEachAxisElementByList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 557 · function

```
void UGizmoElementScaleGroup::ForEachAxisElementByList(const TFunctionRef<void (UGizmoElementScaleAxis * InElement,const EAxis::Type InAxis)> & InFunc,const EAxisList::Type InAxisList) const
```

AST · строки 557–572

```
559 Объявляет — auto CallOnElement = [&](UGizmoElementScaleAxis* InElement, const EAxis::Type InAxis, const EAxisList::Type InAxisXYZ, const EAxisList::Type InAxisLUF) { if ((EnumHasAnyFlags(InAxisList, InAxisXYZ) || EnumHasAnyFlags(InAxisList, InAxisLUF)) && InElement) { InFunc(InElement, InAxis); } };
569 Вызывает CallOnElement(AxisXElement, EAxis::X, EAxisList::X, EAxisList::Forward)
570 Вызывает CallOnElement(AxisYElement, EAxis::Y, EAxisList::Y, EAxisList::Left)
571 Вызывает CallOnElement(AxisZElement, EAxis::Z, EAxisList::Z, EAxisList::Up)
```

<a id="sym-1033381"></a>

## UGizmoElementScaleGroup::ForEachAxisElementByList::__anonea2c933a0e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 560 · function

```
UGizmoElementScaleGroup::ForEachAxisElementByList::__anonea2c933a0e02(UGizmoElementScaleAxis* InElement, const EAxis::Type InAxis, const EAxisList::Type InAxisXYZ, const EAxisList::Type InAxisLUF)
```

Лямбда AST · строки 560–567

```
559 Захват лямбды — [&]
561 Если ((EnumHasAnyFlags(InAxisList, InAxisXYZ) || EnumHasAnyFlags(InAxisList, InAxisLUF)) && InElement)
565   Вызывает InFunc(InElement, InAxis)
```

<a id="sym-1033382"></a>

## UGizmoElementScaleGroup::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 574 · function

```
void UGizmoElementScaleGroup::ApplyStyle()
```

AST · строки 574–674

```
576 Если (!bIsValid)
578   Завершает вызов без значения
581 Если (Style.Colors.Default.IsSet())
583   Вызывает SetVertexColor(Style.Colors.Default.GetValue())
586 Объявляет — auto UpdateAxisElement = [&](UGizmoElementScaleAxis* InAxisElement, const FGizmoElementScaleAxisStyleOverride& InAxisStyleOverride) { if (!ensure(InAxisElement)) { return; } FGizmoElementScaleAxisStyle AxisStyle = Style.AxisStyle; InAxisStyleOverride.ApplyTo(AxisStyle); InAxisElement->SetStyle(AxisStyle); };
599 Объявляет — auto UpdatePlanarElement = [&, SizeCoefficient = Style.SizeCoefficient.Get(1.0f)](UGizmoElementBox* InPlanarElement, const FGizmoElementScalePlanarStyleOverride& InPlanarStyleOverride, const EAxisList::Type InPlaneAxis) { if (!ensure(InPlanarElement)) { return; } using namespace UE::Editor::InteractiveToolsFramework::Internal; FGizmoElementScalePlanarStyle PlanarStyle = Style.PlanarStyle; InPlanarStyleOverride.ApplyTo(PlanarStyle); const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InPlaneAxis); // The two vectors below are used for positive offsets, so we convert them from cartesian (might be negative) to UE handedness, depending on the current coordinate system FVector UnusedForwardAxis; FVector PositiveUpDirection; FVector PositiveSideDirection; GetSignedAxisBasis(PlaneNormalAxis, UnusedForwardAxis, PositiveUpDirection, PositiveSideDirection); const float PlanarSize = PlanarStyle.Size * PlanarStyle.SizeMultiplier; // Prevent the handles from being centered (or negative) const float MinOffsetFromOrigin = PlanarSize * 0.5f; const FVector PlanarHandleCenter = (PositiveUpDirection + PositiveSideDirection) * FMath::Max(MinOffsetFromOrigin, PlanarStyle.OffsetFromOrigin) * SizeCoefficient; InPlanarElement->SetCenter(PlanarHandleCenter); InPlanarElement->SetDimensions(FVector(PlanarStyle.Thickness * PlanarStyle.LineThicknessMultiplier, PlanarSize, PlanarSize) * SizeCoefficient); using namespace UE::Editor::InteractiveToolsFramework; ApplyMaterialsToElement(InPlanarElement, PlanarStyle.Materials); ApplyColorsToElement(InPlanarElement, PlanarStyle.Colors); InPlanarElement->SetPixelHitDistanceThreshold(PlanarStyle.PixelHitDistanceThreshold); };
636 Вызывает UpdateAxisElement(AxisXElement, AxisXStyle)
637 Вызывает UpdateAxisElement(AxisYElement, AxisYStyle)
638 Вызывает UpdateAxisElement(AxisZElement, AxisZStyle)
640 Вызывает UpdatePlanarElement(PlanarXYElement, PlanarXYStyle, EAxisList::XY)
641 Вызывает UpdatePlanarElement(PlanarYZElement, PlanarYZStyle, EAxisList::YZ)
642 Вызывает UpdatePlanarElement(PlanarXZElement, PlanarXZStyle, EAxisList::XZ)
644 Объявляет — auto UpdateUniformElement = [&](UGizmoElementBase* InUniformElement) { if (!ensure(InUniformElement)) { return; } using namespace UE::Editor::InteractiveToolsFramework; ApplyMaterialsToElement(InUniformElement, Style.UniformStyle.Materials); ApplyColorsToElement(InUniformElement, Style.UniformStyle.Colors); InUniformElement->SetPixelHitDistanceThreshold(Style.UniformStyle.PixelHitDistanceThreshold); };
659 Объявляет — const float SizeCoefficient = Style.SizeCoefficient.Get(1.0f);
662 Если (UniformElement)
664   Вызывает UpdateUniformElement(UniformElement)
665   Вызывает UniformElement->SetDimensions(FVector(Style.UniformStyle.Size * Style.UniformStyle.SizeMultiplier) * SizeCoefficient)
669 Если (UniformElementAlternate)
671   Вызывает UpdateUniformElement(UniformElementAlternate)
672   Вызывает UniformElementAlternate->SetRadius(Style.UniformStyle.Size * 0.5f * SizeCoefficient)
```

<a id="sym-1033383"></a>

## UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a0f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 587 · function

```
UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a0f02(UGizmoElementScaleAxis* InAxisElement, const FGizmoElementScaleAxisStyleOverride& InAxisStyleOverride)
```

Лямбда AST · строки 587–597

```
586 Захват лямбды — [&]
588 Если (!ensure(InAxisElement))
590   Завершает вызов без значения
593 Объявляет — FGizmoElementScaleAxisStyle AxisStyle = Style.AxisStyle;
594 Вызывает InAxisStyleOverride.ApplyTo(AxisStyle)
596 Вызывает InAxisElement->SetStyle(AxisStyle)
```

<a id="sym-1033384"></a>

## UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a1002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 600 · function

```
UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a1002(UGizmoElementBox* InPlanarElement, const FGizmoElementScalePlanarStyleOverride& InPlanarStyleOverride, const EAxisList::Type InPlaneAxis)
```

Лямбда AST · строки 600–634

```
599 Захват лямбды — [&, SizeCoefficient = Style.SizeCoefficient.Get(1.0f)]
601 Если (!ensure(InPlanarElement))
603   Завершает вызов без значения
606 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
608 Объявляет — FGizmoElementScalePlanarStyle PlanarStyle = Style.PlanarStyle;
609 Вызывает InPlanarStyleOverride.ApplyTo(PlanarStyle)
611 Объявляет — const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InPlaneAxis);
614 Объявляет — FVector UnusedForwardAxis;
615 Объявляет — FVector PositiveUpDirection;
616 Объявляет — FVector PositiveSideDirection;
617 Вызывает GetSignedAxisBasis(PlaneNormalAxis, UnusedForwardAxis, PositiveUpDirection, PositiveSideDirection)
619 Объявляет — const float PlanarSize = PlanarStyle.Size * PlanarStyle.SizeMultiplier;
622 Объявляет — const float MinOffsetFromOrigin = PlanarSize * 0.5f;
623 Объявляет — const FVector PlanarHandleCenter = (PositiveUpDirection + PositiveSideDirection) * FMath::Max(MinOffsetFromOrigin, PlanarStyle.OffsetFromOrigin) * SizeCoefficient;
625 Вызывает InPlanarElement->SetCenter(PlanarHandleCenter)
626 Вызывает InPlanarElement->SetDimensions(FVector(PlanarStyle.Thickness * PlanarStyle.LineThicknessMultiplier, PlanarSize, PlanarSize) * SizeCoefficient)
628 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
630 Вызывает ApplyMaterialsToElement(InPlanarElement, PlanarStyle.Materials)
631 Вызывает ApplyColorsToElement(InPlanarElement, PlanarStyle.Colors)
633 Вызывает InPlanarElement->SetPixelHitDistanceThreshold(PlanarStyle.PixelHitDistanceThreshold)
```

<a id="sym-1033385"></a>

## UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a1102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 645 · function

```
UGizmoElementScaleGroup::ApplyStyle::__anonea2c933a1102(UGizmoElementBase* InUniformElement)
```

Лямбда AST · строки 645–657

```
644 Захват лямбды — [&]
646 Если (!ensure(InUniformElement))
648   Завершает вызов без значения
651 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
653 Вызывает ApplyMaterialsToElement(InUniformElement, Style.UniformStyle.Materials)
654 Вызывает ApplyColorsToElement(InUniformElement, Style.UniformStyle.Colors)
656 Вызывает InUniformElement->SetPixelHitDistanceThreshold(Style.UniformStyle.PixelHitDistanceThreshold)
```

<a id="sym-1033386"></a>

## UGizmoElementScaleGroup::ApplyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 676 · function

```
void UGizmoElementScaleGroup::ApplyInteraction()
```

AST · строки 676–696

```
678 Если (!bIsValid)
680   Завершает вызов без значения
683 Объявляет — auto UpdateAxisElement = [&](UGizmoElementScaleAxis* InAxisElement, const FGizmoElementScaleInteraction& InInteraction) { if (!ensure(InAxisElement)) { return; } InAxisElement->SetInteraction(InInteraction); };
693 Вызывает UpdateAxisElement(AxisXElement, Interaction)
694 Вызывает UpdateAxisElement(AxisYElement, Interaction)
695 Вызывает UpdateAxisElement(AxisZElement, Interaction)
```

<a id="sym-1033387"></a>

## UGizmoElementScaleGroup::ApplyInteraction::__anonea2c933a1202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 684 · function

```
UGizmoElementScaleGroup::ApplyInteraction::__anonea2c933a1202(UGizmoElementScaleAxis* InAxisElement, const FGizmoElementScaleInteraction& InInteraction)
```

Лямбда AST · строки 684–691

```
683 Захват лямбды — [&]
685 Если (!ensure(InAxisElement))
687   Завершает вызов без значения
690 Вызывает InAxisElement->SetInteraction(InInteraction)
```

<a id="sym-1033388"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 698 · function

```
void UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction()
```

AST · строки 698–741

```
701 Если (!GetCurrentSnappingSettingsFunction.IsSet())
703   Завершает вызов без значения
706 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementScaleAxisSetLocals;
708 Если (UniformElement)
710   Объявляет — constexpr bool bIsAlternateElement = false;
712   Вызывает UniformElement->SetIsVisibleFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
719   Вызывает UniformElement->SetIsHittableFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction](const UGizmoViewContext*, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
725 Если (UniformElementAlternate)
727   Объявляет — constexpr bool bIsAlternateElement = true;
729   Вызывает UniformElementAlternate->SetIsVisibleFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
736   Вызывает UniformElementAlternate->SetIsHittableFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction](const UGizmoViewContext*, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
```

<a id="sym-1033389"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 715 · function

```
bool UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1302( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&)
```

Лямбда AST · строки 715–717

```
712 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
716 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033390"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 720 · function

```
bool UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1402(const UGizmoViewContext*, const FTransform&, const FVector&)
```

Лямбда AST · строки 720–722

```
719 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
721 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033391"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 732 · function

```
bool UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1502( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&)
```

Лямбда AST · строки 732–734

```
729 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
733 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033392"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.cpp, строка 737 · function

```
bool UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction::__anonea2c933a1602(const UGizmoViewContext*, const FTransform&, const FVector&)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
738 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033393"></a>

## FGizmoElementScaleAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 37 · prototype

```
void FGizmoElementScaleAxisStyleOverride::ApplyTo(FGizmoElementScaleAxisStyle & InOutStyle) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033345)

Комментарий исходника

```
Applies the overrides, if set, to the given Style.
```

<a id="sym-1033394"></a>

## FGizmoElementScalePlanarStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 59 · prototype

```
void FGizmoElementScalePlanarStyleOverride::ApplyTo(FGizmoElementScalePlanarStyle & InOutStyle) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033346)

Комментарий исходника

```
Applies the overrides, if set, to the given Style.
```

<a id="sym-1033395"></a>

## UGizmoElementScaleGroup::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 137 · prototype

```
void UGizmoElementScaleGroup::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId=0)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033347)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033396"></a>

## UGizmoElementScaleGroup::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 141 · prototype

```
void UGizmoElementScaleGroup::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033350)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033397"></a>

## UGizmoElementScaleGroup::SetGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 144 · prototype

```
void UGizmoElementScaleGroup::SetGetCurrentSnappingSettingsFunction(const TFunction<FToolContextSnappingConfiguration ()> & InFunction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033352)

Комментарий исходника

```
Sets a function that provides the current snapping settings to use during interaction.
```

<a id="sym-1033398"></a>

## UGizmoElementScaleGroup::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 147 · prototype

```
void UGizmoElementScaleGroup::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033353)

Комментарий исходника

```
Enables the elements specified in the provided AxisList and disables those that aren't.
```

<a id="sym-1033399"></a>

## UGizmoElementScaleGroup::SetPlanarEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 150 · prototype

```
void UGizmoElementScaleGroup::SetPlanarEnabled(const EAxisList::Type InAxisListToEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033355)

Комментарий исходника

```
Enables the elements specified in the provided AxisList and disables those that aren't.
```

<a id="sym-1033400"></a>

## UGizmoElementScaleGroup::SetUniformEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 153 · prototype

```
void UGizmoElementScaleGroup::SetUniformEnabled(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033364)

Комментарий исходника

```
Enables or disables the uniform screen-space scale element.
```

<a id="sym-1033401"></a>

## UGizmoElementScaleGroup::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 156 · prototype

```
const FGizmoElementScaleStyle & UGizmoElementScaleGroup::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033357)

Комментарий исходника

```
Returns the current shared scale style.
```

<a id="sym-1033402"></a>

## UGizmoElementScaleGroup::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 159 · prototype

```
void UGizmoElementScaleGroup::SetStyle(const FGizmoElementScaleStyle & InStyle,const FGizmoElementScaleAxisStyleOverride & InAxisStyleX,const FGizmoElementScaleAxisStyleOverride & InAxisStyleY,const FGizmoElementScaleAxisStyleOverride & InAxisStyleZ,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleXY,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleYZ,const FGizmoElementScalePlanarStyleOverride & InPlanarStyleXZ)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033358)

Комментарий исходника

```
Sets and applies the given Style + Overrides.
```

<a id="sym-1033403"></a>

## UGizmoElementScaleGroup::GetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 169 · prototype

```
const FGizmoElementScaleInteraction & UGizmoElementScaleGroup::GetInteraction() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033359)

Комментарий исходника

```
Returns the current interaction options.
```

<a id="sym-1033404"></a>

## UGizmoElementScaleGroup::SetInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 172 · prototype

```
void UGizmoElementScaleGroup::SetInteraction(const FGizmoElementScaleInteraction & InInteraction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033360)

Комментарий исходника

```
Sets and applies the given Interaction options.
```

<a id="sym-1033405"></a>

## UGizmoElementScaleGroup::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 176 · prototype

```
UE::Geometry::FFrame3d UGizmoElementScaleGroup::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033361)

Комментарий исходника

```
Creates the interaction plane for the active scale axis or plane, transformed into the provided coordinate space.
```

<a id="sym-1033406"></a>

## UGizmoElementScaleGroup::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 192 · prototype

```
void UGizmoElementScaleGroup::Setup(const uint32 InPartId,const FGizmoElementScaleStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ,const FPlanarParameters & InPlanarXY,const FPlanarParameters & InPlanarYZ,const FPlanarParameters & InPlanarXZ,const uint32 InUniformPartId)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033365)

Комментарий исходника

```
Initialize the scale group with all axis, planar, and uniform elements.
Must be called before the group can render or receive interactions.
@param InPartId Base part identifier for the group.
@param InStyle Shared visual style for all scale elements.
@param InAxisX Parameters for the X axis element.
@param InAxisY Parameters for the Y axis element.
@param InAxisZ Parameters for the Z axis element.
@param InPlanarXY Parameters for the XY planar element.
@param InPlanarYZ Parameters for the YZ planar element.
@param InPlanarXZ Parameters for the XZ planar element.
@param InUniformPartId Part identifier for the uniform screen-space element.
```

<a id="sym-1033407"></a>

## UGizmoElementScaleGroup::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 204 · prototype

```
void UGizmoElementScaleGroup::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033368)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033408"></a>

## UGizmoElementScaleGroup::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 207 · prototype

```
UGizmoElementScaleAxis * UGizmoElementScaleGroup::GetAxisElement(const EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033377)

Комментарий исходника

```
Get the scale axis element for the given single axis (X, Y, or Z). Returns nullptr if not set up.
```

<a id="sym-1033409"></a>

## UGizmoElementScaleGroup::GetPlanarElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 210 · prototype

```
UGizmoElementBox * UGizmoElementScaleGroup::GetPlanarElement(const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033378)

Комментарий исходника

```
Get the planar element for the given axis pair (XY, YZ, or XZ). Returns nullptr if not set up.
```

<a id="sym-1033410"></a>

## UGizmoElementScaleGroup::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 213 · prototype

```
void UGizmoElementScaleGroup::BeginDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033369)

Комментарий исходника

```
Begin a delta interaction, recording the start state. Propagates to the active axis element.
```

<a id="sym-1033411"></a>

## UGizmoElementScaleGroup::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 216 · prototype

```
void UGizmoElementScaleGroup::UpdateDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033371)

Комментарий исходника

```
Update the delta visualization with the current scale factors.
```

<a id="sym-1033412"></a>

## UGizmoElementScaleGroup::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 219 · prototype

```
void UGizmoElementScaleGroup::EndDelta()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033373)

Комментарий исходника

```
End the current delta interaction and hide delta visuals.
```

<a id="sym-1033413"></a>

## UGizmoElementScaleGroup::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 223 · prototype

```
void UGizmoElementScaleGroup::ForEachAxisElement(const TFunctionRef<void (UGizmoElementScaleAxis * InElement)> & InFunc)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033379)

Комментарий исходника

```
Invokes the given function for each axis element (X, Y, Z).
```

<a id="sym-1033414"></a>

## UGizmoElementScaleGroup::ForEachAxisElementByList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 226 · prototype

```
void UGizmoElementScaleGroup::ForEachAxisElementByList(const TFunctionRef<void (UGizmoElementScaleAxis * InElement,const EAxis::Type InAxis)> & InFunc,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033380)

Комментарий исходника

```
Invokes the given function for each axis element whose axis is included in InAxisList.
```

<a id="sym-1033415"></a>

## UGizmoElementScaleGroup::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 229 · prototype

```
void UGizmoElementScaleGroup::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033382)

Комментарий исходника

```
Applies the current style and per-axis/planar overrides to all child elements.
```

<a id="sym-1033416"></a>

## UGizmoElementScaleGroup::ApplyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 231 · prototype

```
void UGizmoElementScaleGroup::ApplyInteraction()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033386)

Комментарий исходника

```
Applies the current interaction options to all child elements.
```

<a id="sym-1033417"></a>

## UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 234 · prototype

```
void UGizmoElementScaleGroup::ApplyGetCurrentSnappingSettingsFunction()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033388)

Комментарий исходника

```
Applies and propagates the current GetCurrentSnappingSettingsFunction, if set.
```

<a id="sym-1033418"></a>

## UGizmoElementScaleGroup::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 336 · prototype

```
void UGizmoElementScaleGroup::FState::Initialize(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033375)

Комментарий исходника

```
Initializes this state from the given delta parameters at the start of an interaction.
```

<a id="sym-1033419"></a>

## UGizmoElementScaleGroup::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementScaleGroup.h, строка 339 · prototype

```
void UGizmoElementScaleGroup::FState::Update(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033376)

Комментарий исходника

```
Updates this state from the given delta parameters during an ongoing interaction.
```

<a id="sym-1033420"></a>

## FGizmoElementTranslateAxisStyle::FGizmoElementTranslateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslate.cpp, строка 5 · function

```
FGizmoElementTranslateAxisStyle::FGizmoElementTranslateAxisStyle()
```

Выполняет присваивание PixelHitDistanceThreshold из 8.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5–8

```
7 Записывает в PixelHitDistanceThreshold значение 8.0f
```

<a id="sym-1033421"></a>

## FGizmoElementTranslatePlanarStyle::FGizmoElementTranslatePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslate.cpp, строка 10 · function

```
FGizmoElementTranslatePlanarStyle::FGizmoElementTranslatePlanarStyle()
```

Выполняет присваивание PixelHitDistanceThreshold из 5.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в PixelHitDistanceThreshold значение 5.0f
```

<a id="sym-1033422"></a>

## FGizmoElementTranslateUniformStyle::FGizmoElementTranslateUniformStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslate.cpp, строка 15 · function

```
FGizmoElementTranslateUniformStyle::FGizmoElementTranslateUniformStyle()
```

AST · строки 15–19

```
17 Записывает в Colors.Default значение FLinearColor(0.418984f, 0.745564f, 0.835069f)
18 Записывает в PixelHitDistanceThreshold значение 2.0f
```

<a id="sym-1033423"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementTranslateAxis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033424"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::GetTextOffsetFromCircle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 24 · function

```
FVector2f UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::GetTextOffsetFromCircle(const Geometry::FCircle2f & InCircle,const float InAngleOnCircle,const FBox2f & InTextBox)
```

AST · строки 24–38

```
26 Объявляет — FVector2f::FReal SinTheta = 0.0f;
27 Объявляет — FVector2f::FReal CosTheta = 0.0f;
28 Вызывает FMath::SinCos(&SinTheta, &CosTheta, InAngleOnCircle)
30 Объявляет — const FVector2f TextBoxSizeHalf = InTextBox.GetExtent();
32 Объявляет — FVector2f TextOffset = FVector2f( InCircle.Center.X + CosTheta * InCircle.Radius + FMath::Sign(CosTheta) * TextBoxSizeHalf.X, InCircle.Center.Y + (InCircle.Radius + TextBoxSizeHalf.Y) * SinTheta );
37 Возвращает TextOffset
```

<a id="sym-1033425"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::GetClosestAngleFrom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 41 · function

```
RealType UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::GetClosestAngleFrom(const RealType InFrom,const RealType InTo)
```

AST · строки 41–44

```
43 Возвращает InFrom + FMath::FindDeltaAngleRadians(InFrom, InTo)
```

<a id="sym-1033426"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::EnsureRequiredFunc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 47 · function

```
bool UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals::EnsureRequiredFunc(const Func & InFunc,const FString & InFuncName)
```

AST · строки 47–50

```
49 Возвращает ensureMsgf(InFunc.IsSet(), TEXT("%s is required to be set."), *InFuncName)
```

<a id="sym-1033427"></a>

## UGizmoElementTranslateAxis::UGizmoElementTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 54 · function

```
UGizmoElementTranslateAxis::UGizmoElementTranslateAxis()
```

AST · строки 54–65

```
55 Инициализирует — : Axis() , ForwardDirection() , UpDirection() , SideDirection()
60 Записывает в TextNumberFormattingOptions.AlwaysSign значение false
61 Записывает в TextNumberFormattingOptions.UseGrouping значение false
62 Записывает в TextNumberFormattingOptions.RoundingMode значение ERoundingMode::HalfFromZero
63 Записывает в TextNumberFormattingOptions.MinimumFractionalDigits значение 1
64 Записывает в TextNumberFormattingOptions.MaximumFractionalDigits значение 1
```

<a id="sym-1033428"></a>

## UGizmoElementTranslateAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 67 · function

```
void UGizmoElementTranslateAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 67–84

```
69 Если (!ensure(RenderAPI))
71   Завершает вызов без значения
74 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
75 Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
77   Вызывает ApplyUniformConstantScaleToTransform(CurrentRenderState.PixelToWorldScale, CurrentRenderState.LocalToWorldTransform)
79   Если (ArrowElement)
81     Вызывает ArrowElement->Render(RenderAPI, RenderState)
```

<a id="sym-1033429"></a>

## UGizmoElementTranslateAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 86 · function

```
void UGizmoElementTranslateAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 86–99

```
88 Если (bIsShowingDelta)
90   Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
91   Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
93     Если (DeltaWidgetElement)
95       Вызывает DeltaWidgetElement->DrawHUD(Canvas, RenderAPI, CurrentRenderState)
```

<a id="sym-1033430"></a>

## UGizmoElementTranslateAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 101 · function

```
const FGizmoElementTranslateAxisStyle & UGizmoElementTranslateAxis::GetStyle() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Style
```

<a id="sym-1033431"></a>

## UGizmoElementTranslateAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 106 · function

```
void UGizmoElementTranslateAxis::SetStyle(const FGizmoElementTranslateAxisStyle & InStyle)
```

AST · строки 106–110

```
108 Записывает в Style значение InStyle
109 Вызывает ApplyStyle()
```

<a id="sym-1033432"></a>

## UGizmoElementTranslateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 112 · function

```
UE::Geometry::FFrame3d UGizmoElementTranslateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

AST · строки 112–122

```
114 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
116 Возвращает MakeTransformedPlane( InTransform, InCoordinateSystem, ForwardDirection, UpDirection, SideDirection)
```

<a id="sym-1033433"></a>

## UGizmoElementTranslateAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 124 · function

```
void UGizmoElementTranslateAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

AST · строки 124–130

```
126 Если (!bIsShowingDelta)
128   Завершает вызов без значения
```

<a id="sym-1033434"></a>

## UGizmoElementTranslateAxis::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 132 · function

```
void UGizmoElementTranslateAxis::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

Выполняет присваивание GizmoViewContext из InGizmoViewContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в GizmoViewContext значение InGizmoViewContext
```

<a id="sym-1033435"></a>

## UGizmoElementTranslateAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 137 · function

```
void UGizmoElementTranslateAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 137–143

```
139 Если (DeltaWidgetElement)
141   Вызывает DeltaWidgetElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033436"></a>

## UGizmoElementTranslateAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 145 · function

```
void UGizmoElementTranslateAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementTranslateAxisStyle & InStyle)
```

AST · строки 145–257

```
150 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
151 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
152 Объявляет — using namespace GizmoElementTranslateAxisLocals;
154 Если (ArrowElement)
156   Завершает вызов без значения
159 Записывает в Axis значение InAxis
160 Записывает в Style значение InStyle
162 Вызывает GetAxisBasis<FVector::FReal>(InAxis, ForwardDirection, UpDirection, SideDirection)
165 Если (!ArrowElement)
167   Записывает в ArrowElement значение NewObject<UGizmoElementArrow>()
168   Вызывает ArrowElement->SetPartIdentifier(InPartId, true, true)
169   Вызывает ArrowElement->SetHeadType(EGizmoElementArrowHeadType::Cone)
170   Вызывает ArrowElement->SetNumSides(Style.NumSegments)
171   Вызывает ArrowElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
172   Вызывает ArrowElement->SetViewDependentAxis(ForwardDirection)
174   Вызывает Add(ArrowElement)
178 Объявляет — auto ApplyDeltaElementSettings = [&, InPartId](UGizmoElementBase* InElement) { InElement->SetPartIdentifier(InPartId); InElement->SetHittableState(false); InElement->SetEnabledForDefaultState(false); InElement->SetEnabledForHoveringState(false); InElement->SetEnabledForInteractingState(true); InElement->SetEnabledForSelectedState(false); InElement->SetEnabledForSubduedState(false); };
191 Если (!DeltaWidgetElement)
193   Записывает в DeltaWidgetElement значение NewObject<UGizmoElementValueWidget>()
195   Вызывает DeltaWidgetElement->SetPartIdentifier(InPartId)
196   Вызывает DeltaWidgetElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
197   Вызывает DeltaWidgetElement->SetViewAlignAxis(FVector::UpVector)
198   Вызывает DeltaWidgetElement->SetViewAlignNormal(-FVector::ForwardVector)
200   Вызывает DeltaWidgetElement->SetLocation(FVector::ZeroVector)
201   Вызывает DeltaWidgetElement->SetClampToScreen(true)
202   Вызывает DeltaWidgetElement->SetClampToScreenFunction( [&](const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect) -> FVector2D { const FVector2d HalfViewSize = FVector2d(InViewRect.Size()) / 2.0; const FVector2d HalfWidgetSize = InWidgetSize / 2.0; // Assumes center alignment in canvas @see UGizmoElementWidget::UGizmoElementWidget() const FVector2d ExtraPadding(8.0f); const FVector2d PaddedViewMin = -HalfViewSize + HalfWidgetSize + ExtraPadding; const FVector2d PaddedViewMax = HalfViewSize - HalfWidgetSize - ExtraPadding; const bool bNeedsClamping = (InWidgetLocation.X < PaddedViewMin.X) || (InWidgetLocation.X > PaddedViewMax.X) || (InWidgetLocation.Y < PaddedViewMin.Y) || (InWidgetLocation.Y > PaddedViewMax.Y); const FVector2d Origin = StartState.TransformLocation2D - HalfViewSize; if (!bNeedsClamping) { return InWidgetLocation; } FBox2d PaddedViewBox(PaddedViewMin, PaddedViewMax); FVector2d::FReal ClippedStart, ClippedEnd; if (UE::Editor::GizmoMath::ClipLineToBox( Origin, InWidgetLocation, PaddedViewBox, ClippedStart, ClippedEnd)) { return FVector2D(Origin + (InWidgetLocation - Origin) * ClippedEnd); } return InWidgetLocation; })
240   Вызывает ApplyDeltaElementSettings(DeltaWidgetElement)
242   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
243   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
245   Вызывает DeltaWidgetElement->SetVisibleState(false)
247   Вызывает Add(DeltaWidgetElement)
250 Вызывает SetPartIdentifier(InPartId, true)
252 Записывает в bIsValid значение true
254 Вызывает SetStyle(InStyle)
256 Вызывает UpdateElements()
```

<a id="sym-1033437"></a>

## UGizmoElementTranslateAxis::Setup::__anon25d609880102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 179 · function

```
UGizmoElementTranslateAxis::Setup::__anon25d609880102(UGizmoElementBase* InElement)
```

Лямбда AST · строки 179–188

```
178 Захват лямбды — [&, InPartId]
180 Вызывает InElement->SetPartIdentifier(InPartId)
182 Вызывает InElement->SetHittableState(false)
183 Вызывает InElement->SetEnabledForDefaultState(false)
184 Вызывает InElement->SetEnabledForHoveringState(false)
185 Вызывает InElement->SetEnabledForInteractingState(true)
186 Вызывает InElement->SetEnabledForSelectedState(false)
187 Вызывает InElement->SetEnabledForSubduedState(false)
```

<a id="sym-1033438"></a>

## UGizmoElementTranslateAxis::Setup::__anon25d609880202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 204 · function

```
FVector2D UGizmoElementTranslateAxis::Setup::__anon25d609880202(const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect)
```

Лямбда AST · строки 204–238

```
203 Захват лямбды — [&]
205 Объявляет — const FVector2d HalfViewSize = FVector2d(InViewRect.Size()) / 2.0;
206 Объявляет — const FVector2d HalfWidgetSize = InWidgetSize / 2.0;
209 Объявляет — const FVector2d ExtraPadding(8.0f);
211 Объявляет — const FVector2d PaddedViewMin = -HalfViewSize + HalfWidgetSize + ExtraPadding;
212 Объявляет — const FVector2d PaddedViewMax = HalfViewSize - HalfWidgetSize - ExtraPadding;
214 Объявляет — const bool bNeedsClamping = (InWidgetLocation.X < PaddedViewMin.X) || (InWidgetLocation.X > PaddedViewMax.X) || (InWidgetLocation.Y < PaddedViewMin.Y) || (InWidgetLocation.Y > PaddedViewMax.Y);
218 Объявляет — const FVector2d Origin = StartState.TransformLocation2D - HalfViewSize;
220 Если (!bNeedsClamping)
222   Возвращает InWidgetLocation
225 Объявляет — FBox2d PaddedViewBox(PaddedViewMin, PaddedViewMax);
226 Объявляет — FVector2d::FReal ClippedStart, ClippedEnd;
227 Если (UE::Editor::GizmoMath::ClipLineToBox( Origin, InWidgetLocation, PaddedViewBox, ClippedStart, ClippedEnd))
234   Возвращает FVector2D(Origin + (InWidgetLocation - Origin) * ClippedEnd)
237 Возвращает InWidgetLocation
```

<a id="sym-1033439"></a>

## UGizmoElementTranslateAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 259 · function

```
void UGizmoElementTranslateAxis::UpdateElements()
```

AST · строки 259–271

```
261 Если (!bIsValid)
263   Завершает вызов без значения
267 Если (DeltaWidgetElement)
269   Вызывает DeltaWidgetElement->SetOffset2D(FVector2D(0.0f, 28.0f))
```

<a id="sym-1033440"></a>

## UGizmoElementTranslateAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 273 · function

```
void UGizmoElementTranslateAxis::BeginDelta(const FDeltaParameters & InParameters)
```

AST · строки 273–287

```
275 Записывает в bIsShowingDelta значение true
276 Вызывает StartState.Initialize(InParameters)
277 Записывает в CurrentState значение StartState
279 Если (DeltaWidgetElement && StartState.bIsSingleAxis)
281   Вызывает DeltaWidgetElement->SetVisibleState(EnumHasAllFlags(Style.ShowFlags, EGizmoElementTranslateShowFlags::DeltaLabel))
282   Вызывает DeltaWidgetElement->SetClampToScreen(InParameters.bIsCursorInViewport)
286 Вызывает UpdateDelta(InParameters)
```

<a id="sym-1033441"></a>

## UGizmoElementTranslateAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 289 · function

```
void UGizmoElementTranslateAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

AST · строки 289–311

```
291 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisLocals;
293 Если (!DeltaWidgetElement)
295   Завершает вызов без значения
298 Вызывает CurrentState.Update(InParameters)
300 Объявляет — const FVector DeltaTranslation = CurrentState.Translation - StartState.Translation;
301 Объявляет — const double Distance = FVector::DotProduct(DeltaTranslation, StartState.AxisDirection);
304 Если (DeltaWidgetElement)
306   Вызывает DeltaWidgetElement->SetUnitText(Distance, EUnitType::Distance, TextNumberFormattingOptions)
308   Объявляет — const FVector TextCenter = ForwardDirection * (Style.AxisOffsetFromCenter + ArrowElement->GetBodyLength()) + SideDirection;
309   Вызывает DeltaWidgetElement->SetLocation(TextCenter)
```

<a id="sym-1033442"></a>

## UGizmoElementTranslateAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 313 · function

```
void UGizmoElementTranslateAxis::EndDelta()
```

AST · строки 313–322

```
315 Если (DeltaWidgetElement)
317   Вызывает DeltaWidgetElement->SetVisibleState(false)
320 Записывает в bIsShowingDelta значение false
321 Записывает в StartState значение CurrentState
```

<a id="sym-1033443"></a>

## UGizmoElementTranslateAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 324 · function

```
void UGizmoElementTranslateAxis::ApplyStyle()
```

AST · строки 324–373

```
326 Если (!bIsValid)
328   Завершает вызов без значения
331 Вызывает SetVertexColor(Style.Colors.Default.Get(GetVertexColor()))
333 Объявляет — const float SizeCoefficient = Style.SizeCoefficient.Get(1.0f);
335 Объявляет — const float ArrowHeadRadius = Style.ArrowRadius * Style.ArrowSizeMultiplier * Style.HandleSizeMultiplier;
336 Объявляет — const float MinLineRadius = Style.MinLineThickness * 0.5f;
337 Объявляет — const float MaxLineRadius = ArrowHeadRadius;
338 Объявляет — const float LineRadius = Style.LineThickness * 0.5f;
341 Если (ArrowElement)
343   Вызывает ArrowElement->SetBase(ForwardDirection * Style.AxisOffsetFromCenter * SizeCoefficient)
344   Вызывает ArrowElement->SetDirection(ForwardDirection)
345   Вызывает ArrowElement->SetSideDirection(SideDirection)
346   Вызывает ArrowElement->SetBodyLength(Style.AxisLength * Style.AxisLengthMultiplier * SizeCoefficient)
347   Вызывает ArrowElement->SetBodyRadius(FMath::Clamp((LineRadius * Style.LineThicknessMultiplier), MinLineRadius, MaxLineRadius) * SizeCoefficient)
348   Вызывает ArrowElement->SetHeadLength(Style.ArrowHeight * Style.ArrowSizeMultiplier * Style.HandleSizeMultiplier * SizeCoefficient)
349   Вызывает ArrowElement->SetHeadRadius(ArrowHeadRadius * SizeCoefficient)
351   Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(ArrowElement, Style.Materials)
352   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(ArrowElement, Style.Colors)
354   Вызывает ArrowElement->SetPixelHitDistanceThreshold(Style.PixelHitDistanceThreshold)
358 Если (DeltaWidgetElement)
360   Объявляет — const FLinearColor BackgroundColor = Style.DeltaTextBackgroundColor;
362   Вызывает DeltaWidgetElement->SetMaterial(Style.VertexColorMaterial)
363   Вызывает DeltaWidgetElement->SetHoverMaterial(Style.VertexColorMaterial)
364   Вызывает DeltaWidgetElement->SetInteractMaterial(Style.VertexColorMaterial)
366   Вызывает DeltaWidgetElement->SetVertexColor(BackgroundColor)
367   Вызывает DeltaWidgetElement->SetHoverVertexColor(BackgroundColor)
368   Вызывает DeltaWidgetElement->SetInteractVertexColor(BackgroundColor)
370   Вызывает DeltaWidgetElement->ClearSubdueVertexColor()
371   Вызывает DeltaWidgetElement->ClearSelectVertexColor()
```

<a id="sym-1033444"></a>

## UGizmoElementTranslateAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 375 · function

```
void UGizmoElementTranslateAxis::FState::Initialize(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 375–383

```
377 Записывает в Transform значение InParameters.Transform
378 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
379 Записывает в Translation значение InParameters.Translation
380 Записывает в AxisDirection значение InParameters.AxisDirection
381 Записывает в PlaneNormal значение InParameters.PlaneNormal
382 Записывает в bIsSingleAxis значение UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(InParameters.AxisList)
```

<a id="sym-1033445"></a>

## UGizmoElementTranslateAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.cpp, строка 385 · function

```
void UGizmoElementTranslateAxis::FState::Update(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 385–390

```
387 Записывает в Transform значение InParameters.Transform
388 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
389 Записывает в Translation значение InParameters.Translation
```

<a id="sym-1033446"></a>

## UGizmoElementTranslateAxis::UGizmoElementTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 75 · prototype

```
UGizmoElementTranslateAxis::UGizmoElementTranslateAxis()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033427)

<a id="sym-1033447"></a>

## UGizmoElementTranslateAxis::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 78 · prototype

```
void UGizmoElementTranslateAxis::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033428)

Комментарий исходника

```
~ Begin UGizmoElementBase
```

<a id="sym-1033448"></a>

## UGizmoElementTranslateAxis::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 79 · prototype

```
void UGizmoElementTranslateAxis::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033429)

<a id="sym-1033449"></a>

## UGizmoElementTranslateAxis::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 83 · prototype

```
const FGizmoElementTranslateAxisStyle & UGizmoElementTranslateAxis::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033430)

Комментарий исходника

```
Returns the current visual style for this translate axis element.
```

<a id="sym-1033450"></a>

## UGizmoElementTranslateAxis::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 86 · prototype

```
void UGizmoElementTranslateAxis::SetStyle(const FGizmoElementTranslateAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033431)

Комментарий исходника

```
Sets and applies the given Style.
```

<a id="sym-1033451"></a>

## UGizmoElementTranslateAxis::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 90 · prototype

```
UE::Geometry::FFrame3d UGizmoElementTranslateAxis::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033432)

Комментарий исходника

```
Creates the interaction plane for this translate axis, transformed into the provided coordinate space.
```

<a id="sym-1033452"></a>

## UGizmoElementTranslateAxis::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 94 · prototype

```
void UGizmoElementTranslateAxis::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033433)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033453"></a>

## UGizmoElementTranslateAxis::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 97 · prototype

```
void UGizmoElementTranslateAxis::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033434)

Комментарий исходника

```
Sets the Gizmo view context, needed for screen space interactions
```

<a id="sym-1033454"></a>

## UGizmoElementTranslateAxis::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 101 · prototype

```
void UGizmoElementTranslateAxis::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033435)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033455"></a>

## UGizmoElementTranslateAxis::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 110 · prototype

```
void UGizmoElementTranslateAxis::Setup(const uint32 InPartId,const EAxisList::Type InAxis,const FGizmoElementTranslateAxisStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033436)

Комментарий исходника

```
Initialize the axis element with a part identifier, axis, and visual style.
Must be called before the element can render or receive interactions.
@param InPartId Unique identifier for hit-testing this axis.
@param InAxis The axis this element represents (e.g. EAxisList::X).
@param InStyle Visual style parameters for the axis.
```

<a id="sym-1033456"></a>

## UGizmoElementTranslateAxis::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 116 · prototype

```
void UGizmoElementTranslateAxis::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033439)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033457"></a>

## UGizmoElementTranslateAxis::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 119 · prototype

```
void UGizmoElementTranslateAxis::BeginDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033440)

Комментарий исходника

```
Begin a delta interaction, recording the start state.
```

<a id="sym-1033458"></a>

## UGizmoElementTranslateAxis::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 122 · prototype

```
void UGizmoElementTranslateAxis::UpdateDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033441)

Комментарий исходника

```
Update the delta visualization with the current interaction state.
```

<a id="sym-1033459"></a>

## UGizmoElementTranslateAxis::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 125 · prototype

```
void UGizmoElementTranslateAxis::EndDelta()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033442)

Комментарий исходника

```
End the current delta interaction and hide delta visuals.
```

<a id="sym-1033460"></a>

## UGizmoElementTranslateAxis::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 142 · prototype

```
void UGizmoElementTranslateAxis::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033443)

Комментарий исходника

```
Propagates the current Style properties to all child visual elements.
```

<a id="sym-1033461"></a>

## UGizmoElementTranslateAxis::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 189 · prototype

```
void UGizmoElementTranslateAxis::FState::Initialize(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033444)

Комментарий исходника

```
Populates all fields from the given delta parameters at the start of an interaction.
```

<a id="sym-1033462"></a>

## UGizmoElementTranslateAxis::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateAxis.h, строка 192 · prototype

```
void UGizmoElementTranslateAxis::FState::Update(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033445)

Комментарий исходника

```
Updates fields from the given delta parameters during an ongoing interaction.
```

<a id="sym-1033463"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementTranslateAxisSet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033464"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::MakeAxisDeltaParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 20 · function

```
UGizmoElementTranslateAxis::FDeltaParameters UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::MakeAxisDeltaParameters(const UGizmoElementTranslateGroup::FDeltaParameters & InGroupParameters,const EAxis::Type InAxis)
```

AST · строки 20–37

```
22 Объявляет — UGizmoElementTranslateAxis::FDeltaParameters AxisDeltaParameters;
23 Записывает в AxisDeltaParameters.Transform значение InGroupParameters.Transform
24 Записывает в AxisDeltaParameters.TransformLocation2D значение InGroupParameters.TransformLocation2D
25 Записывает в AxisDeltaParameters.Translation значение InGroupParameters.Transform.GetLocation()
26 Записывает в AxisDeltaParameters.CoordinateSystem значение InGroupParameters.CoordinateSystem
27 Записывает в AxisDeltaParameters.PlaneNormal значение InGroupParameters.PlaneNormal
28 Записывает в AxisDeltaParameters.bIsIndirectInteraction значение InGroupParameters.bIsIndirectInteraction
29 Записывает в AxisDeltaParameters.AxisList значение InGroupParameters.AxisList
31 Записывает в AxisDeltaParameters.AxisDirection значение InGroupParameters.CoordinateSystem == EToolContextCoordinateSystem::Local ? InGroupParameters.Transform.GetUnitAxis(InAxis) : Internal::GetAxisVector(InAxis)
36 Возвращает AxisDeltaParameters
```

<a id="sym-1033465"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::ShouldShowElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 39 · function

```
bool UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::ShouldShowElement(const bool bInIsAlternateElement,const TFunction<FToolContextSnappingConfiguration ()> & InGetCurrentSnappingSettingsFunction)
```

AST · строки 39–78

```
41 Объявляет — auto GetCVarValue = []() -> int32 { constexpr const TCHAR* CVarName = TEXT("Editor.Gizmo.AlternateSnappingElements"); if (const IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false)) { return FMath::Clamp(DebugDrawCVar->GetInt(), 0, 2); } constexpr int32 DefaultValue = 0; return DefaultValue; };
53 Объявляет — const int32 AlternateSnappingElementsOption = GetCVarValue();
56 Если (AlternateSnappingElementsOption == 0)
58   Возвращает !bInIsAlternateElement
61 Объявляет — const FToolContextSnappingConfiguration& CurrentSnappingSettings = InGetCurrentSnappingSettingsFunction();
62 Объявляет — const bool bIsSnappingEnabled = CurrentSnappingSettings.bEnablePositionGridSnapping || CurrentSnappingSettings.ObjectTransform.bEnable;
65 Если (AlternateSnappingElementsOption == 1)
67   Возвращает bIsSnappingEnabled == bInIsAlternateElement
71 Если (AlternateSnappingElementsOption == 2)
73   Возвращает bIsSnappingEnabled != bInIsAlternateElement
77 Возвращает false
```

<a id="sym-1033466"></a>

## UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::ShouldShowElement::__anone90bab600102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 42 · function

```
int32 UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals::ShouldShowElement::__anone90bab600102()
```

Лямбда AST · строки 42–51

```
41 Захват лямбды — []
43 Объявляет — constexpr const TCHAR* CVarName = TEXT("Editor.Gizmo.AlternateSnappingElements");
44 Если (const IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
46   Возвращает FMath::Clamp(DebugDrawCVar->GetInt(), 0, 2)
49 Объявляет — constexpr int32 DefaultValue = 0;
50 Возвращает DefaultValue
```

<a id="sym-1033467"></a>

## FGizmoElementTranslateAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 82 · function

```
void FGizmoElementTranslateAxisStyleOverride::ApplyTo(FGizmoElementTranslateAxisStyle & InOutStyle) const
```

AST · строки 82–100

```
84 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
86 Если (Colors.IsSet())
88   Вызывает ApplyColorOverrides(InOutStyle.Colors, Colors.GetValue())
91 Если (Materials.IsSet())
93   Вызывает ApplyMaterialOverrides(InOutStyle.Materials, Materials.GetValue())
96 Если (VertexColorMaterial.IsSet())
98   Записывает в InOutStyle.VertexColorMaterial значение VertexColorMaterial.GetValue()
```

<a id="sym-1033468"></a>

## FGizmoElementTranslatePlanarStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 102 · function

```
void FGizmoElementTranslatePlanarStyleOverride::ApplyTo(FGizmoElementTranslatePlanarStyle & InOutStyle) const
```

AST · строки 102–120

```
104 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
106 Если (Colors.IsSet())
108   Вызывает ApplyColorOverrides(InOutStyle.Colors, Colors.GetValue())
111 Если (Materials.IsSet())
113   Вызывает ApplyMaterialOverrides(InOutStyle.Materials, Materials.GetValue())
116 Если (VertexColorMaterial.IsSet())
118   Записывает в InOutStyle.VertexColorMaterial значение VertexColorMaterial.GetValue()
```

<a id="sym-1033469"></a>

## UGizmoElementTranslateGroup::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 122 · function

```
void UGizmoElementTranslateGroup::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 122–208

```
124 Если (!ensure(RenderAPI))
126   Завершает вызов без значения
130 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
131 Если (UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState))
133   Вызывает ApplyUniformConstantScaleToTransform(CurrentRenderState.PixelToWorldScale, CurrentRenderState.LocalToWorldTransform)
135   Вызывает ForEachAxisElement([&](UGizmoElementTranslateAxis* InAxisElement) { if (InAxisElement) { InAxisElement->Render(RenderAPI, CurrentRenderState); } })
143   Если (PlanarXYElement)
145     Вызывает PlanarXYElement->Render(RenderAPI, CurrentRenderState)
148   Если (PlanarYZElement)
150     Вызывает PlanarYZElement->Render(RenderAPI, CurrentRenderState)
153   Если (PlanarXZElement)
155     Вызывает PlanarXZElement->Render(RenderAPI, CurrentRenderState)
158   Если (UniformElement)
160     Вызывает UniformElement->Render(RenderAPI, CurrentRenderState)
163   Если (UniformElementAlternate)
165     Вызывает UniformElementAlternate->Render(RenderAPI, CurrentRenderState)
168   Если (OriginElement)
170     Вызывает OriginElement->Render(RenderAPI, CurrentRenderState)
174 Если (IsInteracting())
177   Объявляет — FRenderTraversalState DeltaRenderState(RenderState);
178   Если (UpdateDeltaRenderState(RenderAPI, FVector::ZeroVector, DeltaRenderState))
180     Если (FMath::IsNearlyZero(DeltaRenderState.PixelToWorldScale))
182       Завершает вызов без значения
185     Объявляет — FRenderTraversalState UnscaledDeltaRenderState = DeltaRenderState;
186     Вызывает UnscaledDeltaRenderState.LocalToWorldTransform.SetScale3D(UnscaledDeltaRenderState.LocalToWorldTransform.GetScale3D() / DeltaRenderState.PixelToWorldScale)
188     Вызывает ApplyUniformConstantScaleToTransform(DeltaRenderState.PixelToWorldScale, DeltaRenderState.LocalToWorldTransform, true)
190     Объявляет — auto RenderDeltaElement = [&](UGizmoElementBase* InElement) { if (InElement) { InElement->Render(RenderAPI, DeltaRenderState); } };
198     Вызывает RenderDeltaElement(DeltaOriginElement)
200     Объявляет — const float DeltaLineLength = static_cast<float>(CurrentState.DistanceFromStart) / static_cast<float>(DeltaRenderState.PixelToWorldScale);
201     Если (!FMath::IsNearlyZero(DeltaLineLength))
203       Вызывает DeltaLineElement->SetHeight(DeltaLineLength)
204       Вызывает RenderDeltaElement(DeltaLineElement)
```

<a id="sym-1033470"></a>

## UGizmoElementTranslateGroup::Render::__anone90bab600202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 136 · function

```
UGizmoElementTranslateGroup::Render::__anone90bab600202(UGizmoElementTranslateAxis* InAxisElement)
```

Лямбда AST · строки 136–141

```
135 Захват лямбды — [&]
137 Если (InAxisElement)
139   Вызывает InAxisElement->Render(RenderAPI, CurrentRenderState)
```

<a id="sym-1033471"></a>

## UGizmoElementTranslateGroup::Render::__anone90bab600302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 191 · function

```
UGizmoElementTranslateGroup::Render::__anone90bab600302(UGizmoElementBase* InElement)
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [&]
192 Если (InElement)
194   Вызывает InElement->Render(RenderAPI, DeltaRenderState)
```

<a id="sym-1033472"></a>

## UGizmoElementTranslateGroup::IsInteracting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 210 · function

```
bool UGizmoElementTranslateGroup::IsInteracting() const
```

AST · строки 210–224

```
212 Перебор — for (const UGizmoElementBase* Element : Elements)
214   Если (Element)
216     Если (Element->GetElementInteractionState() == EGizmoElementInteractionState::Interacting)
218       Возвращает true
223 Возвращает false
```

<a id="sym-1033473"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 226 · function

```
void UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction()
```

AST · строки 226–269

```
229 Если (!GetCurrentSnappingSettingsFunction.IsSet())
231   Завершает вызов без значения
234 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals;
236 Если (UniformElement)
238   Объявляет — constexpr bool bIsAlternateElement = false;
240   Вызывает UniformElement->SetIsVisibleFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
247   Вызывает UniformElement->SetIsHittableFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction](const UGizmoViewContext*, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
253 Если (UniformElementAlternate)
255   Объявляет — constexpr bool bIsAlternateElement = true;
257   Вызывает UniformElementAlternate->SetIsVisibleFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
264   Вызывает UniformElementAlternate->SetIsHittableFunction([GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction](const UGizmoViewContext*, const FTransform&, const FVector&) -> bool { return ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction); })
```

<a id="sym-1033474"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 243 · function

```
bool UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600402( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&)
```

Лямбда AST · строки 243–245

```
240 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
244 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033475"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 248 · function

```
bool UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600502(const UGizmoViewContext*, const FTransform&, const FVector&)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
249 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033476"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 260 · function

```
bool UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600602( const FSceneView*, EViewInteractionState, EGizmoElementInteractionState, const FTransform&, const FVector&)
```

Лямбда AST · строки 260–262

```
257 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
261 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033477"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 265 · function

```
bool UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction::__anone90bab600702(const UGizmoViewContext*, const FTransform&, const FVector&)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [GetCurrentSnappingSettingsFunction = GetCurrentSnappingSettingsFunction]
266 Возвращает ShouldShowElement(bIsAlternateElement, GetCurrentSnappingSettingsFunction)
```

<a id="sym-1033478"></a>

## UGizmoElementTranslateGroup::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 271 · function

```
void UGizmoElementTranslateGroup::FState::Initialize(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 271–279

```
273 Записывает в Transform значение InParameters.Transform
274 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
275 Записывает в Translation значение InParameters.Transform.GetLocation()
276 Записывает в PlaneNormal значение InParameters.PlaneNormal
277 Записывает в AxisList значение InParameters.AxisList
278 Записывает в bIsSingleAxis значение UE::Editor::InteractiveToolsFramework::Internal::IsAxisSingular(AxisList)
```

<a id="sym-1033479"></a>

## UGizmoElementTranslateGroup::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 281 · function

```
void UGizmoElementTranslateGroup::FState::Update(const FDeltaParameters & InParameters)
```

Границы Ctags · строки 281–286

```
283 Записывает в Transform значение InParameters.Transform
284 Записывает в TransformLocation2D значение InParameters.TransformLocation2D
285 Записывает в Translation значение InParameters.Transform.GetLocation()
```

<a id="sym-1033480"></a>

## UGizmoElementTranslateGroup::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 288 · function

```
void UGizmoElementTranslateGroup::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId)
```

AST · строки 288–311

```
290 Если (InPartId == 0)
292   Вызывает ForEachAxisElement([&](UGizmoElementTranslateAxis* InAxisElement) { if (InAxisElement) { InAxisElement->DrawDebug(RenderAPI, InSettings); } })
300 Иначе
302   Вызывает ForEachSubElementRecursive([&](UGizmoElementBase* InElement) { if (UGizmoElementTranslateAxis* TranslateAxisElement = Cast<UGizmoElementTranslateAxis>(InElement)) { TranslateAxisElement->DrawDebug(RenderAPI, InSettings); } }, InPartId)
```

<a id="sym-1033481"></a>

## UGizmoElementTranslateGroup::DrawDebug::__anone90bab600802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 293 · function

```
UGizmoElementTranslateGroup::DrawDebug::__anone90bab600802(UGizmoElementTranslateAxis* InAxisElement)
```

Лямбда AST · строки 293–298

```
292 Захват лямбды — [&]
294 Если (InAxisElement)
296   Вызывает InAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033482"></a>

## UGizmoElementTranslateGroup::DrawDebug::__anone90bab600902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 303 · function

```
UGizmoElementTranslateGroup::DrawDebug::__anone90bab600902(UGizmoElementBase* InElement)
```

Лямбда AST · строки 303–308

```
302 Захват лямбды — [&]
304 Если (UGizmoElementTranslateAxis* TranslateAxisElement = Cast<UGizmoElementTranslateAxis>(InElement))
306   Вызывает TranslateAxisElement->DrawDebug(RenderAPI, InSettings)
```

<a id="sym-1033483"></a>

## UGizmoElementTranslateGroup::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 313 · function

```
void UGizmoElementTranslateGroup::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 313–324

```
315 Если (!bIsValid)
317   Завершает вызов без значения
320 Вызывает ForEachAxisElement([&](UGizmoElementTranslateAxis* InAxisElement) { InAxisElement->SetWidgetHost(InWidgetHost); })
```

<a id="sym-1033484"></a>

## UGizmoElementTranslateGroup::SetWidgetHost::__anone90bab600a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 321 · function

```
UGizmoElementTranslateGroup::SetWidgetHost::__anone90bab600a02(UGizmoElementTranslateAxis* InAxisElement)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [&]
322 Вызывает InAxisElement->SetWidgetHost(InWidgetHost)
```

<a id="sym-1033485"></a>

## UGizmoElementTranslateGroup::SetGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 326 · function

```
void UGizmoElementTranslateGroup::SetGetCurrentSnappingSettingsFunction(const TFunction<FToolContextSnappingConfiguration ()> & InFunction)
```

AST · строки 326–336

```
328 Записывает в GetCurrentSnappingSettingsFunction значение InFunction
330 Если (!bIsValid)
332   Завершает вызов без значения
335 Вызывает ApplyGetCurrentSnappingSettingsFunction()
```

<a id="sym-1033486"></a>

## UGizmoElementTranslateGroup::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 338 · function

```
void UGizmoElementTranslateGroup::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

AST · строки 338–362

```
340 Объявляет — auto SetAxisEnabled = [&](UGizmoElementTranslateAxis* InAxisElement, const EAxisList::Type InSingleAxis) -> bool { if (!InAxisElement) { return false; } const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis); InAxisElement->SetEnabled(bEnableAxis); return bEnableAxis; };
353 Объявляет — const bool bEnableX = SetAxisEnabled(AxisXElement, EAxisList::X);
354 Объявляет — const bool bEnableY = SetAxisEnabled(AxisYElement, EAxisList::Y);
355 Объявляет — const bool bEnableZ = SetAxisEnabled(AxisZElement, EAxisList::Z);
356 Объявляет — const bool bEnableAny = bEnableX || bEnableY || bEnableZ;
358 Если (OriginElement)
360   Вызывает OriginElement->SetEnabled(bEnableAny)
```

<a id="sym-1033487"></a>

## UGizmoElementTranslateGroup::SetAxisEnabled::__anone90bab600b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 341 · function

```
bool UGizmoElementTranslateGroup::SetAxisEnabled::__anone90bab600b02(UGizmoElementTranslateAxis* InAxisElement, const EAxisList::Type InSingleAxis)
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — [&]
342 Если (!InAxisElement)
344   Возвращает false
347 Объявляет — const bool bEnableAxis = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InSingleAxis);
348 Вызывает InAxisElement->SetEnabled(bEnableAxis)
350 Возвращает bEnableAxis
```

<a id="sym-1033488"></a>

## UGizmoElementTranslateGroup::SetPlanarEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 364 · function

```
void UGizmoElementTranslateGroup::SetPlanarEnabled(const EAxisList::Type InAxisListToEnable)
```

AST · строки 364–380

```
366 Объявляет — auto SetPlanarEnabled = [&](UGizmoElementBox* InPlanarElement, const EAxisList::Type InPlaneAxisPair) { if (!ensure(InPlanarElement)) { return; } const bool bEnablePlanar = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InPlaneAxisPair); InPlanarElement->SetEnabled(bEnablePlanar); };
377 Вызывает SetPlanarEnabled(PlanarXYElement, EAxisList::XY)
378 Вызывает SetPlanarEnabled(PlanarYZElement, EAxisList::YZ)
379 Вызывает SetPlanarEnabled(PlanarXZElement, EAxisList::XZ)
```

<a id="sym-1033489"></a>

## UGizmoElementTranslateGroup::SetPlanarEnabled::__anone90bab600c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 367 · function

```
UGizmoElementTranslateGroup::SetPlanarEnabled::__anone90bab600c02(UGizmoElementBox* InPlanarElement, const EAxisList::Type InPlaneAxisPair)
```

Лямбда AST · строки 367–375

```
366 Захват лямбды — [&]
368 Если (!ensure(InPlanarElement))
370   Завершает вызов без значения
373 Объявляет — const bool bEnablePlanar = static_cast<uint8>(InAxisListToEnable) & static_cast<uint8>(InPlaneAxisPair);
374 Вызывает InPlanarElement->SetEnabled(bEnablePlanar)
```

<a id="sym-1033490"></a>

## UGizmoElementTranslateGroup::SetUniformEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 382 · function

```
void UGizmoElementTranslateGroup::SetUniformEnabled(const bool bInEnable)
```

AST · строки 382–393

```
384 Если (UniformElement)
386   Вызывает UniformElement->SetEnabled(bInEnable)
389 Если (UniformElementAlternate)
391   Вызывает UniformElementAlternate->SetEnabled(bInEnable)
```

<a id="sym-1033491"></a>

## UGizmoElementTranslateGroup::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 395 · function

```
const FGizmoElementTranslateStyle & UGizmoElementTranslateGroup::GetStyle() const
```

Границы Ctags · строки 395–398

```
397 Возвращает Style
```

<a id="sym-1033492"></a>

## UGizmoElementTranslateGroup::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 400 · function

```
void UGizmoElementTranslateGroup::SetStyle(const FGizmoElementTranslateStyle & InStyle,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleX,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleY,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleZ,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleXY,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleYZ,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleXZ)
```

AST · строки 400–418

```
409 Записывает в Style значение InStyle
410 Записывает в StyleX значение InAxisStyleX
411 Записывает в StyleY значение InAxisStyleY
412 Записывает в StyleZ значение InAxisStyleZ
413 Записывает в PlanarXYStyle значение InPlanarStyleXY
414 Записывает в PlanarYZStyle значение InPlanarStyleYZ
415 Записывает в PlanarXZStyle значение InPlanarStyleXZ
417 Вызывает ApplyStyle()
```

<a id="sym-1033493"></a>

## UGizmoElementTranslateGroup::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 420 · function

```
UE::Geometry::FFrame3d UGizmoElementTranslateGroup::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

AST · строки 420–437

```
422 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
424 Возвращает MakeTransformedPlaneForAxisList( InTransform, InViewContext, InCoordinateSystem, InAxisList, [this](const EAxisList::Type AxisList) -> const UGizmoElementBox* { return GetPlanarElement(AxisList); }, [this](const EAxisList::Type AxisList) -> const IPlaneProvider* { return GetAxisElement(EAxis::FromAxisList(AxisList)); })
```

<a id="sym-1033494"></a>

## UGizmoElementTranslateGroup::MakePlane::__anone90bab600d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 430 · function

```
const UGizmoElementBox * UGizmoElementTranslateGroup::MakePlane::__anone90bab600d02(const EAxisList::Type AxisList)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [this]
431 Возвращает GetPlanarElement(AxisList)
```

<a id="sym-1033495"></a>

## UGizmoElementTranslateGroup::MakePlane::__anone90bab600e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 434 · function

```
const IPlaneProvider * UGizmoElementTranslateGroup::MakePlane::__anone90bab600e02(const EAxisList::Type AxisList)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Возвращает GetAxisElement(EAxis::FromAxisList(AxisList))
```

<a id="sym-1033496"></a>

## UGizmoElementTranslateGroup::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 439 · function

```
void UGizmoElementTranslateGroup::Setup(const uint32 InPartId,const EAxisList::Type InAxisList,const FGizmoElementTranslateStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ,const FPlanarParameters & InPlanarXY,const FPlanarParameters & InPlanarYZ,const FPlanarParameters & InPlanarXZ,const uint32 InUniformPartId)
```

AST · строки 439–652

```
451 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals;
453 Если (AxisXElement && AxisYElement && AxisZElement)
455   Завершает вызов без значения
460 Объявляет — auto MakeAxisElement = [&](const FAxisParameters& InParameters) { FGizmoElementTranslateAxisStyle AxisStyle = InStyle.AxisStyle; InParameters.StyleOverride.ApplyTo(AxisStyle); UGizmoElementTranslateAxis* AxisElement = NewObject<UGizmoElementTranslateAxis>(); AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle); return AxisElement; };
474 Записывает в AxisXElement значение MakeAxisElement(InAxisX)
475 Записывает в AxisYElement значение MakeAxisElement(InAxisY)
476 Записывает в AxisZElement значение MakeAxisElement(InAxisZ)
478 Вызывает Add(AxisXElement)
479 Вызывает Add(AxisYElement)
480 Вызывает Add(AxisZElement)
485 Объявляет — auto MakePlanarElement = [&](const FPlanarParameters& InParameters) { using namespace UE::Editor::InteractiveToolsFramework::Internal; FGizmoElementTranslatePlanarStyle PlanarStyle = InStyle.PlanarStyle; InParameters.StyleOverride.ApplyTo(PlanarStyle); const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InParameters.Axis); FVector Normal; FVector Up; FVector Side; GetAxisBasis<FVector::FReal>(PlaneNormalAxis, Normal, Up, Side); UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>(); BoxElement->SetPartIdentifier(InParameters.PartId, true); BoxElement->SetUpDirection(Up); BoxElement->SetSideDirection(Side); BoxElement->SetViewDependentType(EGizmoElementViewDependentType::Plane); BoxElement->SetViewDependentAxis(Normal); return BoxElement; };
509 Записывает в PlanarXYElement значение MakePlanarElement(InPlanarXY)
510 Записывает в PlanarYZElement значение MakePlanarElement(InPlanarYZ)
511 Записывает в PlanarXZElement значение MakePlanarElement(InPlanarXZ)
513 Вызывает Add(PlanarXYElement)
514 Вызывает Add(PlanarYZElement)
515 Вызывает Add(PlanarXZElement)
519 Если (!UniformElement)
521   Записывает в UniformElement значение NewObject<UGizmoElementRectangle>()
522   Вызывает UniformElement->SetPartIdentifier(InUniformPartId, true)
523   Вызывает UniformElement->SetHitPriority(10)
524   Вызывает UniformElement->SetUpDirection(FVector::UpVector)
525   Вызывает UniformElement->SetSideDirection(FVector::RightVector)
526   Вызывает UniformElement->SetCenter(FVector::ZeroVector)
527   Вызывает UniformElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
528   Вызывает UniformElement->SetViewAlignAxis(FVector::UpVector)
529   Вызывает UniformElement->SetViewAlignNormal(-FVector::ForwardVector)
530   Вызывает UniformElement->SetHitMesh(true)
531   Вызывает UniformElement->SetHitLine(false)
532   Вызывает UniformElement->SetDrawMesh(false)
533   Вызывает UniformElement->SetDrawLine(true)
534   Вызывает UniformElement->SetHoverLineThicknessMultiplier(1.5f)
535   Вызывает UniformElement->SetInteractLineThicknessMultiplier(1.5f)
536   Вызывает UniformElement->SetSelectLineThicknessMultiplier(1.0f)
538   Вызывает Add(UniformElement)
542 Если (!UniformElementAlternate)
544   Записывает в UniformElementAlternate значение NewObject<UGizmoElementCircle>()
545   Вызывает UniformElementAlternate->SetPartIdentifier(InUniformPartId, true)
546   Вызывает UniformElementAlternate->SetHitPriority(10)
547   Вызывает UniformElementAlternate->SetCenter(FVector::ZeroVector)
548   Вызывает UniformElementAlternate->SetAxisTangent(FVector::RightVector)
549   Вызывает UniformElementAlternate->SetAxisBitangent(FVector::UpVector)
550   Вызывает UniformElementAlternate->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
551   Вызывает UniformElementAlternate->SetViewAlignAxis(FVector::UpVector)
552   Вызывает UniformElementAlternate->SetViewAlignNormal(-FVector::ForwardVector)
553   Вызывает UniformElementAlternate->SetHitMesh(true)
554   Вызывает UniformElementAlternate->SetHitLine(false)
555   Вызывает UniformElementAlternate->SetDrawMesh(false)
556   Вызывает UniformElementAlternate->SetDrawLine(true)
557   Вызывает UniformElementAlternate->SetHoverLineThicknessMultiplier(1.5f)
558   Вызывает UniformElementAlternate->SetInteractLineThicknessMultiplier(1.5f)
559   Вызывает UniformElementAlternate->SetSelectLineThicknessMultiplier(1.0f)
561   Вызывает Add(UniformElementAlternate)
565 Если (!OriginElement)
567   Записывает в OriginElement значение NewObject<UGizmoElementCircle>()
568   Вызывает OriginElement->SetCenter(FVector::ZeroVector)
569   Вызывает OriginElement->SetAxisTangent(FVector::RightVector)
570   Вызывает OriginElement->SetAxisBitangent(FVector::UpVector)
571   Вызывает OriginElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
572   Вызывает OriginElement->SetViewAlignAxis(FVector::UpVector)
573   Вызывает OriginElement->SetViewAlignNormal(-FVector::ForwardVector)
575   Вызывает OriginElement->SetDrawMesh(true)
576   Вызывает OriginElement->SetHitMesh(false)
577   Вызывает OriginElement->SetVertexColor(FLinearColor::Transparent)
579   Вызывает OriginElement->SetDrawLine(false)
580   Вызывает OriginElement->SetHitLine(false)
582   Вызывает Add(OriginElement)
586 Объявляет — auto ApplyDeltaElementSettings = [&](UGizmoElementBase* InElement) { InElement->SetHittableState(false); InElement->SetEnabledForDefaultState(false); InElement->SetEnabledForHoveringState(false); InElement->SetEnabledForInteractingState(true); InElement->SetEnabledForSelectedState(false); InElement->SetEnabledForSubduedState(false); };
597 Если (!DeltaOriginElement)
599   Записывает в DeltaOriginElement значение NewObject<UGizmoElementCircle>()
600   Вызывает DeltaOriginElement->SetCenter(FVector::ZeroVector)
601   Вызывает DeltaOriginElement->SetAxisTangent(FVector::RightVector)
602   Вызывает DeltaOriginElement->SetAxisBitangent(FVector::UpVector)
603   Вызывает DeltaOriginElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
604   Вызывает DeltaOriginElement->SetViewAlignNormal(-FVector::ForwardVector)
606   Вызывает DeltaOriginElement->SetDrawMesh(true)
607   Вызывает DeltaOriginElement->SetHitMesh(false)
608   Вызывает DeltaOriginElement->SetVertexColor(FLinearColor::Transparent)
610   Вызывает DeltaOriginElement->SetDrawLine(true)
611   Вызывает DeltaOriginElement->SetHitLine(false)
613   Объявляет — constexpr float OtherStateLineThickness = 1.0f;
614   Вызывает DeltaOriginElement->SetHoverLineThicknessMultiplier(OtherStateLineThickness)
615   Вызывает DeltaOriginElement->SetInteractLineThicknessMultiplier(OtherStateLineThickness)
617   Вызывает ApplyDeltaElementSettings(DeltaOriginElement)
619   Вызывает DeltaOriginElement->SetVisibleState(false)
621   Вызывает Add(DeltaOriginElement)
624 Если (!DeltaLineElement)
626   Записывает в DeltaLineElement значение NewObject<UGizmoElementCylinder>()
627   Вызывает DeltaLineElement->SetBase(FVector::ZeroVector)
629   Вызывает ApplyDeltaElementSettings(DeltaLineElement)
631   Вызывает DeltaLineElement->SetVisibleState(false)
633   Вызывает Add(DeltaLineElement)
636 Вызывает SetPartIdentifier(InPartId, true)
638 Вызывает ApplyGetCurrentSnappingSettingsFunction()
640 Записывает в bIsValid значение true
642 Вызывает SetStyle( InStyle, InAxisX.StyleOverride, InAxisY.StyleOverride, InAxisZ.StyleOverride, InPlanarXY.StyleOverride, InPlanarYZ.StyleOverride, InPlanarXZ.StyleOverride)
651 Вызывает UpdateElements()
```

<a id="sym-1033497"></a>

## UGizmoElementTranslateGroup::Setup::__anone90bab600f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 461 · function

```
UGizmoElementTranslateGroup::Setup::__anone90bab600f02(const FAxisParameters& InParameters)
```

Лямбда AST · строки 461–472

```
460 Захват лямбды — [&]
462 Объявляет — FGizmoElementTranslateAxisStyle AxisStyle = InStyle.AxisStyle;
463 Вызывает InParameters.StyleOverride.ApplyTo(AxisStyle)
465 Объявляет — UGizmoElementTranslateAxis* AxisElement = NewObject<UGizmoElementTranslateAxis>();
466 Вызывает AxisElement->Setup( InParameters.PartId, InParameters.Axis, AxisStyle)
471 Возвращает AxisElement
```

<a id="sym-1033498"></a>

## UGizmoElementTranslateGroup::Setup::__anone90bab601002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 486 · function

```
UGizmoElementTranslateGroup::Setup::__anone90bab601002(const FPlanarParameters& InParameters)
```

Лямбда AST · строки 486–507

```
485 Захват лямбды — [&]
487 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
489 Объявляет — FGizmoElementTranslatePlanarStyle PlanarStyle = InStyle.PlanarStyle;
490 Вызывает InParameters.StyleOverride.ApplyTo(PlanarStyle)
492 Объявляет — const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InParameters.Axis);
494 Объявляет — FVector Normal;
495 Объявляет — FVector Up;
496 Объявляет — FVector Side;
497 Вызывает GetAxisBasis<FVector::FReal>(PlaneNormalAxis, Normal, Up, Side)
499 Объявляет — UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>();
500 Вызывает BoxElement->SetPartIdentifier(InParameters.PartId, true)
501 Вызывает BoxElement->SetUpDirection(Up)
502 Вызывает BoxElement->SetSideDirection(Side)
503 Вызывает BoxElement->SetViewDependentType(EGizmoElementViewDependentType::Plane)
504 Вызывает BoxElement->SetViewDependentAxis(Normal)
506 Возвращает BoxElement
```

<a id="sym-1033499"></a>

## UGizmoElementTranslateGroup::Setup::__anone90bab601102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 587 · function

```
UGizmoElementTranslateGroup::Setup::__anone90bab601102(UGizmoElementBase* InElement)
```

Лямбда AST · строки 587–594

```
586 Захват лямбды — [&]
588 Вызывает InElement->SetHittableState(false)
589 Вызывает InElement->SetEnabledForDefaultState(false)
590 Вызывает InElement->SetEnabledForHoveringState(false)
591 Вызывает InElement->SetEnabledForInteractingState(true)
592 Вызывает InElement->SetEnabledForSelectedState(false)
593 Вызывает InElement->SetEnabledForSubduedState(false)
```

<a id="sym-1033500"></a>

## UGizmoElementTranslateGroup::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 654 · function

```
void UGizmoElementTranslateGroup::UpdateElements()
```

AST · строки 654–693

```
656 Если (!bIsValid)
658   Завершает вызов без значения
661 Объявляет — auto UpdateAxisElement = [&](UGizmoElementTranslateAxis* InAxisElement) { if (!ensure(InAxisElement)) { return; } InAxisElement->UpdateElements(); };
671 Вызывает UpdateAxisElement(AxisXElement)
672 Вызывает UpdateAxisElement(AxisYElement)
673 Вызывает UpdateAxisElement(AxisZElement)
675 Объявляет — constexpr float OriginElementViewDepthOffset = 10.0f;
678 Если (OriginElement)
680   Вызывает OriginElement->SetViewDepthOffset(-(static_cast<float>(OriginElement->GetRadius()) * 2.0f + OriginElementViewDepthOffset))
684 Если (DeltaOriginElement)
686   Вызывает DeltaOriginElement->SetViewDepthOffset(-OriginElementViewDepthOffset)
690 Если (DeltaLineElement)
```

<a id="sym-1033501"></a>

## UGizmoElementTranslateGroup::UpdateElements::__anone90bab601202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 662 · function

```
UGizmoElementTranslateGroup::UpdateElements::__anone90bab601202(UGizmoElementTranslateAxis* InAxisElement)
```

Лямбда AST · строки 662–669

```
661 Захват лямбды — [&]
663 Если (!ensure(InAxisElement))
665   Завершает вызов без значения
668 Вызывает InAxisElement->UpdateElements()
```

<a id="sym-1033502"></a>

## UGizmoElementTranslateGroup::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 695 · function

```
UGizmoElementTranslateAxis * UGizmoElementTranslateGroup::GetAxisElement(const EAxis::Type InAxis) const
```

AST · строки 695–725

```
697 Выбор ветви — switch (InAxis)
699   Ветка EAxis::X
700     Если (ensure(AxisXElement))
702       Возвращает AxisXElement
704     Выходит из ближайшего цикла или switch — break;
706   Ветка EAxis::Y
707     Если (ensure(AxisYElement))
709       Возвращает AxisYElement
711     Выходит из ближайшего цикла или switch — break;
713   Ветка EAxis::Z
714     Если (ensure(AxisZElement))
716       Возвращает AxisZElement
718     Выходит из ближайшего цикла или switch — break;
720   Ветка default
721     Возвращает nullptr
724 Возвращает nullptr
```

<a id="sym-1033503"></a>

## UGizmoElementTranslateGroup::GetPlanarElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 727 · function

```
UGizmoElementBox * UGizmoElementTranslateGroup::GetPlanarElement(const EAxisList::Type InAxis) const
```

AST · строки 727–757

```
729 Выбор ветви — switch (InAxis)
731   Ветка EAxisList::XY
732     Если (ensure(PlanarXYElement))
734       Возвращает PlanarXYElement
736     Выходит из ближайшего цикла или switch — break;
738   Ветка EAxisList::YZ
739     Если (ensure(PlanarYZElement))
741       Возвращает PlanarYZElement
743     Выходит из ближайшего цикла или switch — break;
745   Ветка EAxisList::XZ
746     Если (ensure(PlanarXZElement))
748       Возвращает PlanarXZElement
750     Выходит из ближайшего цикла или switch — break;
752   Ветка default
753     Возвращает nullptr
756 Возвращает nullptr
```

<a id="sym-1033504"></a>

## UGizmoElementTranslateGroup::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 759 · function

```
void UGizmoElementTranslateGroup::ApplyStyle()
```

AST · строки 759–930

```
761 Если (!bIsValid)
763   Завершает вызов без значения
766 Если (Style.Colors.Default.IsSet())
768   Вызывает SetVertexColor(Style.Colors.Default.GetValue())
771 Объявляет — auto UpdateAxisElement = [&](UGizmoElementTranslateAxis* InAxisElement, const FGizmoElementTranslateAxisStyleOverride& InAxisStyleOverride) { if (!ensure(InAxisElement)) { return; } FGizmoElementTranslateAxisStyle AxisStyle = Style.AxisStyle; InAxisStyleOverride.ApplyTo(AxisStyle); InAxisElement->SetStyle(AxisStyle); };
784 Вызывает UpdateAxisElement(AxisXElement, StyleX)
785 Вызывает UpdateAxisElement(AxisYElement, StyleY)
786 Вызывает UpdateAxisElement(AxisZElement, StyleZ)
788 Объявляет — const float SizeCoefficient = Style.SizeCoefficient.Get(1.0f);
790 Объявляет — auto UpdatePlanarElement = [&, SizeCoefficient](UGizmoElementBox* InPlanarElement, const FGizmoElementTranslatePlanarStyleOverride& InPlanarStyleOverride, const EAxisList::Type InPlaneAxis) { if (!InPlanarElement) { return; } using namespace UE::Editor::InteractiveToolsFramework::Internal; FGizmoElementTranslatePlanarStyle PlanarStyle = Style.PlanarStyle; InPlanarStyleOverride.ApplyTo(PlanarStyle); const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InPlaneAxis); // The two vectors below are used for positive offsets, so we convert them from cartesian (might be negative) to UE handedness, depending on the current coordinate system FVector UnusedForwardAxis; FVector PositiveUpDirection; FVector PositiveSideDirection; GetSignedAxisBasis(PlaneNormalAxis, UnusedForwardAxis, PositiveUpDirection, PositiveSideDirection); const float PlanarSize = PlanarStyle.Size * PlanarStyle.SizeMultiplier; // Prevent the handles from being centered (or negative) const float MinOffsetFromOrigin = PlanarSize * 0.5f; const FVector PlanarHandleCenter = (PositiveUpDirection + PositiveSideDirection) * FMath::Max(MinOffsetFromOrigin, PlanarStyle.OffsetFromOrigin) * SizeCoefficient; InPlanarElement->SetCenter(PlanarHandleCenter); InPlanarElement->SetDimensions(FVector(PlanarStyle.Thickness * PlanarStyle.LineThicknessMultiplier, PlanarSize, PlanarSize) * SizeCoefficient); using namespace UE::Editor::InteractiveToolsFramework; ApplyMaterialsToElement(InPlanarElement, PlanarStyle.Materials); ApplyColorsToElement(InPlanarElement, PlanarStyle.Colors); InPlanarElement->SetPixelHitDistanceThreshold(PlanarStyle.PixelHitDistanceThreshold); };
827 Вызывает UpdatePlanarElement(PlanarXYElement, PlanarXYStyle, EAxisList::XY)
828 Вызывает UpdatePlanarElement(PlanarYZElement, PlanarYZStyle, EAxisList::YZ)
829 Вызывает UpdatePlanarElement(PlanarXZElement, PlanarXZStyle, EAxisList::XZ)
831 Объявляет — auto UpdateUniformElement = [Style = Style, SizeCoefficient](UGizmoElementLineBase* InElement) { const FGizmoElementTranslateUniformStyle& UniformStyle = Style.UniformStyle; UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, UniformStyle.Materials); UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, UniformStyle.Colors); UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, UniformStyle.LineColors); InElement->SetLineThickness( FMath::Max(Style.MinLineThickness, UniformStyle.LineThickness * Style.LineThicknessMultiplier) * SizeCoefficient); InElement->SetPixelHitDistanceThreshold(UniformStyle.PixelHitDistanceThreshold); InElement->SetMinimumPixelHitDistanceThreshold(UniformStyle.MinimumPixelHitDistanceThreshold); };
846 Объявляет — const FGizmoElementTranslateUniformStyle& UniformStyle = Style.UniformStyle;
847 Объявляет — const float UniformSize = UniformStyle.Size * UniformStyle.SizeMultiplier * SizeCoefficient;
850 Если (UniformElement)
852   Вызывает UpdateUniformElement(UniformElement)
854   Вызывает UniformElement->SetHeight(UniformSize)
855   Вызывает UniformElement->SetWidth(UniformSize)
858 Если (UniformElementAlternate)
860   Вызывает UpdateUniformElement(UniformElementAlternate)
862   Вызывает UniformElementAlternate->SetRadius(UniformSize * 0.5f)
866 Если (OriginElement)
868   Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(OriginElement, Style.AxisStyle.Colors)
870   Вызывает OriginElement->SetMaterial(Style.AxisStyle.VertexColorMaterial)
871   Вызывает OriginElement->SetHoverMaterial(Style.AxisStyle.VertexColorMaterial)
872   Вызывает OriginElement->SetInteractMaterial(Style.AxisStyle.VertexColorMaterial)
874   Вызывает OriginElement->SetRadius(Style.OriginRadius * SizeCoefficient)
875   Вызывает OriginElement->SetVertexColor(Style.UniformStyle.Colors.Default.Get(FLinearColor::White))
877   Вызывает OriginElement->SetLineColor(FLinearColor::Transparent)
878   Вызывает OriginElement->SetHoverLineColor(FLinearColor::Black)
879   Вызывает OriginElement->SetInteractLineColor(FLinearColor::Black)
881   Объявляет — constexpr float OtherStateRadiusMultiplier = 2.0f;
882   Вызывает OriginElement->SetHoverRadiusMultiplier(OtherStateRadiusMultiplier)
883   Вызывает OriginElement->SetInteractRadiusMultiplier(OtherStateRadiusMultiplier)
887 Объявляет — auto ApplyDeltaElementSettings = [&](UGizmoElementBase* InElement) { UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.AxisStyle.Materials); UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.AxisStyle.Colors); };
894 Если (DeltaOriginElement)
896   Вызывает ApplyDeltaElementSettings(DeltaOriginElement)
898   Вызывает DeltaOriginElement->SetRadius(Style.OriginRadius * 2.0f * SizeCoefficient)
900   Вызывает DeltaOriginElement->SetMaterial(Style.AxisStyle.VertexColorMaterial)
901   Вызывает DeltaOriginElement->SetHoverMaterial(Style.AxisStyle.VertexColorMaterial)
902   Вызывает DeltaOriginElement->SetInteractMaterial(Style.AxisStyle.VertexColorMaterial)
904   Вызывает DeltaOriginElement->SetLineColor(FLinearColor::Transparent)
905   Вызывает DeltaOriginElement->SetHoverLineColor(FLinearColor::Black)
906   Вызывает DeltaOriginElement->SetInteractLineColor(FLinearColor::Black)
908   Вызывает DeltaOriginElement->SetLineThickness(FMath::Max(Style.MinLineThickness, Style.OriginLineThickness * SizeCoefficient))
910   Вызывает DeltaOriginElement->SetVisibleState(false)
914 Если (DeltaLineElement)
916   Вызывает DeltaLineElement->SetDirection(FVector::RightVector)
917   Вызывает DeltaLineElement->SetHeight(100.0f * SizeCoefficient)
919   Вызывает DeltaLineElement->SetRadius(FMath::Max(Style.MinLineThickness * 0.5f, Style.DeltaLineThickness.Get(Style.AxisStyle.LineThickness) * 0.5f * Style.AxisStyle.LineThicknessMultiplier) * SizeCoefficient)
921   Вызывает DeltaLineElement->SetIsDashed(true)
922   Вызывает DeltaLineElement->SetDashParameters(Style.DeltaLineDashSpacing, Style.DeltaLineDashGapSpacing)
924   Вызывает DeltaLineElement->SetScreenSpace(true)
926   Вызывает ApplyDeltaElementSettings(DeltaLineElement)
928   Вызывает DeltaLineElement->SetVisibleState(false)
```

<a id="sym-1033505"></a>

## UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 772 · function

```
UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601302(UGizmoElementTranslateAxis* InAxisElement, const FGizmoElementTranslateAxisStyleOverride& InAxisStyleOverride)
```

Лямбда AST · строки 772–782

```
771 Захват лямбды — [&]
773 Если (!ensure(InAxisElement))
775   Завершает вызов без значения
778 Объявляет — FGizmoElementTranslateAxisStyle AxisStyle = Style.AxisStyle;
779 Вызывает InAxisStyleOverride.ApplyTo(AxisStyle)
781 Вызывает InAxisElement->SetStyle(AxisStyle)
```

<a id="sym-1033506"></a>

## UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 791 · function

```
UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601402(UGizmoElementBox* InPlanarElement, const FGizmoElementTranslatePlanarStyleOverride& InPlanarStyleOverride, const EAxisList::Type InPlaneAxis)
```

Лямбда AST · строки 791–825

```
790 Захват лямбды — [&, SizeCoefficient]
792 Если (!InPlanarElement)
794   Завершает вызов без значения
797 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Internal;
799 Объявляет — FGizmoElementTranslatePlanarStyle PlanarStyle = Style.PlanarStyle;
800 Вызывает InPlanarStyleOverride.ApplyTo(PlanarStyle)
802 Объявляет — const EAxisList::Type PlaneNormalAxis = GetPlaneNormalAxis(InPlaneAxis);
805 Объявляет — FVector UnusedForwardAxis;
806 Объявляет — FVector PositiveUpDirection;
807 Объявляет — FVector PositiveSideDirection;
808 Вызывает GetSignedAxisBasis(PlaneNormalAxis, UnusedForwardAxis, PositiveUpDirection, PositiveSideDirection)
810 Объявляет — const float PlanarSize = PlanarStyle.Size * PlanarStyle.SizeMultiplier;
813 Объявляет — const float MinOffsetFromOrigin = PlanarSize * 0.5f;
814 Объявляет — const FVector PlanarHandleCenter = (PositiveUpDirection + PositiveSideDirection) * FMath::Max(MinOffsetFromOrigin, PlanarStyle.OffsetFromOrigin) * SizeCoefficient;
816 Вызывает InPlanarElement->SetCenter(PlanarHandleCenter)
817 Вызывает InPlanarElement->SetDimensions(FVector(PlanarStyle.Thickness * PlanarStyle.LineThicknessMultiplier, PlanarSize, PlanarSize) * SizeCoefficient)
819 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
821 Вызывает ApplyMaterialsToElement(InPlanarElement, PlanarStyle.Materials)
822 Вызывает ApplyColorsToElement(InPlanarElement, PlanarStyle.Colors)
824 Вызывает InPlanarElement->SetPixelHitDistanceThreshold(PlanarStyle.PixelHitDistanceThreshold)
```

<a id="sym-1033507"></a>

## UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 832 · function

```
UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601502(UGizmoElementLineBase* InElement)
```

Лямбда AST · строки 832–844

```
831 Захват лямбды — [Style = Style, SizeCoefficient]
833 Объявляет — const FGizmoElementTranslateUniformStyle& UniformStyle = Style.UniformStyle;
835 Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, UniformStyle.Materials)
836 Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, UniformStyle.Colors)
837 Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, UniformStyle.LineColors)
839 Вызывает InElement->SetLineThickness( FMath::Max(Style.MinLineThickness, UniformStyle.LineThickness * Style.LineThicknessMultiplier) * SizeCoefficient)
842 Вызывает InElement->SetPixelHitDistanceThreshold(UniformStyle.PixelHitDistanceThreshold)
843 Вызывает InElement->SetMinimumPixelHitDistanceThreshold(UniformStyle.MinimumPixelHitDistanceThreshold)
```

<a id="sym-1033508"></a>

## UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 888 · function

```
UGizmoElementTranslateGroup::ApplyStyle::__anone90bab601602(UGizmoElementBase* InElement)
```

Лямбда AST · строки 888–891

```
887 Захват лямбды — [&]
889 Вызывает UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(InElement, Style.AxisStyle.Materials)
890 Вызывает UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(InElement, Style.AxisStyle.Colors)
```

<a id="sym-1033509"></a>

## UGizmoElementTranslateGroup::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 932 · function

```
void UGizmoElementTranslateGroup::BeginDelta(const FDeltaParameters & InParameters)
```

AST · строки 932–962

```
934 Записывает в bIsShowingDelta значение true
935 Вызывает StartState.Initialize(InParameters)
936 Записывает в CurrentState значение StartState
938 Вызывает ForEachAxisElementByList([&](UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals; const UGizmoElementTranslateAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis); InAxisElement->BeginDelta(AxisDeltaParameters); } }, StartState.AxisList)
950 Если (DeltaOriginElement)
952   Вызывает DeltaOriginElement->SetVisibleState(EnumHasAllFlags(Style.ShowFlags, EGizmoElementTranslateShowFlags::DeltaOrigin))
955 Если (DeltaLineElement)
957   Вызывает DeltaLineElement->SetVisibleState(EnumHasAllFlags(Style.ShowFlags, EGizmoElementTranslateShowFlags::DeltaLine))
961 Вызывает UpdateDelta(InParameters)
```

<a id="sym-1033510"></a>

## UGizmoElementTranslateGroup::BeginDelta::__anone90bab601702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 939 · function

```
UGizmoElementTranslateGroup::BeginDelta::__anone90bab601702(UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 939–947

```
938 Захват лямбды — [&]
940 Если (InAxisElement)
942   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals;
943   Объявляет — const UGizmoElementTranslateAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis);
945   Вызывает InAxisElement->BeginDelta(AxisDeltaParameters)
```

<a id="sym-1033511"></a>

## UGizmoElementTranslateGroup::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 964 · function

```
void UGizmoElementTranslateGroup::UpdateDelta(const FDeltaParameters & InParameters)
```

AST · строки 964–993

```
966 Вызывает CurrentState.Update(InParameters)
968 Объявляет — const FVector StartTranslation = StartState.Translation;
969 Объявляет — const FVector CurrentTranslation = CurrentState.Translation;
971 Объявляет — const FVector StartToCurrent = CurrentTranslation - StartTranslation;
972 Объявляет — const double Length = StartToCurrent.Length();
975 Если (DeltaLineElement)
977   Записывает в CurrentState.DistanceFromStart значение Length
978   Вызывает DeltaLineElement->SetHeight(static_cast<float>(Length))
979   Вызывает DeltaLineElement->SetDirection(StartToCurrent.GetSafeNormal())
982 Вызывает ForEachAxisElementByList([&](UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals; const UGizmoElementTranslateAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis); InAxisElement->UpdateDelta(AxisDeltaParameters); } }, StartState.AxisList)
```

<a id="sym-1033512"></a>

## UGizmoElementTranslateGroup::UpdateDelta::__anone90bab601802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 983 · function

```
UGizmoElementTranslateGroup::UpdateDelta::__anone90bab601802(UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 983–991

```
982 Захват лямбды — [&]
984 Если (InAxisElement)
986   Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private::GizmoElementTranslateAxisSetLocals;
987   Объявляет — const UGizmoElementTranslateAxis::FDeltaParameters AxisDeltaParameters = MakeAxisDeltaParameters(InParameters, InAxis);
989   Вызывает InAxisElement->UpdateDelta(AxisDeltaParameters)
```

<a id="sym-1033513"></a>

## UGizmoElementTranslateGroup::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 995 · function

```
void UGizmoElementTranslateGroup::EndDelta()
```

AST · строки 995–1021

```
997 Записывает в bIsShowingDelta значение false
998 Записывает в StartState значение CurrentState
1000 Если (DeltaOriginElement)
1002   Вызывает DeltaOriginElement->SetVisibleState(false)
1005 Если (DeltaLineElement)
1007   Вызывает DeltaLineElement->SetVisibleState(false)
1010 Если (StartState.bIsSingleAxis)
1012   Вызывает ForEachAxisElementByList([&](UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis) { if (InAxisElement) { InAxisElement->EndDelta(); } }, StartState.AxisList)
```

<a id="sym-1033514"></a>

## UGizmoElementTranslateGroup::EndDelta::__anone90bab601902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 1013 · function

```
UGizmoElementTranslateGroup::EndDelta::__anone90bab601902(UGizmoElementTranslateAxis* InAxisElement, const EAxis::Type InAxis)
```

Лямбда AST · строки 1013–1018

```
1012 Захват лямбды — [&]
1014 Если (InAxisElement)
1016   Вызывает InAxisElement->EndDelta()
```

<a id="sym-1033515"></a>

## UGizmoElementTranslateGroup::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 1023 · function

```
void UGizmoElementTranslateGroup::ForEachAxisElement(const TFunctionRef<void (UGizmoElementTranslateAxis * InElement)> & InFunc) const
```

AST · строки 1023–1039

```
1025 Если (AxisXElement)
1027   Вызывает InFunc(AxisXElement)
1030 Если (AxisYElement)
1032   Вызывает InFunc(AxisYElement)
1035 Если (AxisZElement)
1037   Вызывает InFunc(AxisZElement)
```

<a id="sym-1033516"></a>

## UGizmoElementTranslateGroup::ForEachAxisElementByList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 1041 · function

```
void UGizmoElementTranslateGroup::ForEachAxisElementByList(const TFunctionRef<void (UGizmoElementTranslateAxis * InElement,const EAxis::Type InAxis)> & InFunc,const EAxisList::Type InAxisList) const
```

AST · строки 1041–1058

```
1045 Объявляет — auto CallOnElement = [&](UGizmoElementTranslateAxis* InElement, const EAxis::Type InAxis, const EAxisList::Type InAxisXYZ, const EAxisList::Type InAxisLUF) { if ((EnumHasAnyFlags(InAxisList, InAxisXYZ) || EnumHasAnyFlags(InAxisList, InAxisLUF)) && InElement) { InFunc(InElement, InAxis); } };
1055 Вызывает CallOnElement(AxisXElement, EAxis::X, EAxisList::X, EAxisList::Forward)
1056 Вызывает CallOnElement(AxisYElement, EAxis::Y, EAxisList::Y, EAxisList::Left)
1057 Вызывает CallOnElement(AxisZElement, EAxis::Z, EAxisList::Z, EAxisList::Up)
```

<a id="sym-1033517"></a>

## UGizmoElementTranslateGroup::ForEachAxisElementByList::__anone90bab601a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 1046 · function

```
UGizmoElementTranslateGroup::ForEachAxisElementByList::__anone90bab601a02(UGizmoElementTranslateAxis* InElement, const EAxis::Type InAxis, const EAxisList::Type InAxisXYZ, const EAxisList::Type InAxisLUF)
```

Лямбда AST · строки 1046–1053

```
1045 Захват лямбды — [&]
1047 Если ((EnumHasAnyFlags(InAxisList, InAxisXYZ) || EnumHasAnyFlags(InAxisList, InAxisLUF)) && InElement)
1051   Вызывает InFunc(InElement, InAxis)
```

<a id="sym-1033518"></a>

## UGizmoElementTranslateGroup::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.cpp, строка 1060 · function

```
bool UGizmoElementTranslateGroup::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

AST · строки 1060–1083

```
1064 Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
1065 Вызывает check(SceneView)
1066 Объявляет — const UE::GizmoRenderingUtil::FSceneViewWrapper SceneViewInterface(*SceneView);
1068 Объявляет — const FVector4 ScreenSpaceStart = SceneView->WorldToScreen(StartState.Translation);
1072 Объявляет — const bool bIsBehindCamera = ScreenSpaceStart.W <= 0.0;
1073 Объявляет — const FVector& ReferencePoint = bIsBehindCamera ? CurrentState.Translation : StartState.Translation;
1074 Объявляет — const double ScreenSpaceDepth = bIsBehindCamera ? SceneView->WorldToScreen(CurrentState.Translation).W : ScreenSpaceStart.W;
1076 Записывает в InOutRenderState.PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale<double>(&SceneViewInterface, ReferencePoint)
1077 Записывает в InOutRenderState.DepthAtPixelToWorldReferencePoint значение ScreenSpaceDepth
1078 Вызывает InOutRenderState.LocalToWorldTransform.SetRotation(FQuat::Identity)
1079 Вызывает InOutRenderState.LocalToWorldTransform.SetTranslation(StartState.Translation)
1080 Вызывает InOutRenderState.LocalToWorldTransform.SetScale3D(FVector::OneVector)
1082 Возвращает UpdateRenderState(RenderAPI, InLocalOrigin, InOutRenderState)
```

<a id="sym-1033519"></a>

## FGizmoElementTranslateAxisStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 43 · prototype

```
void FGizmoElementTranslateAxisStyleOverride::ApplyTo(FGizmoElementTranslateAxisStyle & InOutStyle) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033467)

Комментарий исходника

```
Applies the overrides, if set, to the given Style.
```

<a id="sym-1033520"></a>

## FGizmoElementTranslatePlanarStyleOverride::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 65 · prototype

```
void FGizmoElementTranslatePlanarStyleOverride::ApplyTo(FGizmoElementTranslatePlanarStyle & InOutStyle) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033468)

Комментарий исходника

```
Applies the overrides, if set, to the given Style.
```

<a id="sym-1033521"></a>

## UGizmoElementTranslateGroup::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 127 · prototype

```
void UGizmoElementTranslateGroup::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033469)

Комментарий исходника

```
~ Begin UGizmoElementBase
```

<a id="sym-1033522"></a>

## UGizmoElementTranslateGroup::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 131 · prototype

```
void UGizmoElementTranslateGroup::DrawDebug(IToolsContextRenderAPI * RenderAPI,const FGizmoDebugSettings & InSettings,const uint32 InPartId=0)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033480)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1033523"></a>

## UGizmoElementTranslateGroup::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 135 · prototype

```
void UGizmoElementTranslateGroup::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033483)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033524"></a>

## UGizmoElementTranslateGroup::SetGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 138 · prototype

```
void UGizmoElementTranslateGroup::SetGetCurrentSnappingSettingsFunction(const TFunction<FToolContextSnappingConfiguration ()> & InFunction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033485)

Комментарий исходника

```
Sets a function that provides the current snapping settings to use during interaction.
```

<a id="sym-1033525"></a>

## UGizmoElementTranslateGroup::SetAxisEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 141 · prototype

```
void UGizmoElementTranslateGroup::SetAxisEnabled(const EAxisList::Type InAxisListToEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033486)

Комментарий исходника

```
Enables the elements specified in the provided AxisList, and disables those that aren't.
```

<a id="sym-1033526"></a>

## UGizmoElementTranslateGroup::SetPlanarEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 144 · prototype

```
void UGizmoElementTranslateGroup::SetPlanarEnabled(const EAxisList::Type InAxisListToEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033488)

Комментарий исходника

```
Enables the planar elements specified in the provided AxisList and disables those that aren't.
```

<a id="sym-1033527"></a>

## UGizmoElementTranslateGroup::SetUniformEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 147 · prototype

```
void UGizmoElementTranslateGroup::SetUniformEnabled(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033490)

Комментарий исходника

```
Enables the uniform screen-space element.
```

<a id="sym-1033528"></a>

## UGizmoElementTranslateGroup::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 150 · prototype

```
const FGizmoElementTranslateStyle & UGizmoElementTranslateGroup::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033491)

Комментарий исходника

```
Returns the current shared translation style.
```

<a id="sym-1033529"></a>

## UGizmoElementTranslateGroup::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 153 · prototype

```
void UGizmoElementTranslateGroup::SetStyle(const FGizmoElementTranslateStyle & InStyle,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleX,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleY,const FGizmoElementTranslateAxisStyleOverride & InAxisStyleZ,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleXY,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleYZ,const FGizmoElementTranslatePlanarStyleOverride & InPlanarStyleXZ)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033492)

Комментарий исходника

```
Sets and applies the given Style + Overrides.
```

<a id="sym-1033530"></a>

## UGizmoElementTranslateGroup::MakePlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 164 · prototype

```
UE::Geometry::FFrame3d UGizmoElementTranslateGroup::MakePlane(const FTransform & InTransform,const UGizmoViewContext * InViewContext,const EToolContextCoordinateSystem InCoordinateSystem,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033493)

Комментарий исходника

```
Creates the interaction plane for the active translate axis or plane, transformed into the provided coordinate space.
```

<a id="sym-1033531"></a>

## UGizmoElementTranslateGroup::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 181 · prototype

```
void UGizmoElementTranslateGroup::Setup(const uint32 InPartId,const EAxisList::Type InAxisList,const FGizmoElementTranslateStyle & InStyle,const FAxisParameters & InAxisX,const FAxisParameters & InAxisY,const FAxisParameters & InAxisZ,const FPlanarParameters & InPlanarXY,const FPlanarParameters & InPlanarYZ,const FPlanarParameters & InPlanarXZ,const uint32 InUniformPartId)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033496)

Комментарий исходника

```
Initialize the translation group with all axis, planar, and uniform elements.
Must be called before the group can render or receive interactions.
@param InPartId Base part identifier for the group.
@param InAxisList Which axes to initially enable.
@param InStyle Shared visual style for all translation elements.
@param InAxisX Parameters for the X axis element.
@param InAxisY Parameters for the Y axis element.
@param InAxisZ Parameters for the Z axis element.
@param InPlanarXY Parameters for the XY planar element.
@param InPlanarYZ Parameters for the YZ planar element.
@param InPlanarXZ Parameters for the XZ planar element.
@param InUniformPartId Part identifier for the uniform screen-space element.
```

<a id="sym-1033532"></a>

## UGizmoElementTranslateGroup::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 194 · prototype

```
void UGizmoElementTranslateGroup::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033500)

Комментарий исходника

```
Rebuilds child elements to reflect the current style. Call after modifying style properties.
```

<a id="sym-1033533"></a>

## UGizmoElementTranslateGroup::BeginDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 197 · prototype

```
void UGizmoElementTranslateGroup::BeginDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033509)

Комментарий исходника

```
Begin a delta interaction, recording the start state. Propagates to the active axis element.
```

<a id="sym-1033534"></a>

## UGizmoElementTranslateGroup::UpdateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 200 · prototype

```
void UGizmoElementTranslateGroup::UpdateDelta(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033511)

Комментарий исходника

```
Update the delta visualization with the current interaction state.
```

<a id="sym-1033535"></a>

## UGizmoElementTranslateGroup::EndDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 203 · prototype

```
void UGizmoElementTranslateGroup::EndDelta()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033513)

Комментарий исходника

```
End the current delta interaction and hide delta visuals.
```

<a id="sym-1033536"></a>

## UGizmoElementTranslateGroup::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 206 · prototype

```
UGizmoElementTranslateAxis * UGizmoElementTranslateGroup::GetAxisElement(const EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033502)

Комментарий исходника

```
Get the axis element for the given single axis (X, Y, or Z). Returns nullptr if not set up.
```

<a id="sym-1033537"></a>

## UGizmoElementTranslateGroup::GetPlanarElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 209 · prototype

```
UGizmoElementBox * UGizmoElementTranslateGroup::GetPlanarElement(const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033503)

Комментарий исходника

```
Get the planar element for the given axis pair (XY, YZ, or XZ). Returns nullptr if not set up.
```

<a id="sym-1033538"></a>

## UGizmoElementTranslateGroup::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 213 · prototype

```
void UGizmoElementTranslateGroup::ApplyStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033504)

Комментарий исходника

```
Applies the current style and per-axis/planar overrides to all child elements.
```

<a id="sym-1033539"></a>

## UGizmoElementTranslateGroup::ForEachAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 216 · prototype

```
void UGizmoElementTranslateGroup::ForEachAxisElement(const TFunctionRef<void (UGizmoElementTranslateAxis * InElement)> & InFunc) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033515)

Комментарий исходника

```
Invokes the given function on each axis element (X, Y, Z).
```

<a id="sym-1033540"></a>

## UGizmoElementTranslateGroup::ForEachAxisElementByList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 218 · prototype

```
void UGizmoElementTranslateGroup::ForEachAxisElementByList(const TFunctionRef<void (UGizmoElementTranslateAxis * InElement,const EAxis::Type InAxis)> & InFunc,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033516)

Комментарий исходника

```
Invokes the given function on each axis element whose axis is included in InAxisList.
```

<a id="sym-1033541"></a>

## UGizmoElementTranslateGroup::UpdateDeltaRenderState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 221 · prototype

```
bool UGizmoElementTranslateGroup::UpdateDeltaRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033518)

Комментарий исходника

```
Updates the render state for delta elements during render traversal, using the start transform rather than the current. Returns true if visible in the current view.
```

<a id="sym-1033542"></a>

## UGizmoElementTranslateGroup::IsInteracting

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 224 · prototype

```
bool UGizmoElementTranslateGroup::IsInteracting() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033472)

Комментарий исходника

```
Returns true if a delta interaction is currently active.
```

<a id="sym-1033543"></a>

## UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 227 · prototype

```
void UGizmoElementTranslateGroup::ApplyGetCurrentSnappingSettingsFunction()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033473)

Комментарий исходника

```
Applies and propagates the current snapping-settings provider function, if set.
```

<a id="sym-1033544"></a>

## UGizmoElementTranslateGroup::FState::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 334 · prototype

```
void UGizmoElementTranslateGroup::FState::Initialize(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033478)

Комментарий исходника

```
Initializes this state from the given delta parameters at interaction start.
```

<a id="sym-1033545"></a>

## UGizmoElementTranslateGroup::FState::Update

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementTranslateGroup.h, строка 337 · prototype

```
void UGizmoElementTranslateGroup::FState::Update(const FDeltaParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033479)

Комментарий исходника

```
Updates this state from the given delta parameters during interaction.
```

<a id="sym-1033546"></a>

## UGizmoElementValueWidget::UGizmoElementValueWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.cpp, строка 8 · function

```
UGizmoElementValueWidget::UGizmoElementValueWidget()
```

AST · строки 8–14

```
10 Вызывает SAssignNew(ValueWidget, UE::Editor::InteractiveToolsFramework::SGizmoElementValue) .Text_UObject(this, &UGizmoElementValueWidget::GetText)
13 Вызывает SetWidget(ValueWidget.ToSharedRef())
```

<a id="sym-1033547"></a>

## UGizmoElementValueWidget::SetText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.cpp, строка 16 · function

```
void UGizmoElementValueWidget::SetText(const FText & InText)
```

Выполняет присваивание Text из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в Text значение InText
```

<a id="sym-1033548"></a>

## UGizmoElementValueWidget::GetText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.cpp, строка 21 · function

```
FText UGizmoElementValueWidget::GetText() const
```

AST · строки 21–24

```
23 Возвращает Text
```

<a id="sym-1033549"></a>

## UGizmoElementValueWidget::SetUnitText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.cpp, строка 26 · function

```
void UGizmoElementValueWidget::SetUnitText(const double InValue,const EUnitType InUnitType,const FNumberFormattingOptions & InNumberFormattingOptions)
```

AST · строки 26–61

```
28 Выбор ветви — switch (InUnitType)
30   Ветка EUnitType::Angle
32     Вызывает SetText( FText::Format(FText::FromString(TEXT("{0} {1}")), FText::AsNumber(FMath::RadiansToDegrees(InValue), &InNumberFormattingOptions), FText::FromString(FUnitConversion::GetUnitDisplayString(EUnit::Degrees))) )
38     Выходит из ближайшего цикла или switch — break;
40   Ветка EUnitType::Distance
42     Объявляет — FNumericUnit<double> DisplayUnit = FUnitConversion::QuantizeUnitsToBestFit<double>(InValue, EUnit::Centimeters);
44     Вызывает SetText( FText::Format(FText::FromString(TEXT("{0} {1}")), FText::AsNumber(DisplayUnit.Value, &InNumberFormattingOptions), FText::FromString(FUnitConversion::GetUnitDisplayString(DisplayUnit.Units))) )
50     Выходит из ближайшего цикла или switch — break;
52   Ветка default
54     Вызывает SetText( FText::Format(FText::FromString(TEXT("{0}")), FText::AsNumber(InValue, &InNumberFormattingOptions)) )
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033550"></a>

## UGizmoElementValueWidget::GetBackgroundColorAndOpacity

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.cpp, строка 63 · function

```
FSlateColor UGizmoElementValueWidget::GetBackgroundColorAndOpacity() const
```

AST · строки 63–66

```
65 Возвращает MeshRenderAttributes.GetVertexColor(GetElementInteractionState())
```

<a id="sym-1033551"></a>

## UGizmoElementValueWidget::UGizmoElementValueWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.h, строка 25 · prototype

```
UGizmoElementValueWidget::UGizmoElementValueWidget()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033546)

<a id="sym-1033552"></a>

## UGizmoElementValueWidget::SetText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.h, строка 28 · prototype

```
void UGizmoElementValueWidget::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033547)

Комментарий исходника

```
Set the display text directly.
```

<a id="sym-1033553"></a>

## UGizmoElementValueWidget::GetText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.h, строка 31 · prototype

```
FText UGizmoElementValueWidget::GetText() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033548)

Комментарий исходника

```
Get the current display text.
```

<a id="sym-1033554"></a>

## UGizmoElementValueWidget::SetUnitText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.h, строка 39 · prototype

```
void UGizmoElementValueWidget::SetUnitText(const double InValue,const EUnitType InUnitType,const FNumberFormattingOptions & InNumberFormattingOptions=FNumberFormattingOptions::DefaultNoGrouping ())
```

[Разбор связанной реализации](symbols-1034.md#sym-1033549)

Комментарий исходника

```
Format and set the display text from a numeric value with unit conversion.
@param InValue The numeric value to display.
@param InUnitType The unit type for display formatting (e.g. centimeters, degrees).
@param InNumberFormattingOptions Formatting options controlling decimal places, grouping, etc.
```

<a id="sym-1033555"></a>

## UGizmoElementValueWidget::GetBackgroundColorAndOpacity

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementValueWidget.h, строка 43 · prototype

```
FSlateColor UGizmoElementValueWidget::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033550)

Комментарий исходника

```
Returns the background color and opacity for the value label, based on the current gizmo state.
```

<a id="sym-1033556"></a>

## UGizmoElementWidget::UGizmoElementWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 10 · function

```
UGizmoElementWidget::UGizmoElementWidget()
```

AST · строки 10–25

```
12 Записывает в ViewAlignType значение EGizmoElementViewAlignType::PointScreen
13 Записывает в ViewAlignAxis значение FVector::UpVector
14 Записывает в ViewAlignNormal значение -FVector::ForwardVector
19 Вызывает ResetClampToScreenFunction()
21 Вызывает SAssignNew(HostWidget, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_UObject(this, &UGizmoElementWidget::GetVisibility)
```

<a id="sym-1033557"></a>

## UGizmoElementWidget::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 27 · function

```
void UGizmoElementWidget::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-1033558"></a>

## UGizmoElementWidget::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 32 · function

```
void UGizmoElementWidget::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 32–76

```
34 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
35 Если (UpdateRenderState(RenderAPI, Location, CurrentRenderState))
37   Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
38   Если (SceneView)
40     Объявляет — FVector2D ScreenLocation;
41     Если (SceneView->WorldToPixel(CurrentRenderState.LocalToWorldTransform.GetLocation(), ScreenLocation))
43       Объявляет — const double DPIScale = Canvas->GetDPIScale();
46       Объявляет — const FVector2D ViewCenter = FVector2D(SceneView->UnconstrainedViewRect.Width(), SceneView->UnconstrainedViewRect.Height()) / 2.0f;
48       Объявляет — FVector2D WidgetLocation = FVector2D(ScreenLocation.X - ViewCenter.X, ScreenLocation.Y - ViewCenter.Y);
50       Объявляет — const FVector2D ScaledOffset2D = Offset2D * Offset2DMultiplier;
52       Если (bClampToScreen)
54         Объявляет — const FVector2D WidgetSize = Widget.IsValid() ? FVector2D(Widget->GetDesiredSize().GetAbs()) / DPIScale : FVector2D::ZeroVector;
56         Если (ensure(ClampToScreenFunction.IsSet()))
58           Записывает в WidgetLocation значение ClampToScreenFunction(WidgetLocation + ScaledOffset2D, WidgetSize, SceneView->UnscaledViewRect)
59           Обновляет WidgetLocation операцией -= с ScaledOffset2D
63         Записывает в WidgetLocation значение ClampToScreenInternal(WidgetLocation + ScaledOffset2D, WidgetSize, SceneView->UnscaledViewRect)
65       Иначе
67         Обновляет WidgetLocation операцией += с ScaledOffset2D
70       Обновляет WidgetLocation операцией /= с DPIScale
72       Вызывает UpdateWidgetTransform(WidgetLocation)
```

<a id="sym-1033559"></a>

## UGizmoElementWidget::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 78 · function

```
bool UGizmoElementWidget::IsVisible(const FSceneView * View,EViewInteractionState InCurrentViewInteractionState,EGizmoElementInteractionState InCurrentInteractionState,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 78–91

```
82 Если (!Super::IsVisible(View, InCurrentViewInteractionState, InCurrentInteractionState, InLocalToWorldTransform, InLocalCenter))
84   Возвращает false
87 Объявляет — const bool bIsFocusedView = !!(InCurrentViewInteractionState & EViewInteractionState::Focused);
90 Возвращает bIsFocusedView
```

<a id="sym-1033560"></a>

## UGizmoElementWidget::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 93 · function

```
FInputRayHit UGizmoElementWidget::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

Возвращает результат FInputRayHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–97

```
96 Возвращает FInputRayHit()
```

<a id="sym-1033561"></a>

## UGizmoElementWidget::GetLocation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 99 · function

```
const FVector UGizmoElementWidget::GetLocation() const
```

AST · строки 99–102

```
101 Возвращает Location
```

<a id="sym-1033562"></a>

## UGizmoElementWidget::SetLocation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 104 · function

```
void UGizmoElementWidget::SetLocation(const FVector & InLocation)
```

Выполняет присваивание Location из InLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в Location значение InLocation
```

<a id="sym-1033563"></a>

## UGizmoElementWidget::GetOffset2D

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 109 · function

```
const FVector2D UGizmoElementWidget::GetOffset2D() const
```

AST · строки 109–112

```
111 Возвращает Offset2D
```

<a id="sym-1033564"></a>

## UGizmoElementWidget::SetOffset2D

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 114 · function

```
void UGizmoElementWidget::SetOffset2D(const FVector2D & InOffset2D)
```

Выполняет присваивание Offset2D из InOffset2D. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в Offset2D значение InOffset2D
```

<a id="sym-1033565"></a>

## UGizmoElementWidget::GetClampToScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 119 · function

```
bool UGizmoElementWidget::GetClampToScreen() const
```

AST · строки 119–122

```
121 Возвращает bClampToScreen
```

<a id="sym-1033566"></a>

## UGizmoElementWidget::SetClampToScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 124 · function

```
void UGizmoElementWidget::SetClampToScreen(bool bInClampToScreen)
```

Выполняет присваивание bClampToScreen из bInClampToScreen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в bClampToScreen значение bInClampToScreen
```

<a id="sym-1033567"></a>

## UGizmoElementWidget::SetClampToScreenFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 129 · function

```
void UGizmoElementWidget::SetClampToScreenFunction(FClampToScreenFunction && InClampToScreenFunction)
```

AST · строки 129–132

```
131 Записывает в ClampToScreenFunction значение MoveTemp(InClampToScreenFunction)
```

<a id="sym-1033568"></a>

## UGizmoElementWidget::ResetClampToScreenFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 134 · function

```
void UGizmoElementWidget::ResetClampToScreenFunction()
```

AST · строки 134–140

```
136 Записывает в ClampToScreenFunction значение [&](const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect) -> FVector2D { return ClampToScreenInternal(InWidgetLocation, InWidgetSize, InViewRect); }
```

<a id="sym-1033569"></a>

## UGizmoElementWidget::ResetClampToScreenFunction::__anonf2fc33e90102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 137 · function

```
FVector2D UGizmoElementWidget::ResetClampToScreenFunction::__anonf2fc33e90102(const FVector2D& InWidgetLocation, const FVector2D& InWidgetSize, const FIntRect& InViewRect)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [&]
138 Возвращает ClampToScreenInternal(InWidgetLocation, InWidgetSize, InViewRect)
```

<a id="sym-1033570"></a>

## UGizmoElementWidget::GetWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 142 · function

```
const TSharedPtr<SWidget> & UGizmoElementWidget::GetWidget() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Widget
```

<a id="sym-1033571"></a>

## UGizmoElementWidget::SetWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 147 · function

```
void UGizmoElementWidget::SetWidget(const TSharedPtr<SWidget> & InWidget)
```

AST · строки 147–167

```
149 Если (!ensure(HostWidget.IsValid()))
151   Завершает вызов без значения
154 Если (Widget.IsValid())
156   Вызывает RemoveWidget()
157   Вызывает Widget.Reset()
160 Записывает в Widget значение InWidget
161 Вызывает HostWidget->SetContent(SNullWidget::NullWidget)
163 Если (InWidget.IsValid())
165   Вызывает HostWidget->SetContent(Widget.ToSharedRef())
```

<a id="sym-1033572"></a>

## UGizmoElementWidget::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 169 · function

```
void UGizmoElementWidget::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

AST · строки 169–188

```
171 Если (!ensure(HostWidget.IsValid()))
173   Завершает вызов без значения
176 Если (WidgetHost)
178   Вызывает WidgetHost->OnActiveViewportChanged().RemoveAll(this)
179   Вызывает WidgetHost->RemoveViewportOverlayWidget(HostWidget.ToSharedRef())
182 Записывает в WidgetHost значение InWidgetHost
183 Если (InWidgetHost)
185   Вызывает InWidgetHost->OnActiveViewportChanged().AddUObject(this, &UGizmoElementWidget::OnActiveViewportChanged)
186   Вызывает WidgetHost->AddViewportOverlayWidget(HostWidget.ToSharedRef())
```

<a id="sym-1033573"></a>

## UGizmoElementWidget::GetVisibility

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 190 · function

```
EVisibility UGizmoElementWidget::GetVisibility() const
```

AST · строки 190–195

```
192 Возвращает GetVisibleState() && GetEnabledForInteractionState(GetElementInteractionState()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1033574"></a>

## UGizmoElementWidget::RemoveWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 197 · function

```
void UGizmoElementWidget::RemoveWidget()
```

AST · строки 197–213

```
199 Если (!Widget.IsValid())
201   Завершает вызов без значения
204 Если (!ensure(HostWidget.IsValid()))
206   Завершает вызов без значения
209 Если (WidgetHost)
211   Вызывает WidgetHost->RemoveViewportOverlayWidget(HostWidget.ToSharedRef())
```

<a id="sym-1033575"></a>

## UGizmoElementWidget::UpdateWidgetTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 215 · function

```
void UGizmoElementWidget::UpdateWidgetTransform(const FVector2D & InLocation)
```

AST · строки 215–225

```
217 Если (HostWidget.IsValid())
219   Объявляет — FMargin Padding;
220   Записывает в Padding.Left значение static_cast<float>(InLocation.X)
221   Записывает в Padding.Top значение static_cast<float>(InLocation.Y)
223   Вызывает HostWidget->SetPadding(Padding)
```

<a id="sym-1033576"></a>

## UGizmoElementWidget::OnActiveViewportChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 227 · function

```
void UGizmoElementWidget::OnActiveViewportChanged(TSharedPtr<IAssetViewport> InOldViewport,TSharedPtr<IAssetViewport> InNewViewport)
```

AST · строки 227–251

```
229 Если (!Widget.IsValid())
231   Завершает вызов без значения
234 Если (!ensure(HostWidget.IsValid()))
236   Завершает вызов без значения
239 Если (WidgetHost)
241   Если (InOldViewport.IsValid())
243     Вызывает WidgetHost->RemoveViewportOverlayWidget(HostWidget.ToSharedRef(), InOldViewport)
246   Если (InNewViewport.IsValid())
248     Вызывает WidgetHost->AddViewportOverlayWidget(HostWidget.ToSharedRef(), InNewViewport)
```

<a id="sym-1033577"></a>

## UGizmoElementWidget::ClampToScreenInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.cpp, строка 253 · function

```
FVector2D UGizmoElementWidget::ClampToScreenInternal(const FVector2D & InWidgetLocation,const FVector2D & InWidgetSize,const FIntRect & InViewRect) const
```

AST · строки 253–265

```
255 Объявляет — const FVector2D HalfViewSize = FVector2D(InViewRect.Size()) / 2.0;
256 Объявляет — const FVector2D HalfWidgetSize = InWidgetSize / 2.0;
259 Объявляет — const FVector2D ExtraPadding(8.0);
261 Объявляет — const FVector2D PaddedViewMin = -HalfViewSize + HalfWidgetSize + ExtraPadding;
262 Объявляет — const FVector2D PaddedViewMax = HalfViewSize - HalfWidgetSize - ExtraPadding;
264 Возвращает FVector2D::Clamp(InWidgetLocation, PaddedViewMin, PaddedViewMax)
```

<a id="sym-1033578"></a>

## UGizmoElementWidget::UGizmoElementWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 24 · prototype

```
UGizmoElementWidget::UGizmoElementWidget()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033556)

<a id="sym-1033579"></a>

## UGizmoElementWidget::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 27 · prototype

```
void UGizmoElementWidget::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033557)

Комментарий исходника

```
~ Begin UGizmoElementBase Interface.
```

<a id="sym-1033580"></a>

## UGizmoElementWidget::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 28 · prototype

```
FInputRayHit UGizmoElementWidget::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033560)

<a id="sym-1033581"></a>

## UGizmoElementWidget::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 29 · prototype

```
void UGizmoElementWidget::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033558)

<a id="sym-1033582"></a>

## UGizmoElementWidget::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 30 · prototype

```
bool UGizmoElementWidget::IsVisible(const FSceneView * View,EViewInteractionState InCurrentViewInteractionState,EGizmoElementInteractionState InCurrentInteractionState,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033559)

<a id="sym-1033583"></a>

## UGizmoElementWidget::GetLocation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 33 · prototype

```
const FVector UGizmoElementWidget::GetLocation() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033561)

<a id="sym-1033584"></a>

## UGizmoElementWidget::SetLocation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 34 · prototype

```
void UGizmoElementWidget::SetLocation(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033562)

<a id="sym-1033585"></a>

## UGizmoElementWidget::GetOffset2D

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 36 · prototype

```
const FVector2D UGizmoElementWidget::GetOffset2D() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033563)

<a id="sym-1033586"></a>

## UGizmoElementWidget::SetOffset2D

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 37 · prototype

```
void UGizmoElementWidget::SetOffset2D(const FVector2D & InOffset2D)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033564)

<a id="sym-1033587"></a>

## UGizmoElementWidget::GetClampToScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 39 · prototype

```
bool UGizmoElementWidget::GetClampToScreen() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033565)

<a id="sym-1033588"></a>

## UGizmoElementWidget::SetClampToScreen

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 40 · prototype

```
void UGizmoElementWidget::SetClampToScreen(bool bInClampToScreen)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033566)

<a id="sym-1033589"></a>

## UGizmoElementWidget::SetClampToScreenFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 45 · prototype

```
void UGizmoElementWidget::SetClampToScreenFunction(FClampToScreenFunction && InClampToScreenFunction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033567)

Комментарий исходника

```
Set a custom function to use when ClampToScreen is true.
```

<a id="sym-1033590"></a>

## UGizmoElementWidget::ResetClampToScreenFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 48 · prototype

```
void UGizmoElementWidget::ResetClampToScreenFunction()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033568)

Комментарий исходника

```
Resets the ClampToScreen function to default behavior.
```

<a id="sym-1033591"></a>

## UGizmoElementWidget::GetWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 50 · prototype

```
const TSharedPtr<SWidget> & UGizmoElementWidget::GetWidget() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033570)

<a id="sym-1033592"></a>

## UGizmoElementWidget::SetWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 51 · prototype

```
void UGizmoElementWidget::SetWidget(const TSharedPtr<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033571)

<a id="sym-1033593"></a>

## UGizmoElementWidget::SetWidgetHost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 55 · prototype

```
void UGizmoElementWidget::SetWidgetHost(IToolkitHost * const InWidgetHost)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033572)

Комментарий исходника

```
Sets the host to add/remove a widget to.
Currently, this is a Toolkit host, but it could be abstracted to an ISlateWidgetHost (see IEditorViewportClientProxy).
```

<a id="sym-1033594"></a>

## UGizmoElementWidget::GetVisibility

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 79 · prototype

```
EVisibility UGizmoElementWidget::GetVisibility() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033573)

Комментарий исходника

```
Get the widget visibility based on the element state.
```

<a id="sym-1033595"></a>

## UGizmoElementWidget::RemoveWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 82 · prototype

```
void UGizmoElementWidget::RemoveWidget()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033574)

Комментарий исходника

```
Remove the widget from the current viewport.
```

<a id="sym-1033596"></a>

## UGizmoElementWidget::UpdateWidgetTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 85 · prototype

```
void UGizmoElementWidget::UpdateWidgetTransform(const FVector2D & InLocation)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033575)

Комментарий исходника

```
Update the widget's transform based on the current location within the viewport.
```

<a id="sym-1033597"></a>

## UGizmoElementWidget::OnActiveViewportChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 88 · prototype

```
void UGizmoElementWidget::OnActiveViewportChanged(TSharedPtr<IAssetViewport> InOldViewport,TSharedPtr<IAssetViewport> InNewViewport)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033576)

Комментарий исходника

```
Callback for when the active viewport changes, to re-add the widget to the new viewport.
```

<a id="sym-1033598"></a>

## UGizmoElementWidget::ClampToScreenInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoElementWidget.h, строка 91 · prototype

```
FVector2D UGizmoElementWidget::ClampToScreenInternal(const FVector2D & InWidgetLocation,const FVector2D & InWidgetSize,const FIntRect & InViewRect) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033577)

Комментарий исходника

```
Internal implementation of the default ClampToScreen function.
```

<a id="sym-1033599"></a>

## UE::GizmoRotationUtil::DecomposeRotations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 22 · function

```
void UE::GizmoRotationUtil::DecomposeRotations(const FTransform & InTransform,const FRotationContext & InRotationContext,FRotationDecomposition & OutDecomposition)
```

AST · строки 22–96

```
24 Объявляет — const FQuat QX = FQuat(FRotator(0.0, 0.0, InRotationContext.Rotation.Roll));
25 Объявляет — const FQuat QY = FQuat(FRotator(InRotationContext.Rotation.Pitch, 0.0, 0.0));
26 Объявляет — const FQuat QZ = FQuat(FRotator(0.0, InRotationContext.Rotation.Yaw, 0.0));
28 Объявляет — FQuat& RX = OutDecomposition.R[0];
29 Объявляет — FQuat& RY = OutDecomposition.R[1];
30 Объявляет — FQuat& RZ = OutDecomposition.R[2];
32 Выбор ветви — switch (InRotationContext.RotationOrder)
34   Ветка EEulerRotationOrder::XYZ
35     Записывает в RZ значение QZ
36     Записывает в RY значение QZ * QY
37     Записывает в RX значение QZ * QY * QX
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EEulerRotationOrder::XZY
40     Записывает в RY значение QY
41     Записывает в RZ значение QY * QZ
42     Записывает в RX значение QY * QZ * QX
43     Выходит из ближайшего цикла или switch — break;
44   Ветка EEulerRotationOrder::YXZ
45     Записывает в RZ значение QZ
46     Записывает в RX значение QZ * QX
47     Записывает в RY значение QZ * QX * QY
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EEulerRotationOrder::YZX
50     Записывает в RX значение QX
51     Записывает в RZ значение QX * QZ
52     Записывает в RY значение QX * QZ * QY
53     Выходит из ближайшего цикла или switch — break;
54   Ветка EEulerRotationOrder::ZXY
55     Записывает в RY значение QY
56     Записывает в RX значение QY * QX
57     Записывает в RZ значение QY * QX * QZ
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EEulerRotationOrder::ZYX
60     Записывает в RX значение QX
61     Записывает в RY значение QX * QY
62     Записывает в RZ значение QX * QY * QZ
63     Выходит из ближайшего цикла или switch — break;
64   Ветка default
65     Записывает в RX значение QX
66     Записывает в RZ значение QX * QZ
67     Записывает в RY значение QX * QZ * QY
68     Выходит из ближайшего цикла или switch — break;
71 Объявляет — const FVector GlobalScale = InTransform.GetScale3D();
72 Объявляет — const FVector OffsetScale = InRotationContext.Offset.GetScale3D();
73 Если (FTransform::AnyHasNegativeScale(GlobalScale, OffsetScale))
76   Объявляет — const FTransform TRX(RX), TRY(RY), TRZ(RZ);
79   Объявляет — const FTransform GlobalRX = TRX * InRotationContext.Offset;
80   Объявляет — const FTransform GlobalRY = TRY * InRotationContext.Offset;
81   Объявляет — const FTransform GlobalRZ = TRZ * InRotationContext.Offset;
84   Объявляет — const FTransform TransformNotRotation(FQuat::Identity, InTransform.GetTranslation(), GlobalScale);
85   Записывает в RX значение GlobalRX.GetRelativeTransform(TransformNotRotation).GetRotation()
86   Записывает в RY значение GlobalRY.GetRelativeTransform(TransformNotRotation).GetRotation()
87   Записывает в RZ значение GlobalRZ.GetRelativeTransform(TransformNotRotation).GetRotation()
89 Иначе
91   Объявляет — const FQuat RotationOffset = InRotationContext.Offset.GetRotation();
92   Записывает в RX значение RotationOffset * RX
93   Записывает в RY значение RotationOffset * RY
94   Записывает в RZ значение RotationOffset * RZ
```

<a id="sym-1033600"></a>

## UE::GizmoRotationUtil::GetRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 98 · function

```
FVector UE::GizmoRotationUtil::GetRotationAxis(const FTransform & InTransform,const FRotationContext & InRotationContext,const int32 InAxis)
```

AST · строки 98–119

```
100 Объявляет — static const TArray RotateAxis({FVector::XAxisVector, FVector::YAxisVector, -FVector::ZAxisVector});
101 Если (!ensure(RotateAxis.IsValidIndex(InAxis)))
103   Возвращает FVector::Zero()
106 Объявляет — FRotationDecomposition Decomposition;
107 Вызывает DecomposeRotations(InTransform, InRotationContext, Decomposition)
110 Объявляет — FVector ScaleSign = InRotationContext.Offset.GetScale3D().GetSignVector();
111 Если (ScaleSign[0] < 0.0 || ScaleSign[1] < 0.0 || ScaleSign[2] < 0.0)
113   Объявляет — const double GlobalScale = ScaleSign[0] * ScaleSign[1] * ScaleSign[2];
114   Обновляет ScaleSign операцией *= с GlobalScale
115   Возвращает Decomposition.R[InAxis] * (RotateAxis[InAxis] * ScaleSign)
118 Возвращает Decomposition.R[InAxis] * (RotateAxis[InAxis] * ScaleSign)
```

<a id="sym-1033601"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::Get

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 121 · function

```
FRelativeTransformInterfaceRegistry & UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::Get()
```

Границы Ctags · строки 121–125

```
123 Объявляет — static FRelativeTransformInterfaceRegistry Singleton;
124 Возвращает Singleton
```

<a id="sym-1033602"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 127 · function

```
IRelativeTransformInterface * UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface(const TTypedElement<ITypedElementWorldInterface> & InElement) const
```

AST · строки 127–134

```
129 Если (UObject* ObjectWorldInterface = Cast<UObject>(InElement.GetInterface()))
131   Возвращает FindRelativeTransformInterface(ObjectWorldInterface->GetClass())
133 Возвращает nullptr
```

<a id="sym-1033603"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 136 · function

```
IRelativeTransformInterface * UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface(const UClass * InClass) const
```

AST · строки 136–144

```
138 Объявляет — const TUniquePtr<IRelativeTransformInterface>* Interface = WorldInterfaceToRelativeTransformInterface.Find(InClass);
139 Если (!Interface)
141   Вызывает LogOnce(InClass)
143 Возвращает Interface ? Interface->Get() : nullptr
```

<a id="sym-1033604"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterDefaultInterfaces

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 146 · function

```
void UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterDefaultInterfaces()
```

AST · строки 146–155

```
148 Объявляет — FRelativeTransformInterfaceRegistry& Registry = Get();
150 Вызывает Registry.RegisterRelativeTransformInterface<UActorElementWorldInterface>(MakeUnique<FActorRelativeTransformInterface>())
151 Вызывает Registry.RegisterRelativeTransformInterface<UActorElementEditorWorldInterface>(MakeUnique<FActorRelativeTransformInterface>())
153 Вызывает Registry.RegisterRelativeTransformInterface<UComponentElementWorldInterface>(MakeUnique<FComponentRelativeTransformInterface>())
154 Вызывает Registry.RegisterRelativeTransformInterface<UComponentElementEditorWorldInterface>(MakeUnique<FComponentRelativeTransformInterface>())
```

<a id="sym-1033605"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::LogOnce

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 157 · function

```
void UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::LogOnce(const UClass * InClass) const
```

AST · строки 157–164

```
159 Если (InClass && !QueriedUnregisteredClass.Contains(InClass))
161   Вызывает UE_LOGF(LogTemp, Warning, "No relative transform interface found for class %ls. Did you call RegisterRelativeTransformInterface<> for that class?", *InClass->GetName())
162   Вызывает QueriedUnregisteredClass.Add(InClass)
```

<a id="sym-1033606"></a>

## UE::GizmoRotationUtil::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 168 · function

```
bool UE::GizmoRotationUtil::GetRelativeTransform(const TTypedElement<ITypedElementWorldInterface> & InElement,FTransform & OutTransform,FRotationContext & InOutRotationContext)
```

AST · строки 168–222

```
170 Записывает в InOutRotationContext.RotationOrder значение EEulerRotationOrder::XYZ
172 Если (InElement.GetWorldTransform(OutTransform))
174   Если (InOutRotationContext.bUseExplicitRotator)
176     Объявляет — bool bComputeRelativeFromTransform = true;
178     Если (UObject* ObjectWorldInterface = Cast<UObject>(InElement.GetInterface()))
180       Объявляет — const FRelativeTransformInterfaceRegistry& Registry = FRelativeTransformInterfaceRegistry::Get();
181       Если (IRelativeTransformInterface* Interface = Registry.FindRelativeTransformInterface(ObjectWorldInterface->GetClass()))
183         Объявляет — FEulerTransform RelativeEulerTransform;
184         Если (Interface->GetRelativeTransform(InElement, RelativeEulerTransform))
187           Записывает в InOutRotationContext.Rotation значение RelativeEulerTransform.Rotator()
189           Записывает в InOutRotationContext.Offset значение RelativeEulerTransform.ToFTransform().Inverse() * OutTransform
191           Записывает в bComputeRelativeFromTransform значение false
196     Если (bComputeRelativeFromTransform)
199       Объявляет — FTransform RelativeTransform;
200       Если (InElement.GetRelativeTransform(RelativeTransform))
203         Записывает в InOutRotationContext.Rotation значение RelativeTransform.Rotator()
205         Записывает в InOutRotationContext.Offset значение RelativeTransform.Inverse() * OutTransform
208     Возвращает true
212   Объявляет — FTransform RelativeTransform;
213   Если (InElement.GetRelativeTransform(RelativeTransform))
215     Объявляет — const FTransform ParentWorld = RelativeTransform.Inverse() * OutTransform;
216     Вызывает OutTransform.SetRotation(ParentWorld.GetRotation())
218   Возвращает true
221 Возвращает false
```

<a id="sym-1033607"></a>

## UE::GizmoRotationUtil::GetComponentRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 224 · function

```
void UE::GizmoRotationUtil::GetComponentRelativeTransform(const USceneComponent * InSceneComponent,FEulerTransform & OutRelativeTransform)
```

AST · строки 224–229

```
226 Записывает в OutRelativeTransform.Location значение InSceneComponent->GetRelativeLocation()
227 Записывает в OutRelativeTransform.Rotation значение InSceneComponent->GetRelativeRotation()
228 Записывает в OutRelativeTransform.Scale значение InSceneComponent->GetRelativeScale3D()
```

<a id="sym-1033608"></a>

## UE::GizmoRotationUtil::SetComponentRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 231 · function

```
void UE::GizmoRotationUtil::SetComponentRelativeTransform(USceneComponent * InSceneComponent,const FEulerTransform & InRelativeTransform)
```

AST · строки 231–236

```
233 Вызывает InSceneComponent->SetRelativeLocation_Direct(InRelativeTransform.GetLocation())
234 Вызывает InSceneComponent->SetRelativeRotationExact(InRelativeTransform.Rotator())
235 Вызывает InSceneComponent->SetRelativeScale3D_Direct(InRelativeTransform.GetScale3D())
```

<a id="sym-1033609"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 238 · function

```
bool UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FEulerTransform & OutRelativeTransform)
```

AST · строки 238–247

```
240 Если (USceneComponent* SceneComponent = GetSceneComponent(InElementHandle))
242   Вызывает GetComponentRelativeTransform(SceneComponent, OutRelativeTransform)
243   Возвращает true
246 Возвращает false
```

<a id="sym-1033610"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::SetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 249 · function

```
bool UE::GizmoRotationUtil::FActorRelativeTransformInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FEulerTransform & InRelativeTransform)
```

AST · строки 249–258

```
251 Если (USceneComponent* SceneComponent = GetSceneComponent(InElementHandle))
253   Вызывает SetComponentRelativeTransform(SceneComponent, InRelativeTransform)
254   Возвращает true
257 Возвращает false
```

<a id="sym-1033611"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetSceneComponent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 260 · function

```
USceneComponent * UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetSceneComponent(const FTypedElementHandle & InElementHandle)
```

AST · строки 260–264

```
262 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
263 Возвращает Actor ? Actor->GetRootComponent() : nullptr
```

<a id="sym-1033612"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 266 · function

```
bool UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FEulerTransform & OutRelativeTransform)
```

AST · строки 266–277

```
268 Если (const USceneComponent* SceneComponent = GetSceneComponent(InElementHandle))
270   Записывает в OutRelativeTransform.Location значение SceneComponent->GetRelativeLocation()
271   Записывает в OutRelativeTransform.Rotation значение SceneComponent->GetRelativeRotation()
272   Записывает в OutRelativeTransform.Scale значение SceneComponent->GetRelativeScale3D()
273   Возвращает true
276 Возвращает false
```

<a id="sym-1033613"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::SetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 279 · function

```
bool UE::GizmoRotationUtil::FComponentRelativeTransformInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FEulerTransform & InRelativeTransform)
```

AST · строки 279–288

```
281 Если (USceneComponent* SceneComponent = GetSceneComponent(InElementHandle))
283   Вызывает SetComponentRelativeTransform(SceneComponent, InRelativeTransform)
284   Возвращает true
287 Возвращает false
```

<a id="sym-1033614"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetSceneComponent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/GizmoRotationUtil.cpp, строка 290 · function

```
USceneComponent * UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetSceneComponent(const FTypedElementHandle & InElementHandle)
```

AST · строки 290–294

```
292 Объявляет — UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
293 Возвращает Component ? Cast<USceneComponent>(Component) : nullptr
```

<a id="sym-1033615"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTransformGizmo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033616"></a>

## GizmoLocals::__anon8c600a570102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 46 · function

```
GizmoLocals::__anon8c600a570102(IConsoleVariable*)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Записывает в DotThreshold значение FMath::Clamp(DotThreshold, 0.2f, 1.0f)
```

<a id="sym-1033617"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 71 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector()
```

AST · строки 71–74

```
73 Возвращает FVector::ZeroVector
```

<a id="sym-1033618"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 77 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector()
```

AST · строки 77–80

```
79 Возвращает FVector::XAxisVector
```

<a id="sym-1033619"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 83 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector()
```

AST · строки 83–88

```
85 Возвращает AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward ? -FVector::YAxisVector : FVector::YAxisVector
```

<a id="sym-1033620"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 91 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector()
```

AST · строки 91–94

```
93 Возвращает FVector::ZAxisVector
```

<a id="sym-1033621"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 96 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisVector(EAxis::Type InAxis)
```

AST · строки 96–113

```
98 Выбор ветви — switch (InAxis)
100   Ветка EAxis::X
101     Возвращает GetAxisVector<EAxis::X>()
103   Ветка EAxis::Y
104     Возвращает GetAxisVector<EAxis::Y>()
106   Ветка EAxis::Z
107     Возвращает GetAxisVector<EAxis::Z>()
109   Ветка EAxis::None
110   Ветка default
111     Возвращает FVector::ZeroVector
```

<a id="sym-1033622"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 116 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector()
```

AST · строки 116–119

```
118 Возвращает FVector::ZeroVector
```

<a id="sym-1033623"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 122 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector()
```

AST · строки 122–125

```
124 Возвращает FVector::YAxisVector
```

<a id="sym-1033624"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 128 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector()
```

AST · строки 128–131

```
130 Возвращает FVector::ZAxisVector
```

<a id="sym-1033625"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 134 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector()
```

AST · строки 134–137

```
136 Возвращает FVector::XAxisVector
```

<a id="sym-1033626"></a>

## UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 139 · function

```
FVector UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals::GetAxisSideVector(EAxis::Type InAxis)
```

AST · строки 139–156

```
141 Выбор ветви — switch (InAxis)
143   Ветка EAxis::X
144     Возвращает GetAxisSideVector<EAxis::X>()
146   Ветка EAxis::Y
147     Возвращает GetAxisSideVector<EAxis::Y>()
149   Ветка EAxis::Z
150     Возвращает GetAxisSideVector<EAxis::Z>()
152   Ветка EAxis::None
153   Ветка default
154     Возвращает FVector::ZeroVector
```

<a id="sym-1033627"></a>

## FTransformGizmoStyle::FTransformGizmoStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 160 · function

```
FTransformGizmoStyle::FTransformGizmoStyle()
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-1033628"></a>

## FTransformGizmoStyle::MakeValid

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 164 · function

```
void FTransformGizmoStyle::MakeValid()
```

AST · строки 164–168

```
166 Объявляет — constexpr float AxisSizeMultiplierMin = 0.1f;
167 Записывает в AxisSizeMultiplier значение FMath::Max(AxisSizeMultiplierMin, AxisSizeMultiplier)
```

<a id="sym-1033629"></a>

## FTransformGizmoStyle::GetModifiedAxisSizeMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 170 · function

```
float FTransformGizmoStyle::GetModifiedAxisSizeMultiplier(const TOptional<TUniqueFunction<float (const float)>> & InModifierOverride) const
```

AST · строки 170–178

```
172 Если (InModifierOverride.IsSet())
174   Возвращает InModifierOverride.GetValue()(AxisSizeMultiplier)
177 Возвращает GetDefault<UTransformGizmoEditorSettings>()->GetTransformGizmoAxisMultiplier()
```

<a id="sym-1033630"></a>

## FTransformGizmoInteraction::IsCoordinateSystemEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 180 · function

```
bool FTransformGizmoInteraction::IsCoordinateSystemEnabled(const ECoordSystem InCoordinateSystem) const
```

AST · строки 180–183

```
182 Возвращает (AdditionalCoordinateSystems & (1 << InCoordinateSystem)) != 0
```

<a id="sym-1033631"></a>

## FTransformGizmoInteraction::SetCoordinateSystemEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 185 · function

```
void FTransformGizmoInteraction::SetCoordinateSystemEnabled(const ECoordSystem InCoordinateSystem,const bool bInIsEnabled)
```

AST · строки 185–195

```
187 Если (bInIsEnabled)
189   Обновляет AdditionalCoordinateSystems операцией |= с (1 << InCoordinateSystem)
191 Иначе
193   Обновляет AdditionalCoordinateSystems операцией &= с ~(1 << InCoordinateSystem)
```

<a id="sym-1033632"></a>

## UTransformGizmo::SetDisallowNegativeScaling

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 197 · function

```
void UTransformGizmo::SetDisallowNegativeScaling(bool bDisallow)
```

Выполняет присваивание bDisallowNegativeScaling из bDisallow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в bDisallowNegativeScaling значение bDisallow
```

<a id="sym-1033633"></a>

## UTransformGizmo::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 202 · function

```
void UTransformGizmo::Setup()
```

AST · строки 202–239

```
204 Если (IsValid(GizmoElementRoot))
206   Завершает вызов без значения
209 Вызывает UInteractiveGizmo::Setup()
211 Вызывает SetupBehaviors()
212 Вызывает SetupIndirectBehaviors()
213 Вызывает SetupMaterials()
214 Вызывает SetupOnClickFunctions()
218 Записывает в GizmoElementRoot значение NewObject<UGizmoElementGroup>()
219 Вызывает GizmoElementRoot->SetConstantScale(true)
220 Вызывает GizmoElementRoot->SetHoverMaterial(CurrentAxisMaterial)
221 Вызывает GizmoElementRoot->SetInteractMaterial(CurrentAxisMaterial)
222 Вызывает GizmoElementRoot->SetHoverLineColor(Style.CurrentColor)
223 Вызывает GizmoElementRoot->SetInteractLineColor(Style.CurrentColor)
226 Записывает в RotateGimbalElement значение NewObject<UGizmoElementGimbal>()
227 Вызывает RotateGimbalElement->SetHoverMaterial(CurrentAxisMaterial)
228 Вызывает RotateGimbalElement->SetInteractMaterial(CurrentAxisMaterial)
229 Вызывает RotateGimbalElement->SetHoverLineColor(Style.CurrentColor)
230 Вызывает RotateGimbalElement->SetInteractLineColor(Style.CurrentColor)
231 Вызывает GizmoElementRoot->Add(RotateGimbalElement)
233 Записывает в bInInteraction значение false
235 Вызывает SetModeLastHitPart(EGizmoTransformMode::None, ETransformGizmoPartIdentifier::Default)
236 Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, ETransformGizmoPartIdentifier::TranslateScreenSpace)
237 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, ETransformGizmoPartIdentifier::RotateArcball)
238 Вызывает SetModeLastHitPart(EGizmoTransformMode::Scale, ETransformGizmoPartIdentifier::ScaleUniform)
```

<a id="sym-1033634"></a>

## UTransformGizmo::SetupBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 241 · function

```
void UTransformGizmo::SetupBehaviors()
```

AST · строки 241–254

```
244 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
245 Вызывает HoverBehavior->Initialize(this)
246 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
247 Вызывает AddInputBehavior(HoverBehavior)
250 Объявляет — UClickDragInputBehavior* MouseBehavior = NewObject<UClickDragInputBehavior>();
251 Вызывает MouseBehavior->Initialize(this)
252 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
253 Вызывает AddInputBehavior(MouseBehavior)
```

<a id="sym-1033635"></a>

## UTransformGizmo::SetupIndirectBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 256 · function

```
void UTransformGizmo::SetupIndirectBehaviors()
```

AST · строки 256–441

```
258 Объявляет — static constexpr int INDIRECT_GIZMO_PRIORITY = FInputCapturePriority::DEFAULT_GIZMO_PRIORITY-1;
261 Объявляет — ULocalClickDragInputBehavior* MiddleClickDragBehavior = NewObject<ULocalClickDragInputBehavior>();
262 Вызывает MiddleClickDragBehavior->Initialize()
263 Вызывает MiddleClickDragBehavior->SetDefaultPriority(INDIRECT_GIZMO_PRIORITY)
264 Вызывает MiddleClickDragBehavior->SetUseMiddleMouseButton()
265 Записывает в MiddleClickDragBehavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay& PressPos) { if (OnPreCanInteractDelegate.IsBound()) { FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true}); OnPreCanInteractDelegate.Broadcast(Desc); } static const FInputRayHit InvalidRayHit; static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max()); return CanInteract() ? ValidRayHit : InvalidRayHit; }
277 Записывает в MiddleClickDragBehavior->OnClickPressFunc значение [this](const FInputDeviceRay& InPressPos) { bIndirectManipulation = true; if (LastHitPart != ETransformGizmoPartIdentifier::Default && LastHitPart != GetCurrentModeLastHitPart()) { UpdateInteractingState(false, LastHitPart, true); } LastHitPart = GetCurrentModeLastHitPart(); return OnClickPress(InPressPos); }
287 Записывает в MiddleClickDragBehavior->OnClickDragFunc значение [this](const FInputDeviceRay& InDragPos) { bIndirectManipulation = true; return OnClickDrag(InDragPos); }
292 Записывает в MiddleClickDragBehavior->OnClickReleaseFunc значение [this](const FInputDeviceRay& InReleasePos) { bIndirectManipulation = false; return OnClickRelease(InReleasePos); }
297 Записывает в MiddleClickDragBehavior->OnTerminateFunc значение [this]() { bIndirectManipulation = false; return OnTerminateDragSequence(); }
303 Записывает в MiddleClickDragBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputState) { if (FInputDeviceState::IsAltKeyDown(InputState)) { // Do not capture alt-clicks so that they can be handled by camera movements return false; } return !bSequentialIndirectAxesButtons || !FInputDeviceState::IsCtrlKeyDown(InputState); }
312 Вызывает AddInputBehavior(MiddleClickDragBehavior)
315 Записывает в MultiIndirectClickDragBehavior значение NewObject<UMultiButtonClickDragBehavior>()
316 Вызывает MultiIndirectClickDragBehavior->Initialize()
317 Вызывает MultiIndirectClickDragBehavior->SetDefaultPriority(INDIRECT_GIZMO_PRIORITY)
318 Вызывает MultiIndirectClickDragBehavior->EnableButton(EKeys::LeftMouseButton)
319 Если (bSequentialIndirectAxesButtons)
321   Вызывает MultiIndirectClickDragBehavior->EnableButton(EKeys::MiddleMouseButton)
323 Вызывает MultiIndirectClickDragBehavior->EnableButton(EKeys::RightMouseButton)
324 Записывает в MultiIndirectClickDragBehavior->ModifierCheckFunc значение FInputDeviceState::IsCtrlKeyDown
325 Записывает в MultiIndirectClickDragBehavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay& PressPos) { if (OnPreCanInteractDelegate.IsBound()) { FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true}); OnPreCanInteractDelegate.Broadcast(Desc); } static const FInputRayHit InvalidRayHit; static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max()); return CanInteract() ? ValidRayHit : InvalidRayHit; }
337 Записывает в MultiIndirectClickDragBehavior->OnClickPressFunc значение [this](const FInputDeviceRay& InPressPos) { bIndirectManipulation = true; if (LastHitPart == ETransformGizmoPartIdentifier::Default) { LastHitPart = GetCurrentModeLastHitPart(); } return OnClickPress(InPressPos); }
346 Записывает в MultiIndirectClickDragBehavior->OnClickDragFunc значение [this](const FInputDeviceRay& InDragPos) { bIndirectManipulation = true; return OnClickDrag(InDragPos); }
351 Записывает в MultiIndirectClickDragBehavior->OnClickReleaseFunc значение [this](const FInputDeviceRay& InReleasePos) { bIndirectManipulation = false; return OnClickRelease(InReleasePos); }
356 Записывает в MultiIndirectClickDragBehavior->OnTerminateFunc значение [this]() { bIndirectManipulation = false; return OnTerminateDragSequence(); }
362 Объявляет — auto GetAxis = [this](const FInputDeviceState& InInput) { const bool bAddX = InInput.Mouse.Left.bDown; if (bSequentialIndirectAxesButtons) { const bool bAddY = InInput.Mouse.Middle.bDown; const bool bAddZ = InInput.Mouse.Right.bDown; return bAddX ? EAxis::X : bAddY ? EAxis::Y : bAddZ ? EAxis::Z : EAxis::None; } const bool bAddY = InInput.Mouse.Right.bDown; return InInput.Mouse.Middle.bDown || (bAddX && bAddY) ? EAxis::Z : bAddX ? EAxis::X : bAddY ? EAxis::Y : EAxis::None; };
375 Объявляет — auto GetHitPart = [this](const EAxis::Type InAxis) { static constexpr ETransformGizmoPartIdentifier TranslateIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::TranslateXAxis, ETransformGizmoPartIdentifier::TranslateYAxis, ETransformGizmoPartIdentifier::TranslateZAxis}; static constexpr ETransformGizmoPartIdentifier RotateIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateYAxis, ETransformGizmoPartIdentifier::RotateZAxis}; static constexpr ETransformGizmoPartIdentifier ScaleIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::ScaleXAxis, ETransformGizmoPartIdentifier::ScaleYAxis, ETransformGizmoPartIdentifier::ScaleZAxis}; static constexpr ETransformGizmoPartIdentifier GimbalIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal}; switch (CurrentMode) { case EGizmoTransformMode::Translate: return TranslateIds[InAxis]; case EGizmoTransformMode::Rotate: return bGimbalRotationMode ? GimbalIds[InAxis] : RotateIds[InAxis]; case EGizmoTransformMode::Scale: return ScaleIds[InAxis]; default: break; } return ETransformGizmoPartIdentifier::Default; };
411 Записывает в MultiIndirectClickDragBehavior->OnStateUpdated значение [this, GetAxis, GetHitPart](const FInputDeviceState& Input) { // disable indirect if the current axis is none const EAxis::Type Axis = GetAxis(Input); if (Axis == EAxis::None) { bIndirectManipulation = false; return; } bIndirectManipulation = true; const ETransformGizmoPartIdentifier HitPart = GetHitPart(Axis); if (HitPart != GetCurrentModeLastHitPart()) { // update interaction state UpdateInteractingState(false, GetCurrentModeLastHitPart(), true); SetModeLastHitPart(CurrentMode, HitPart); UpdateInteractingState(true, HitPart, true); // reinitialize OnClickPress data LastHitPart = HitPart; const uint8 HitPartIndex = static_cast<uint8>(LastHitPart); if (OnClickPressFunctions.IsValidIndex(HitPartIndex) && OnClickPressFunctions[HitPartIndex]) { OnClickPressFunctions[HitPartIndex](this, MultiIndirectClickDragBehavior->GetDeviceRay(Input)); } } }
440 Вызывает AddInputBehavior(MultiIndirectClickDragBehavior)
```

<a id="sym-1033636"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 266 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570202(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 266–276

```
265 Захват лямбды — [this]
267 Если (OnPreCanInteractDelegate.IsBound())
269   Объявляет — FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true});
270   Вызывает OnPreCanInteractDelegate.Broadcast(Desc)
273 Объявляет — static const FInputRayHit InvalidRayHit;
274 Объявляет — static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max());
275 Возвращает CanInteract() ? ValidRayHit : InvalidRayHit
```

<a id="sym-1033637"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 278 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570302(const FInputDeviceRay& InPressPos)
```

Лямбда AST · строки 278–286

```
277 Захват лямбды — [this]
279 Записывает в bIndirectManipulation значение true
280 Если (LastHitPart != ETransformGizmoPartIdentifier::Default && LastHitPart != GetCurrentModeLastHitPart())
282   Вызывает UpdateInteractingState(false, LastHitPart, true)
284 Записывает в LastHitPart значение GetCurrentModeLastHitPart()
285 Возвращает OnClickPress(InPressPos)
```

<a id="sym-1033638"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 288 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570402(const FInputDeviceRay& InDragPos)
```

Лямбда AST · строки 288–291

```
287 Захват лямбды — [this]
289 Записывает в bIndirectManipulation значение true
290 Возвращает OnClickDrag(InDragPos)
```

<a id="sym-1033639"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 293 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570502(const FInputDeviceRay& InReleasePos)
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [this]
294 Записывает в bIndirectManipulation значение false
295 Возвращает OnClickRelease(InReleasePos)
```

<a id="sym-1033640"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 298 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570602()
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [this]
299 Записывает в bIndirectManipulation значение false
300 Возвращает OnTerminateDragSequence()
```

<a id="sym-1033641"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 304 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570702(const FInputDeviceState& InputState)
```

Лямбда AST · строки 304–311

```
303 Захват лямбды — [this]
305 Если (FInputDeviceState::IsAltKeyDown(InputState))
308   Возвращает false
310 Возвращает !bSequentialIndirectAxesButtons || !FInputDeviceState::IsCtrlKeyDown(InputState)
```

<a id="sym-1033642"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 326 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570802(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 326–336

```
325 Захват лямбды — [this]
327 Если (OnPreCanInteractDelegate.IsBound())
329   Объявляет — FGizmoInteractionDescription Desc({.Ray=PressPos, .bIndirect=true});
330   Вызывает OnPreCanInteractDelegate.Broadcast(Desc)
333 Объявляет — static const FInputRayHit InvalidRayHit;
334 Объявляет — static const FInputRayHit ValidRayHit(TNumericLimits<double>::Max());
335 Возвращает CanInteract() ? ValidRayHit : InvalidRayHit
```

<a id="sym-1033643"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 338 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570902(const FInputDeviceRay& InPressPos)
```

Лямбда AST · строки 338–345

```
337 Захват лямбды — [this]
339 Записывает в bIndirectManipulation значение true
340 Если (LastHitPart == ETransformGizmoPartIdentifier::Default)
342   Записывает в LastHitPart значение GetCurrentModeLastHitPart()
344 Возвращает OnClickPress(InPressPos)
```

<a id="sym-1033644"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 347 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570a02(const FInputDeviceRay& InDragPos)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — [this]
348 Записывает в bIndirectManipulation значение true
349 Возвращает OnClickDrag(InDragPos)
```

<a id="sym-1033645"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 352 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570b02(const FInputDeviceRay& InReleasePos)
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this]
353 Записывает в bIndirectManipulation значение false
354 Возвращает OnClickRelease(InReleasePos)
```

<a id="sym-1033646"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 357 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570c02()
```

Лямбда AST · строки 357–360

```
356 Захват лямбды — [this]
358 Записывает в bIndirectManipulation значение false
359 Возвращает OnTerminateDragSequence()
```

<a id="sym-1033647"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 363 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570d02(const FInputDeviceState& InInput)
```

Лямбда AST · строки 363–373

```
362 Захват лямбды — [this]
364 Объявляет — const bool bAddX = InInput.Mouse.Left.bDown;
365 Если (bSequentialIndirectAxesButtons)
367   Объявляет — const bool bAddY = InInput.Mouse.Middle.bDown;
368   Объявляет — const bool bAddZ = InInput.Mouse.Right.bDown;
369   Возвращает bAddX ? EAxis::X : bAddY ? EAxis::Y : bAddZ ? EAxis::Z : EAxis::None
371 Объявляет — const bool bAddY = InInput.Mouse.Right.bDown;
372 Возвращает InInput.Mouse.Middle.bDown || (bAddX && bAddY) ? EAxis::Z : bAddX ? EAxis::X : bAddY ? EAxis::Y : EAxis::None
```

<a id="sym-1033648"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 376 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570e02(const EAxis::Type InAxis)
```

Лямбда AST · строки 376–409

```
375 Захват лямбды — [this]
377 Объявляет — static constexpr ETransformGizmoPartIdentifier TranslateIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::TranslateXAxis, ETransformGizmoPartIdentifier::TranslateYAxis, ETransformGizmoPartIdentifier::TranslateZAxis};
383 Объявляет — static constexpr ETransformGizmoPartIdentifier RotateIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateYAxis, ETransformGizmoPartIdentifier::RotateZAxis};
389 Объявляет — static constexpr ETransformGizmoPartIdentifier ScaleIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::ScaleXAxis, ETransformGizmoPartIdentifier::ScaleYAxis, ETransformGizmoPartIdentifier::ScaleZAxis};
395 Объявляет — static constexpr ETransformGizmoPartIdentifier GimbalIds [4] = { ETransformGizmoPartIdentifier::Default, ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal};
401 Выбор ветви — switch (CurrentMode)
403   Ветка EGizmoTransformMode::Translate
403     Возвращает TranslateIds[InAxis]
404   Ветка EGizmoTransformMode::Rotate
404     Возвращает bGimbalRotationMode ? GimbalIds[InAxis] : RotateIds[InAxis]
405   Ветка EGizmoTransformMode::Scale
405     Возвращает ScaleIds[InAxis]
406   Ветка default
406     Выходит из ближайшего цикла или switch — break;
408 Возвращает ETransformGizmoPartIdentifier::Default
```

<a id="sym-1033649"></a>

## UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 412 · function

```
UTransformGizmo::SetupIndirectBehaviors::__anon8c600a570f02(const FInputDeviceState& Input)
```

Лямбда AST · строки 412–439

```
411 Захват лямбды — [this, GetAxis, GetHitPart]
414 Объявляет — const EAxis::Type Axis = GetAxis(Input);
415 Если (Axis == EAxis::None)
417   Записывает в bIndirectManipulation значение false
418   Завершает вызов без значения
421 Записывает в bIndirectManipulation значение true
423 Объявляет — const ETransformGizmoPartIdentifier HitPart = GetHitPart(Axis);
424 Если (HitPart != GetCurrentModeLastHitPart())
427   Вызывает UpdateInteractingState(false, GetCurrentModeLastHitPart(), true)
428   Вызывает SetModeLastHitPart(CurrentMode, HitPart)
429   Вызывает UpdateInteractingState(true, HitPart, true)
432   Записывает в LastHitPart значение HitPart
433   Объявляет — const uint8 HitPartIndex = static_cast<uint8>(LastHitPart);
434   Если (OnClickPressFunctions.IsValidIndex(HitPartIndex) && OnClickPressFunctions[HitPartIndex])
436     Вызывает OnClickPressFunctions[HitPartIndex](this, MultiIndirectClickDragBehavior->GetDeviceRay(Input))
```

<a id="sym-1033650"></a>

## UTransformGizmo::SetupMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 443 · function

```
void UTransformGizmo::SetupMaterials()
```

AST · строки 443–501

```
445 Объявляет — auto GetBaseMaterial = [this]() -> UMaterial* { if (CustomizationFunction) { const FGizmoCustomization& GizmoCustomization = CustomizationFunction(); if (IsValid(GizmoCustomization.Material)) { return GizmoCustomization.Material.Get(); } } static const FString MaterialName = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_PseudoLitMasked.TransformGizmoMaterial_PseudoLitMasked"); UMaterial* Material = FindObject<UMaterial>(nullptr, *MaterialName); if (!Material) { Material = LoadObject<UMaterial>(nullptr, *MaterialName, nullptr, LOAD_None, nullptr); } return Material ? Material : GEngine->ArrowMaterial.Get(); };
466 Объявляет — UMaterial* AxisMaterialBase = GetBaseMaterial();
468 Записывает в AxisMaterialX значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
469 Вызывает AxisMaterialX->SetVectorParameterValue("GizmoColor", AxisDisplayInfo::GetAxisColor(EAxisList::X))
471 Записывает в AxisMaterialY значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
472 Вызывает AxisMaterialY->SetVectorParameterValue("GizmoColor", AxisDisplayInfo::GetAxisColor(EAxisList::Y))
474 Записывает в AxisMaterialZ значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
475 Вызывает AxisMaterialZ->SetVectorParameterValue("GizmoColor", AxisDisplayInfo::GetAxisColor(EAxisList::Z))
477 Записывает в GreyMaterial значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
478 Вызывает GreyMaterial->SetVectorParameterValue("GizmoColor", Style.GreyColor)
480 Записывает в WhiteMaterial значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
481 Вызывает WhiteMaterial->SetVectorParameterValue("GizmoColor", Style.WhiteColor)
483 Записывает в CurrentAxisMaterial значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
484 Вызывает CurrentAxisMaterial->SetVectorParameterValue("GizmoColor", Style.CurrentColor)
486 Записывает в OpaquePlaneMaterialXY значение UMaterialInstanceDynamic::Create(AxisMaterialBase, NULL)
487 Вызывает OpaquePlaneMaterialXY->SetVectorParameterValue("GizmoColor", FLinearColor::White)
489 Записывает в TransparentVertexColorMaterial значение (UMaterial*)StaticLoadObject( UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/WidgetVertexColorMaterial.WidgetVertexColorMaterial"), NULL, LOAD_None, NULL)
493 Записывает в GridMaterial значение (UMaterial*)StaticLoadObject( UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/WidgetGridVertexColorMaterial_Ma.WidgetGridVertexColorMaterial_Ma"), NULL, LOAD_None, NULL)
497 Если (!GridMaterial)
499   Записывает в GridMaterial значение TransparentVertexColorMaterial
```

<a id="sym-1033651"></a>

## UTransformGizmo::SetupMaterials::__anon8c600a571002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 446 · function

```
UMaterial * UTransformGizmo::SetupMaterials::__anon8c600a571002()
```

Лямбда AST · строки 446–464

```
445 Захват лямбды — [this]
447 Если (CustomizationFunction)
449   Объявляет — const FGizmoCustomization& GizmoCustomization = CustomizationFunction();
450   Если (IsValid(GizmoCustomization.Material))
452     Возвращает GizmoCustomization.Material.Get()
456 Объявляет — static const FString MaterialName = TEXT("/Engine/EditorMaterials/TransformGizmoMaterial_PseudoLitMasked.TransformGizmoMaterial_PseudoLitMasked");
457 Объявляет — UMaterial* Material = FindObject<UMaterial>(nullptr, *MaterialName);
458 Если (!Material)
460   Записывает в Material значение LoadObject<UMaterial>(nullptr, *MaterialName, nullptr, LOAD_None, nullptr)
463 Возвращает Material ? Material : GEngine->ArrowMaterial.Get()
```

<a id="sym-1033652"></a>

## UTransformGizmo::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 503 · function

```
void UTransformGizmo::Shutdown()
```

AST · строки 503–508

```
505 Вызывает ClearActiveTarget()
506 Вызывает OnSetActiveTarget.Clear()
507 Вызывает OnAboutToClearActiveTarget.Clear()
```

<a id="sym-1033653"></a>

## UTransformGizmo::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 510 · function

```
FTransform UTransformGizmo::GetGizmoTransform() const
```

AST · строки 510–532

```
512 Объявляет — const float Scale = TransformGizmoSource ? TransformGizmoSource->GetGizmoScale() : 1.0f;
514 Объявляет — auto GetCoordinateSystem = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoCoordSystemSpace(); } return GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem(); };
522 Объявляет — const bool bLocal = GetCoordinateSystem() == EToolContextCoordinateSystem::Local;
524 Объявляет — FTransform GizmoLocalToWorldTransform(CurrentTransform.GetTranslation());
525 Если (bLocal)
527   Вызывает GizmoLocalToWorldTransform.SetRotation(CurrentTransform.GetRotation())
529 Вызывает GizmoLocalToWorldTransform.SetScale3D(FVector(Scale, Scale, Scale))
531 Возвращает GizmoLocalToWorldTransform
```

<a id="sym-1033654"></a>

## UTransformGizmo::GetGizmoTransform::__anon8c600a571102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 515 · function

```
UTransformGizmo::GetGizmoTransform::__anon8c600a571102()
```

Лямбда AST · строки 515–521

```
514 Захват лямбды — [&]
516 Если (TransformGizmoSource)
518   Возвращает TransformGizmoSource->GetGizmoCoordSystemSpace()
520 Возвращает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem()
```

<a id="sym-1033655"></a>

## UTransformGizmo::CanRender

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 534 · function

```
bool UTransformGizmo::CanRender(IToolsContextRenderAPI * InRenderAPI) const
```

AST · строки 534–537

```
536 Возвращает CanInteract() && GizmoElementRoot && InRenderAPI
```

<a id="sym-1033656"></a>

## UTransformGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 539 · function

```
void UTransformGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 539–558

```
541 Если (CanRender(RenderAPI))
543   Записывает в CurrentTransform значение ActiveTarget->GetTransform()
545   Если (IsVisible())
547     Объявляет — const UE::GizmoRenderingUtil::FSceneViewWrapper WrappedSceneView(*RenderAPI->GetSceneView());
549     Объявляет — UGizmoElementBase::FRenderTraversalState RenderState;
550     Вызывает RenderState.Initialize(WrappedSceneView, GetGizmoTransform(), RenderAPI->GetCameraState().DPIScale)
551     Вызывает GizmoElementRoot->Render(RenderAPI, RenderState)
556   Вызывает RenderDebug(RenderAPI)
```

<a id="sym-1033657"></a>

## UTransformGizmo::RenderDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 560 · function

```
void UTransformGizmo::RenderDebug(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 560–623

```
562 Если (!GizmoLocals::bDebugDraw)
564   Завершает вызов без значения
567 Записывает в DebugData.TransformCurrent значение CurrentTransform
569 Объявляет — FToolDataVisualizer Draw;
570 Вызывает Draw.BeginFrame(RenderAPI)
572 Объявляет — static constexpr float ScreenSpaceHandleRadius = 15.0f;
574 Объявляет — const FVector CameraFacingNormal = -RenderAPI->GetSceneView()->GetViewDirection();
576 Объявляет — static const FLinearColor ActorStartColor = FLinearColor::Blue.CopyWithNewOpacity(0.5f);
577 Объявляет — static const FLinearColor ActorCurrentColor = FLinearColor(0.0f, 1.0f, 1.0f).CopyWithNewOpacity(0.5f);
579 Объявляет — static const FLinearColor InteractionStartColor = FLinearColor::Red.CopyWithNewOpacity(0.5f);
580 Объявляет — static const FLinearColor InteractionCurrentColor = FLinearColor::Yellow.CopyWithNewOpacity(0.5f);
583 Если (DebugData.bIsEditing)
586   Вызывает Draw.DrawCircle(DebugData.TransformStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, ActorStartColor, 0.0f, false)
587   Вызывает Draw.DrawCircle(DebugData.TransformCurrent.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, ActorCurrentColor, 0.0f, false)
588   Вызывает Draw.DrawLine(DebugData.TransformStart.GetLocation(), DebugData.TransformCurrent.GetLocation(), ActorCurrentColor, 0.0f, false)
591   Если (CurrentMode == EGizmoTransformMode::Rotate)
593     Объявляет — const float InteractionRadius = static_cast<float>(DebugData.InteractionRadius);
594     Объявляет — float ArcAngleMin = static_cast<float>(FMath::RadiansToDegrees(DebugData.InteractionAngleStart));
595     Объявляет — float ArcAngleMax = static_cast<float>(FMath::RadiansToDegrees(DebugData.InteractionAngleCurrent));
597     Объявляет — FVector StartNormal = (DebugData.InteractionStart.GetLocation() - DebugData.TransformStart.GetLocation()).GetSafeNormal();
598     Объявляет — FVector InteractionStartOvershoot = DebugData.TransformStart.GetLocation() + (StartNormal * InteractionRadius);
601     Вызывает Draw.DrawCircle(DebugData.InteractionStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
602     Вызывает Draw.DrawCircle(InteractionStartOvershoot, CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
603     Вызывает Draw.DrawCircle(DebugData.InteractionCurrent.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionCurrentColor, 0.0f, false)
605     Вызывает Draw.DrawCircle(DebugData.TransformStart.GetLocation(), DebugData.InteractionPlaneNormal, static_cast<float>(DebugData.InteractionRadius), 128, InteractionCurrentColor, 0.0f, false)
610     Вызывает Draw.DrawLine(DebugData.TransformStart.GetLocation(), InteractionStartOvershoot, InteractionStartColor.CopyWithNewOpacity(0.5f), 0.0f, false)
611     Вызывает Draw.DrawLine(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation(), InteractionCurrentColor, 0.0f, false)
613   Иначе
616     Вызывает Draw.DrawCircle(DebugData.InteractionStart.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionStartColor, 0.0f, false)
617     Вызывает Draw.DrawCircle(DebugData.InteractionCurrent.GetLocation(), CameraFacingNormal, ScreenSpaceHandleRadius, 16, InteractionCurrentColor, 0.0f, false)
618     Вызывает Draw.DrawLine(DebugData.InteractionStart.GetLocation(), DebugData.InteractionCurrent.GetLocation(), InteractionCurrentColor, 0.0f, false)
622 Вызывает Draw.EndFrame()
```

<a id="sym-1033658"></a>

## UTransformGizmo::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 625 · function

```
FInputRayHit UTransformGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & DevicePos)
```

Возвращает результат UpdateHoveredPart с аргументами DevicePos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает UpdateHoveredPart(DevicePos)
```

<a id="sym-1033659"></a>

## UTransformGizmo::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 630 · function

```
void UTransformGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 630–632

```
631 Пустое тело функции.
```

<a id="sym-1033660"></a>

## UTransformGizmo::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 634 · function

```
bool UTransformGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 634–638

```
636 Объявляет — const FInputRayHit RayHit = UpdateHoveredPart(DevicePos);
637 Возвращает RayHit.bHit
```

<a id="sym-1033661"></a>

## UTransformGizmo::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 640 · function

```
void UTransformGizmo::OnEndHover()
```

AST · строки 640–655

```
642 Если (HitTarget)
644   Если (LastHitPart != ETransformGizmoPartIdentifier::Default)
646     Вызывает UpdateHoverState(false, LastHitPart)
649   Объявляет — const ETransformGizmoPartIdentifier ModeHitPart = GetCurrentModeLastHitPart();
650   Если (ModeHitPart != ETransformGizmoPartIdentifier::Default)
652     Вызывает UpdateInteractingState(true, ModeHitPart, true)
```

<a id="sym-1033662"></a>

## UTransformGizmo::UpdateHoveredPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 657 · function

```
FInputRayHit UTransformGizmo::UpdateHoveredPart(const FInputDeviceRay & PressPos)
```

AST · строки 657–698

```
659 Если (!HitTarget || !IsVisible(EViewportContext::Hovered))
661   Возвращает FInputRayHit()
664 Объявляет — FInputRayHit RayHit = HitTarget->IsHit(PressPos);
666 Объявляет — ETransformGizmoPartIdentifier HitPart;
667 Если (RayHit.bHit && VerifyPartIdentifier(RayHit.HitIdentifier))
669   Записывает в HitPart значение static_cast<ETransformGizmoPartIdentifier>(RayHit.HitIdentifier)
671 Иначе
673   Записывает в HitPart значение ETransformGizmoPartIdentifier::Default
676 Если (HitPart != LastHitPart)
678   Если (LastHitPart != ETransformGizmoPartIdentifier::Default)
680     Вызывает UpdateHoverState(false, LastHitPart)
683   Если (HitPart != ETransformGizmoPartIdentifier::Default)
685     Вызывает UpdateHoverState(true, HitPart)
688   Записывает в LastHitPart значение HitPart
691 Объявляет — const ETransformGizmoPartIdentifier ModeHitPart = GetCurrentModeLastHitPart();
692 Если (ModeHitPart != ETransformGizmoPartIdentifier::Default)
694   Вызывает UpdateInteractingState(true, ModeHitPart, true)
697 Возвращает RayHit
```

<a id="sym-1033663"></a>

## UTransformGizmo::GetMaxPartIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 700 · function

```
uint32 UTransformGizmo::GetMaxPartIdentifier() const
```

AST · строки 700–703

```
702 Возвращает static_cast<uint32>(ETransformGizmoPartIdentifier::Max)
```

<a id="sym-1033664"></a>

## UTransformGizmo::VerifyPartIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 705 · function

```
bool UTransformGizmo::VerifyPartIdentifier(uint32 InPartIdentifier) const
```

AST · строки 705–715

```
707 Если (InPartIdentifier >= GetMaxPartIdentifier())
709   Вызывает UE_LOGF(LogTransformGizmo, Warning, "Unrecognized transform gizmo part identifier %d, valid identifiers are between 0-%d.", InPartIdentifier, GetMaxPartIdentifier())
711   Возвращает false
714 Возвращает true
```

<a id="sym-1033665"></a>

## UTransformGizmo::SetModeLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 717 · function

```
void UTransformGizmo::SetModeLastHitPart(const EGizmoTransformMode InMode,const ETransformGizmoPartIdentifier InIdentifier)
```

AST · строки 717–723

```
719 Если (InMode >= EGizmoTransformMode::None && InMode < EGizmoTransformMode::Max)
721   Записывает в LastHitPartPerMode[static_cast<uint8>(InMode)] значение InIdentifier
```

<a id="sym-1033666"></a>

## UTransformGizmo::GetInteractionAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 725 · function

```
EAxisList::Type UTransformGizmo::GetInteractionAxisList() const
```

AST с фрагментами · строки 725–730

```
727 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return InteractionAxisList;
729 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1033667"></a>

## UTransformGizmo::SetInteractionAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 732 · function

```
void UTransformGizmo::SetInteractionAxisList(const EAxisList::Type InAxisList)
```

AST с фрагментами · строки 732–737

```
734 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InteractionAxisList = InAxisList;
736 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1033668"></a>

## UTransformGizmo::GetCurrentModeLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 739 · function

```
ETransformGizmoPartIdentifier UTransformGizmo::GetCurrentModeLastHitPart() const
```

AST · строки 739–770

```
741 Объявляет — auto GetTransformMode = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoMode(); } const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode(); switch (ActiveGizmoMode) { case EToolContextTransformGizmoMode::NoGizmo: return EGizmoTransformMode::None; case EToolContextTransformGizmoMode::Translation: return EGizmoTransformMode::Translate; case EToolContextTransformGizmoMode::Rotation: return EGizmoTransformMode::Rotate; case EToolContextTransformGizmoMode::Scale: return EGizmoTransformMode::Scale; case EToolContextTransformGizmoMode::Combined: return EGizmoTransformMode::None; } return EGizmoTransformMode::None; };
766 Объявляет — const EGizmoTransformMode GizmoTransformMode = GetTransformMode();
767 Возвращает (GizmoTransformMode < EGizmoTransformMode::Max) ? LastHitPartPerMode[static_cast<uint8>(GizmoTransformMode)] : ETransformGizmoPartIdentifier::Default
```

<a id="sym-1033669"></a>

## UTransformGizmo::GetCurrentModeLastHitPart::__anon8c600a571202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 742 · function

```
UTransformGizmo::GetCurrentModeLastHitPart::__anon8c600a571202()
```

Лямбда AST · строки 742–764

```
741 Захват лямбды — [&]
743 Если (TransformGizmoSource)
745   Возвращает TransformGizmoSource->GetGizmoMode()
748 Объявляет — const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode();
749 Выбор ветви — switch (ActiveGizmoMode)
751   Ветка EToolContextTransformGizmoMode::NoGizmo
752     Возвращает EGizmoTransformMode::None
753   Ветка EToolContextTransformGizmoMode::Translation
754     Возвращает EGizmoTransformMode::Translate
755   Ветка EToolContextTransformGizmoMode::Rotation
756     Возвращает EGizmoTransformMode::Rotate
757   Ветка EToolContextTransformGizmoMode::Scale
758     Возвращает EGizmoTransformMode::Scale
759   Ветка EToolContextTransformGizmoMode::Combined
760     Возвращает EGizmoTransformMode::None
763 Возвращает EGizmoTransformMode::None
```

<a id="sym-1033670"></a>

## UTransformGizmo::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 772 · function

```
FInputRayHit UTransformGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 772–796

```
774 Объявляет — FInputRayHit RayHit;
776 Если (IsVisible(EViewportContext::Hovered) && CanInteract() && HitTarget)
778   Записывает в RayHit значение HitTarget->IsHit(PressPos)
779   Объявляет — ETransformGizmoPartIdentifier HitPart;
780   Если (RayHit.bHit && VerifyPartIdentifier(RayHit.HitIdentifier))
782     Записывает в HitPart значение static_cast<ETransformGizmoPartIdentifier>(RayHit.HitIdentifier)
784   Иначе
786     Записывает в HitPart значение ETransformGizmoPartIdentifier::Default
789   Если (HitPart != ETransformGizmoPartIdentifier::Default)
791     Записывает в LastHitPart значение static_cast<ETransformGizmoPartIdentifier>(RayHit.HitIdentifier)
795 Возвращает RayHit
```

<a id="sym-1033671"></a>

## UTransformGizmo::UpdateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 798 · function

```
void UTransformGizmo::UpdateMode()
```

AST · строки 798–846

```
800 Объявляет — auto GetTransformMode = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoMode(); } const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode(); switch (ActiveGizmoMode) { case EToolContextTransformGizmoMode::Translation: return EGizmoTransformMode::Translate; case EToolContextTransformGizmoMode::Rotation: return EGizmoTransformMode::Rotate; case EToolContextTransformGizmoMode::Scale: return EGizmoTransformMode::Scale; } return EGizmoTransformMode::None; };
817 Объявляет — auto GetAxisToDraw = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoAxisToDraw(TransformGizmoSource->GetGizmoMode()); } return EAxisList::Type::All; };
826 Объявляет — const EGizmoTransformMode NewMode = GetTransformMode();
827 Объявляет — const EAxisList::Type NewAxisToDraw = GetAxisToDraw();
829 Если (NewMode != CurrentMode)
831   Вызывает EnableMode(CurrentMode, EAxisList::None)
832   Вызывает EnableMode(NewMode, NewAxisToDraw)
834   Записывает в CurrentMode значение NewMode
835   Записывает в CurrentAxisToDraw значение NewAxisToDraw
837 Иначе
837   Если (NewAxisToDraw != CurrentAxisToDraw)
839     Вызывает EnableMode(CurrentMode, NewAxisToDraw)
840     Записывает в CurrentAxisToDraw значение NewAxisToDraw
842   Иначе
842     Если (CurrentMode == EGizmoTransformMode::Rotate && bGimbalRotationMode != GetRotationContext().bUseExplicitRotator)
844       Вызывает UpdateRotationMode()
```

<a id="sym-1033672"></a>

## UTransformGizmo::UpdateMode::__anon8c600a571302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 801 · function

```
UTransformGizmo::UpdateMode::__anon8c600a571302()
```

Лямбда AST · строки 801–815

```
800 Захват лямбды — [&]
802 Если (TransformGizmoSource)
804   Возвращает TransformGizmoSource->GetGizmoMode()
807 Объявляет — const EToolContextTransformGizmoMode ActiveGizmoMode = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode();
808 Выбор ветви — switch (ActiveGizmoMode)
810   Ветка EToolContextTransformGizmoMode::Translation
810     Возвращает EGizmoTransformMode::Translate
811   Ветка EToolContextTransformGizmoMode::Rotation
811     Возвращает EGizmoTransformMode::Rotate
812   Ветка EToolContextTransformGizmoMode::Scale
812     Возвращает EGizmoTransformMode::Scale
814 Возвращает EGizmoTransformMode::None
```

<a id="sym-1033673"></a>

## UTransformGizmo::UpdateMode::__anon8c600a571402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 818 · function

```
UTransformGizmo::UpdateMode::__anon8c600a571402()
```

Лямбда AST · строки 818–824

```
817 Захват лямбды — [&]
819 Если (TransformGizmoSource)
821   Возвращает TransformGizmoSource->GetGizmoAxisToDraw(TransformGizmoSource->GetGizmoMode())
823 Возвращает EAxisList::Type::All
```

<a id="sym-1033674"></a>

## UTransformGizmo::UpdateRotationMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 848 · function

```
void UTransformGizmo::UpdateRotationMode()
```

AST · строки 848–903

```
850 Вызывает EnableMode(EGizmoTransformMode::Rotate, CurrentAxisToDraw)
852 Если (GetCurrentModeLastHitPart() != ETransformGizmoPartIdentifier::Default)
854   Объявляет — const ETransformGizmoPartIdentifier PreviousHitPart = GetCurrentModeLastHitPart();
855   Вызывает UpdateInteractingState(false, PreviousHitPart, true)
857   Объявляет — ETransformGizmoPartIdentifier NewHitPart = ETransformGizmoPartIdentifier::RotateArcball;
859   Объявляет — constexpr uint8 RotateId = static_cast<uint8>(EGizmoTransformMode::Rotate);
860   Если (bGimbalRotationMode)
862     Выбор ветви — switch (LastHitPartPerMode[RotateId])
864       Ветка ETransformGizmoPartIdentifier::RotateXAxis
865         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateXGimbal
866         Выходит из ближайшего цикла или switch — break;
867       Ветка ETransformGizmoPartIdentifier::RotateYAxis
868         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateYGimbal
869         Выходит из ближайшего цикла или switch — break;
870       Ветка ETransformGizmoPartIdentifier::RotateZAxis
871         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateZGimbal
872         Выходит из ближайшего цикла или switch — break;
873       Ветка ETransformGizmoPartIdentifier::RotateScreenSpace
874         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateArcball
875         Выходит из ближайшего цикла или switch — break;
876       Ветка default
877         Выходит из ближайшего цикла или switch — break;
880   Иначе
882     Выбор ветви — switch (LastHitPartPerMode[RotateId])
884       Ветка ETransformGizmoPartIdentifier::RotateXGimbal
885         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateXAxis
886         Выходит из ближайшего цикла или switch — break;
887       Ветка ETransformGizmoPartIdentifier::RotateYGimbal
888         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateYAxis
889         Выходит из ближайшего цикла или switch — break;
890       Ветка ETransformGizmoPartIdentifier::RotateZGimbal
891         Записывает в NewHitPart значение ETransformGizmoPartIdentifier::RotateZAxis
892         Выходит из ближайшего цикла или switch — break;
893       Ветка default
894         Выходит из ближайшего цикла или switch — break;
898   Вызывает SetModeLastHitPart(CurrentMode, NewHitPart)
900   Объявляет — static constexpr bool bInInteracting = true, bIdOnly = true;
901   Вызывает UpdateInteractingState(bInInteracting, NewHitPart, bIdOnly)
```

<a id="sym-1033675"></a>

## UTransformGizmo::EnableMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 905 · function

```
void UTransformGizmo::EnableMode(EGizmoTransformMode InMode,EAxisList::Type InAxisListToDraw)
```

AST · строки 905–919

```
907 Если (InMode == EGizmoTransformMode::Translate)
909   Вызывает EnableTranslate(InAxisListToDraw)
911 Иначе
911   Если (InMode == EGizmoTransformMode::Rotate)
913     Вызывает EnableRotate(InAxisListToDraw)
915   Иначе
915     Если (InMode == EGizmoTransformMode::Scale)
917       Вызывает EnableScale(InAxisListToDraw)
```

<a id="sym-1033676"></a>

## UTransformGizmo::EnableTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 921 · function

```
void UTransformGizmo::EnableTranslate(EAxisList::Type InAxisListToDraw)
```

AST · строки 921–978

```
923 Вызывает check(GizmoElementRoot)
925 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
926 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
927 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
928 Объявляет — const bool bEnableAny = bEnableX || bEnableY || bEnableZ;
930 Если (bEnableX && TranslateXAxisElement == nullptr)
932   Записывает в TranslateXAxisElement значение MakeTranslateAxis(ETransformGizmoPartIdentifier::TranslateXAxis, FVector::XAxisVector, FVector::YAxisVector, AxisMaterialX)
933   Вызывает GizmoElementRoot->Add(TranslateXAxisElement)
936 Если (bEnableY && TranslateYAxisElement == nullptr)
938   Записывает в TranslateYAxisElement значение MakeTranslateAxis(ETransformGizmoPartIdentifier::TranslateYAxis, FVector::YAxisVector, FVector::ZAxisVector, AxisMaterialY)
939   Вызывает GizmoElementRoot->Add(TranslateYAxisElement)
942 Если (bEnableZ && TranslateZAxisElement == nullptr)
944   Записывает в TranslateZAxisElement значение MakeTranslateAxis(ETransformGizmoPartIdentifier::TranslateZAxis, FVector::ZAxisVector, FVector::XAxisVector, AxisMaterialZ)
945   Вызывает GizmoElementRoot->Add(TranslateZAxisElement)
948 Если (bEnableAny && TranslateScreenSpaceElement == nullptr)
950   Записывает в TranslateScreenSpaceElement значение MakeTranslateScreenSpaceHandle()
951   Вызывает GizmoElementRoot->Add(TranslateScreenSpaceElement)
954 Если (TranslateXAxisElement)
956   Вызывает TranslateXAxisElement->SetEnabled(bEnableX)
957   Вызывает TranslateXAxisElement->SetHitMask(TranslateScreenSpaceElement)
960 Если (TranslateYAxisElement)
962   Вызывает TranslateYAxisElement->SetEnabled(bEnableY)
963   Вызывает TranslateYAxisElement->SetHitMask(TranslateScreenSpaceElement)
966 Если (TranslateZAxisElement)
968   Вызывает TranslateZAxisElement->SetEnabled(bEnableZ)
969   Вызывает TranslateZAxisElement->SetHitMask(TranslateScreenSpaceElement)
972 Если (TranslateScreenSpaceElement)
974   Вызывает TranslateScreenSpaceElement->SetEnabled(bEnableAny)
977 Вызывает EnablePlanarObjects(true, bEnableX, bEnableY, bEnableZ)
```

<a id="sym-1033677"></a>

## UTransformGizmo::EnablePlanarObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 980 · function

```
void UTransformGizmo::EnablePlanarObjects(bool bTranslate,bool bEnableX,bool bEnableY,bool bEnableZ)
```

AST · строки 980–1025

```
982 Вызывает check(GizmoElementRoot)
984 Объявляет — auto EnablePlanarElement = [this]( TObjectPtr<UGizmoElementBox>& PlanarElement, ETransformGizmoPartIdentifier PartId, const FVector& Axis0, const FVector& Axis1, const FVector& Axis2, UMaterialInterface* Material, bool bEnable) { if (bEnable && PlanarElement == nullptr) { PlanarElement = MakePlanarHandle(PartId, Axis0, Axis1, Axis2, Material); GizmoElementRoot->Add(PlanarElement); } if (PlanarElement) { PlanarElement->SetEnabled(bEnable); } };
1005 Объявляет — const bool bEnableXY = bEnableX && bEnableY;
1006 Объявляет — const bool bEnableYZ = bEnableY && bEnableZ;
1007 Объявляет — const bool bEnableXZ = bEnableX && bEnableZ;
1009 Объявляет — const FVector XAxis = FVector::XAxisVector;
1010 Объявляет — const FVector YAxis = FVector::YAxisVector;
1011 Объявляет — const FVector ZAxis = FVector::ZAxisVector;
1013 Если (bTranslate)
1015   Вызывает EnablePlanarElement(TranslatePlanarXYElement, ETransformGizmoPartIdentifier::TranslateXYPlanar, XAxis, YAxis, ZAxis, AxisMaterialZ, bEnableXY)
1016   Вызывает EnablePlanarElement(TranslatePlanarYZElement, ETransformGizmoPartIdentifier::TranslateYZPlanar, YAxis, ZAxis, XAxis, AxisMaterialX, bEnableYZ)
1017   Вызывает EnablePlanarElement(TranslatePlanarXZElement, ETransformGizmoPartIdentifier::TranslateXZPlanar, ZAxis, XAxis, YAxis, AxisMaterialY, bEnableXZ)
1019 Иначе
1021   Вызывает EnablePlanarElement(ScalePlanarXYElement, ETransformGizmoPartIdentifier::ScaleXYPlanar, XAxis, YAxis, ZAxis, AxisMaterialZ, bEnableXY)
1022   Вызывает EnablePlanarElement(ScalePlanarYZElement, ETransformGizmoPartIdentifier::ScaleYZPlanar, YAxis, ZAxis, XAxis, AxisMaterialX, bEnableYZ)
1023   Вызывает EnablePlanarElement(ScalePlanarXZElement, ETransformGizmoPartIdentifier::ScaleXZPlanar, ZAxis, XAxis, YAxis, AxisMaterialY, bEnableXZ)
```

<a id="sym-1033678"></a>

## UTransformGizmo::EnablePlanarObjects::__anon8c600a571502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 992 · function

```
UTransformGizmo::EnablePlanarObjects::__anon8c600a571502( TObjectPtr<UGizmoElementBox>& PlanarElement, ETransformGizmoPartIdentifier PartId, const FVector& Axis0, const FVector& Axis1, const FVector& Axis2, UMaterialInterface* Material, bool bEnable)
```

Лямбда AST · строки 992–1003

```
984 Захват лямбды — [this]
993 Если (bEnable && PlanarElement == nullptr)
995   Записывает в PlanarElement значение MakePlanarHandle(PartId, Axis0, Axis1, Axis2, Material)
996   Вызывает GizmoElementRoot->Add(PlanarElement)
999 Если (PlanarElement)
1001   Вызывает PlanarElement->SetEnabled(bEnable)
```

<a id="sym-1033679"></a>

## UTransformGizmo::EnableRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1027 · function

```
void UTransformGizmo::EnableRotate(EAxisList::Type InAxisListToDraw)
```

AST · строки 1027–1117

```
1029 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
1030 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
1031 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
1032 Объявляет — const bool bEnableAll = bEnableX && bEnableY && bEnableZ;
1034 Записывает в bGimbalRotationMode значение (bEnableX || bEnableY || bEnableZ) && GetRotationContext().bUseExplicitRotator
1038 Объявляет — auto EnableRotateElement = [this](TObjectPtr<UGizmoElementTorus>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const bool bEnableAxis) { if (bEnableAxis) { if (!InOutElement) { InOutElement = MakeDefaultRotateAxis(InPartId); GizmoElementRoot->Add(InOutElement); } } if (InOutElement) { InOutElement->SetEnabled(bEnableAxis && !bGimbalRotationMode); } };
1055 Вызывает EnableRotateElement(RotateXAxisElement, ETransformGizmoPartIdentifier::RotateXAxis, bEnableX)
1056 Вызывает EnableRotateElement(RotateYAxisElement, ETransformGizmoPartIdentifier::RotateYAxis, bEnableY)
1057 Вызывает EnableRotateElement(RotateZAxisElement, ETransformGizmoPartIdentifier::RotateZAxis, bEnableZ)
1062 Объявляет — auto EnableGimbalRotateElement = [this](TObjectPtr<UGizmoElementTorus>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const bool bEnable) { if (bEnable) { if (!InOutElement) { InOutElement = MakeDefaultRotateAxis(InPartId); RotateGimbalElement->Add(InOutElement); } } if (InOutElement) { InOutElement->SetEnabled(bEnable && bGimbalRotationMode); } };
1079 Вызывает EnableGimbalRotateElement(RotateXGimbalElement, ETransformGizmoPartIdentifier::RotateXGimbal, bEnableX)
1080 Вызывает EnableGimbalRotateElement(RotateYGimbalElement, ETransformGizmoPartIdentifier::RotateYGimbal, bEnableY)
1081 Вызывает EnableGimbalRotateElement(RotateZGimbalElement, ETransformGizmoPartIdentifier::RotateZGimbal, bEnableZ)
1083 Если (RotateGimbalElement)
1085   Вызывает RotateGimbalElement->SetEnabled(bEnableAll && bGimbalRotationMode)
1090 Если (bEnableAll)
1092   Если (!RotateScreenSpaceElement)
1094     Записывает в RotateScreenSpaceElement значение MakeRotateCircleHandle( ETransformGizmoPartIdentifier::RotateScreenSpace, Style.RotateCircleRadius + Style.RotateScreenSpaceRadiusOffset, Style.RotateScreenSpaceCircleColor, EGizmoElementDrawType::Line)
1099     Вызывает GizmoElementRoot->Add(RotateScreenSpaceElement)
1102   Если (!RotateArcballElement)
1104     Записывает в RotateArcballElement значение MakeArcballCircleHandle(ETransformGizmoPartIdentifier::RotateArcball, Style.RotateArcballSphereRadius, Style.RotateArcballCircleColor)
1105     Вызывает GizmoElementRoot->Add(RotateArcballElement)
1109 Если (RotateScreenSpaceElement)
1111   Вызывает RotateScreenSpaceElement->SetEnabled(bEnableAll && !bGimbalRotationMode)
1113 Если (RotateArcballElement)
1115   Вызывает RotateArcballElement->SetEnabled(bEnableAll)
```

<a id="sym-1033680"></a>

## UTransformGizmo::EnableRotate::__anon8c600a571602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1039 · function

```
UTransformGizmo::EnableRotate::__anon8c600a571602(TObjectPtr<UGizmoElementTorus>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const bool bEnableAxis)
```

Лямбда AST · строки 1039–1053

```
1038 Захват лямбды — [this]
1040 Если (bEnableAxis)
1042   Если (!InOutElement)
1044     Записывает в InOutElement значение MakeDefaultRotateAxis(InPartId)
1045     Вызывает GizmoElementRoot->Add(InOutElement)
1049 Если (InOutElement)
1051   Вызывает InOutElement->SetEnabled(bEnableAxis && !bGimbalRotationMode)
```

<a id="sym-1033681"></a>

## UTransformGizmo::EnableRotate::__anon8c600a571702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1063 · function

```
UTransformGizmo::EnableRotate::__anon8c600a571702(TObjectPtr<UGizmoElementTorus>& InOutElement, const ETransformGizmoPartIdentifier InPartId, const bool bEnable)
```

Лямбда AST · строки 1063–1077

```
1062 Захват лямбды — [this]
1064 Если (bEnable)
1066   Если (!InOutElement)
1068     Записывает в InOutElement значение MakeDefaultRotateAxis(InPartId)
1069     Вызывает RotateGimbalElement->Add(InOutElement)
1073 Если (InOutElement)
1075   Вызывает InOutElement->SetEnabled(bEnable && bGimbalRotationMode)
```

<a id="sym-1033682"></a>

## UTransformGizmo::EnableScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1119 · function

```
void UTransformGizmo::EnableScale(EAxisList::Type InAxisListToDraw)
```

AST · строки 1119–1174

```
1121 Вызывает check(GizmoElementRoot)
1123 Объявляет — using namespace UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals;
1125 Объявляет — const bool bEnableX = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::X);
1126 Объявляет — const bool bEnableY = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Y);
1127 Объявляет — const bool bEnableZ = static_cast<uint8>(InAxisListToDraw) & static_cast<uint8>(EAxisList::Z);
1129 Если (bEnableX && ScaleXAxisElement == nullptr)
1131   Записывает в ScaleXAxisElement значение MakeScaleAxis(ETransformGizmoPartIdentifier::ScaleXAxis, FVector::XAxisVector, GetAxisSideVector<EAxis::X>(), AxisMaterialX)
1132   Вызывает GizmoElementRoot->Add(ScaleXAxisElement)
1135 Если (bEnableY && ScaleYAxisElement == nullptr)
1137   Записывает в ScaleYAxisElement значение MakeScaleAxis(ETransformGizmoPartIdentifier::ScaleYAxis, FVector::YAxisVector, GetAxisSideVector<EAxis::Y>(), AxisMaterialY)
1138   Вызывает GizmoElementRoot->Add(ScaleYAxisElement)
1141 Если (bEnableZ && ScaleZAxisElement == nullptr)
1143   Записывает в ScaleZAxisElement значение MakeScaleAxis(ETransformGizmoPartIdentifier::ScaleZAxis, FVector::ZAxisVector, GetAxisSideVector<EAxis::Z>(), AxisMaterialZ)
1144   Вызывает GizmoElementRoot->Add(ScaleZAxisElement)
1147 Если ((bEnableX || bEnableY || bEnableZ) && ScaleUniformElement == nullptr)
1149   Записывает в ScaleUniformElement значение MakeUniformScaleHandle()
1150   Вызывает GizmoElementRoot->Add(ScaleUniformElement)
1153 Если (ScaleXAxisElement)
1155   Вызывает ScaleXAxisElement->SetEnabled(bEnableX)
1158 Если (ScaleYAxisElement)
1160   Вызывает ScaleYAxisElement->SetEnabled(bEnableY)
1163 Если (ScaleZAxisElement)
1165   Вызывает ScaleZAxisElement->SetEnabled(bEnableZ)
1168 Если (ScaleUniformElement)
1170   Вызывает ScaleUniformElement->SetEnabled(bEnableX || bEnableY || bEnableZ)
1173 Вызывает EnablePlanarObjects(false, bEnableX, bEnableY, bEnableZ)
```

<a id="sym-1033683"></a>

## UTransformGizmo::UpdateCameraAxisSource

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1176 · function

```
void UTransformGizmo::UpdateCameraAxisSource()
```

AST · строки 1176–1187

```
1178 Объявляет — FViewCameraState CameraState;
1179 Вызывает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
1180 Если (CameraAxisSource != nullptr)
1182   Записывает в CameraAxisSource->Origin значение ActiveTarget ? ActiveTarget->GetTransform().GetLocation() : FVector::ZeroVector
1183   Записывает в CameraAxisSource->Direction значение -CameraState.Forward()
1184   Записывает в CameraAxisSource->TangentX значение CameraState.Right()
1185   Записывает в CameraAxisSource->TangentY значение CameraState.Up()
```

<a id="sym-1033684"></a>

## UTransformGizmo::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1189 · function

```
bool UTransformGizmo::IsVisible(const EViewportContext InViewportContext) const
```

AST · строки 1189–1196

```
1191 Если (TransformGizmoSource)
1193   Возвращает bVisible && TransformGizmoSource->GetVisible(InViewportContext)
1195 Возвращает bVisible
```

<a id="sym-1033685"></a>

## UTransformGizmo::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1198 · function

```
bool UTransformGizmo::CanInteract(const EViewportContext InViewportContext) const
```

AST · строки 1198–1206

```
1200 Объявляет — const bool bValidMode = CurrentMode > EGizmoTransformMode::None && CurrentMode < EGizmoTransformMode::Max;
1201 Если (TransformGizmoSource)
1203   Возвращает bValidMode && TransformGizmoSource->CanInteract(InViewportContext)
1205 Возвращает bValidMode && bVisible
```

<a id="sym-1033686"></a>

## UTransformGizmo::GetRotationContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1208 · function

```
const FRotationContext & UTransformGizmo::GetRotationContext() const
```

Границы Ctags · строки 1208–1212

```
1210 Объявляет — static const FRotationContext Context;
1211 Возвращает TransformGizmoSource ? TransformGizmoSource->GetRotationContext() : Context
```

<a id="sym-1033687"></a>

## UTransformGizmo::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1214 · function

```
void UTransformGizmo::Tick(float DeltaTime)
```

AST · строки 1214–1231

```
1216 Если (PendingDragFunction)
1218   Вызывает PendingDragFunction()
1219   Вызывает PendingDragFunction.Reset()
1222 Вызывает UpdateMode()
1224 Вызывает UpdateCameraAxisSource()
1227 Если (RotateGimbalElement)
1229   Записывает в RotateGimbalElement->RotationContext значение GetRotationContext()
```

<a id="sym-1033688"></a>

## UTransformGizmo::SetActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1233 · function

```
void UTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider,IGizmoStateTarget * InStateTarget)
```

AST · строки 1233–1271

```
1235 Если (ActiveTarget != nullptr)
1237   Вызывает ClearActiveTarget()
1240 Записывает в ActiveTarget значение Target
1243 Записывает в CurrentMode значение EGizmoTransformMode::None
1245 Если (!ActiveTarget)
1247   Завершает вызов без значения
1252 Если (TransactionProvider == nullptr)
1254   Записывает в TransactionProvider значение GetGizmoManager()
1257 Если (InStateTarget)
1259   Вызывает StateTarget.SetInterface(InStateTarget)
1260   Вызывает StateTarget.SetObject(CastChecked<UObject>(InStateTarget))
1262 Иначе
1264   Записывает в StateTarget значение UGizmoObjectModifyStateTarget::Construct(Target, LOCTEXT("UTransformGizmoTransaction", "Transform"), TransactionProvider, this)
1268 Записывает в CameraAxisSource значение NewObject<UGizmoConstantFrameAxisSource>(this)
1270 Вызывает OnSetActiveTarget.Broadcast(this, ActiveTarget)
```

<a id="sym-1033689"></a>

## UTransformGizmo::SetNewChildScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1274 · function

```
void UTransformGizmo::SetNewChildScale(const FVector & NewChildScale)
```

AST · строки 1274–1281

```
1276 Объявляет — FTransform NewTransform = ActiveTarget->GetTransform();
1277 Вызывает NewTransform.SetScale3D(NewChildScale)
1279 Объявляет — TGuardValue GuardValue(ActiveTarget->bSetPivotMode, true);
1280 Вызывает ActiveTarget->SetTransform(NewTransform)
```

<a id="sym-1033690"></a>

## UTransformGizmo::SetVisibility

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1283 · function

```
void UTransformGizmo::SetVisibility(bool bVisibleIn)
```

Выполняет присваивание bVisible из bVisibleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1283–1286

```
1285 Записывает в bVisible значение bVisibleIn
```

<a id="sym-1033691"></a>

## UTransformGizmo::SetCustomizationFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1288 · function

```
void UTransformGizmo::SetCustomizationFunction(const TFunction<const FGizmoCustomization ()> & InFunction)
```

Выполняет присваивание CustomizationFunction из InFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1288–1291

```
1290 Записывает в CustomizationFunction значение InFunction
```

<a id="sym-1033692"></a>

## UTransformGizmo::HandleWidgetModeChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1293 · function

```
void UTransformGizmo::HandleWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 1293–1339

```
1295 Объявляет — auto GetTransformMode = [InWidgetMode]() { switch (InWidgetMode) { case UE::Widget::EWidgetMode::WM_Translate: return EGizmoTransformMode::Translate; case UE::Widget::EWidgetMode::WM_Rotate: return EGizmoTransformMode::Rotate; case UE::Widget::EWidgetMode::WM_Scale: return EGizmoTransformMode::Scale; default: return EGizmoTransformMode::None; } };
1305 Объявляет — const EGizmoTransformMode NewMode = GetTransformMode();
1307 Если (CurrentMode != EGizmoTransformMode::None && NewMode == CurrentMode)
1309   Объявляет — const ETransformGizmoPartIdentifier CurrentModeLastHitPart = GetCurrentModeLastHitPart();
1310   Объявляет — auto GetModeDefaultHitPart = [NewMode, CurrentModeLastHitPart, bGimbal = bGimbalRotationMode]() { const bool bIsRotateArcBall = (CurrentModeLastHitPart == ETransformGizmoPartIdentifier::RotateArcball); switch (NewMode) { case EGizmoTransformMode::Translate: return ETransformGizmoPartIdentifier::TranslateScreenSpace; case EGizmoTransformMode::Rotate: return bGimbal ? ETransformGizmoPartIdentifier::RotateArcball : bIsRotateArcBall ? ETransformGizmoPartIdentifier::RotateScreenSpace : ETransformGizmoPartIdentifier::RotateArcball; case EGizmoTransformMode::Scale: return ETransformGizmoPartIdentifier::ScaleUniform; default: return ETransformGizmoPartIdentifier::Default; } };
1326   Объявляет — const ETransformGizmoPartIdentifier DefaultHitPart = GetModeDefaultHitPart();
1327   Если (DefaultHitPart != CurrentModeLastHitPart)
1330     Вызывает ResetInteractingStates(CurrentMode)
1331     Вызывает ResetHoverStates(CurrentMode)
1333     Вызывает SetModeLastHitPart(CurrentMode, DefaultHitPart)
1334     Вызывает UpdateInteractingState(true, DefaultHitPart, true)
1338 Записывает в LastHitPart значение ETransformGizmoPartIdentifier::Default
```

<a id="sym-1033693"></a>

## UTransformGizmo::HandleWidgetModeChanged::__anon8c600a571802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1296 · function

```
UTransformGizmo::HandleWidgetModeChanged::__anon8c600a571802()
```

Лямбда AST · строки 1296–1304

```
1295 Захват лямбды — [InWidgetMode]
1297 Выбор ветви — switch (InWidgetMode)
1299   Ветка UE::Widget::EWidgetMode::WM_Translate
1299     Возвращает EGizmoTransformMode::Translate
1300   Ветка UE::Widget::EWidgetMode::WM_Rotate
1300     Возвращает EGizmoTransformMode::Rotate
1301   Ветка UE::Widget::EWidgetMode::WM_Scale
1301     Возвращает EGizmoTransformMode::Scale
1302   Ветка default
1302     Возвращает EGizmoTransformMode::None
```

<a id="sym-1033694"></a>

## UTransformGizmo::HandleWidgetModeChanged::__anon8c600a571902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1311 · function

```
UTransformGizmo::HandleWidgetModeChanged::__anon8c600a571902()
```

Лямбда AST · строки 1311–1324

```
1310 Захват лямбды — [NewMode, CurrentModeLastHitPart, bGimbal = bGimbalRotationMode]
1312 Объявляет — const bool bIsRotateArcBall = (CurrentModeLastHitPart == ETransformGizmoPartIdentifier::RotateArcball);
1313 Выбор ветви — switch (NewMode)
1315   Ветка EGizmoTransformMode::Translate
1316     Возвращает ETransformGizmoPartIdentifier::TranslateScreenSpace
1317   Ветка EGizmoTransformMode::Rotate
1318     Возвращает bGimbal ? ETransformGizmoPartIdentifier::RotateArcball : bIsRotateArcBall ? ETransformGizmoPartIdentifier::RotateScreenSpace : ETransformGizmoPartIdentifier::RotateArcball
1319   Ветка EGizmoTransformMode::Scale
1320     Возвращает ETransformGizmoPartIdentifier::ScaleUniform
1321   Ветка default
1322     Возвращает ETransformGizmoPartIdentifier::Default
```

<a id="sym-1033695"></a>

## UTransformGizmo::OnParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1341 · function

```
void UTransformGizmo::OnParametersChanged(const FGizmosParameters & InParameters)
```

AST · строки 1341–1381

```
1343 Если (InParameters.bSequentialIndirectAxesButtons != bSequentialIndirectAxesButtons)
1345   Записывает в bSequentialIndirectAxesButtons значение InParameters.bSequentialIndirectAxesButtons
1348   Если (MultiIndirectClickDragBehavior)
1350     Если (bSequentialIndirectAxesButtons)
1352       Вызывает MultiIndirectClickDragBehavior->EnableButton(EKeys::MiddleMouseButton)
1354     Иначе
1356       Вызывает MultiIndirectClickDragBehavior->DisableButton(EKeys::MiddleMouseButton)
1361 Записывает в bScreenSpaceIndirectOrthographicManipulation значение InParameters.bScreenSpaceIndirectOrthographicManipulation
1363 Записывает в DefaultRotateMode значение InParameters.RotateMode
1366 Объявляет — constexpr float LineThicknessMultiplier = 1.0f;
1367 Объявляет — constexpr float TranslateAxisLength = 70.0f;
1368 Объявляет — constexpr float ScaleAxisLength = 70.0f;
1369 Объявляет — constexpr float RotateAxisRadius = 70.0f;
1372 Записывает в Style.AxisSizeMultiplier значение FMath::Max(0.01f, InParameters.AxisSizeMultiplier)
1373 Записывает в Style.LineThicknessMultiplier значение FMath::Max(0.01f, LineThicknessMultiplier)
1374 Записывает в Style.TranslateAxisLength значение FMath::Max(1.0f, TranslateAxisLength)
1375 Записывает в Style.RotateArcballSphereRadius значение FMath::Max(1.0f, RotateAxisRadius)
1376 Записывает в Style.RotateAxisRadius значение Style.RotateArcballSphereRadius
1377 Записывает в Style.RotateCircleRadius значение Style.RotateArcballSphereRadius
1378 Записывает в Style.ScaleAxisLength значение FMath::Max(1.0f, ScaleAxisLength)
1380 Вызывает UpdateElements()
```

<a id="sym-1033696"></a>

## UTransformGizmo::MakeTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1383 · function

```
UGizmoElementArrow * UTransformGizmo::MakeTranslateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & InAxisDir,const FVector & InSideDir,UMaterialInterface * InMaterial)
```

AST · строки 1383–1406

```
1385 Объявляет — UGizmoElementArrow* ArrowElement = NewObject<UGizmoElementArrow>();
1386 Вызывает ArrowElement->SetPartIdentifier(static_cast<uint32>(InPartId))
1387 Вызывает ArrowElement->SetHeadType(EGizmoElementArrowHeadType::Cone)
1388 Вызывает ArrowElement->SetEndCaps(true)
1389 Вызывает ArrowElement->SetNumSides(32)
1390 Вызывает ArrowElement->SetMaterial(InMaterial)
1391 Вызывает ArrowElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
1392 Вызывает ArrowElement->SetViewDependentAxis(InAxisDir)
1394 Объявляет — FVector AxisDir = InAxisDir;
1395 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
1397   Если (InPartId == ETransformGizmoPartIdentifier::TranslateYAxis)
1399     Записывает в AxisDir значение -AxisDir
1403 Вызывает UpdateTranslateAxis(ArrowElement, AxisDir, InSideDir)
1405 Возвращает ArrowElement
```

<a id="sym-1033697"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1408 · function

```
void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement)
```

AST · строки 1408–1416

```
1410 Если (!InElement)
1412   Завершает вызов без значения
1415 Вызывает UpdateTranslateAxis(InElement, InElement->GetDirection(), InElement->GetSideDirection())
```

<a id="sym-1033698"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1418 · function

```
void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement,const EAxis::Type InAxis)
```

AST · строки 1418–1428

```
1420 Если (!InElement)
1422   Завершает вызов без значения
1425 Объявляет — using namespace UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals;
1427 Вызывает UpdateTranslateAxis(InElement, GetAxisVector(InAxis), GetAxisSideVector(InAxis))
```

<a id="sym-1033699"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1430 · function

```
void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement,const FVector & InAxisDir,const FVector & InSideDir)
```

AST · строки 1430–1446

```
1432 Если (!InElement)
1434   Завершает вызов без значения
1437 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1439 Вызывает InElement->SetBase(InAxisDir * Style.AxisLengthOffset * Style.AxisSizeMultiplier)
1440 Вызывает InElement->SetDirection(InAxisDir)
1441 Вызывает InElement->SetSideDirection(InSideDir)
1442 Вызывает InElement->SetBodyLength(Style.TranslateAxisLength * Style.AxisSizeMultiplier * SizeCoeff)
1443 Вызывает InElement->SetBodyRadius(Style.AxisRadius)
1444 Вызывает InElement->SetHeadLength(Style.TranslateAxisConeHeight * SizeCoeff)
1445 Вызывает InElement->SetHeadRadius(Style.TranslateAxisConeRadius * SizeCoeff)
```

<a id="sym-1033700"></a>

## UTransformGizmo::MakeScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1448 · function

```
UGizmoElementArrow * UTransformGizmo::MakeScaleAxis(ETransformGizmoPartIdentifier InPartId,const FVector & InAxisDir,const FVector & InSideDir,UMaterialInterface * InMaterial)
```

AST · строки 1448–1470

```
1450 Объявляет — UGizmoElementArrow* ArrowElement = NewObject<UGizmoElementArrow>();
1451 Вызывает ArrowElement->SetPartIdentifier(static_cast<uint32>(InPartId))
1452 Вызывает ArrowElement->SetHeadType(EGizmoElementArrowHeadType::Cube)
1453 Вызывает ArrowElement->SetNumSides(32)
1454 Вызывает ArrowElement->SetMaterial(InMaterial)
1455 Вызывает ArrowElement->SetViewDependentType(EGizmoElementViewDependentType::Axis)
1456 Вызывает ArrowElement->SetViewDependentAxis(InAxisDir)
1458 Объявляет — FVector AxisDir = InAxisDir;
1459 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
1461   Если (InPartId == ETransformGizmoPartIdentifier::ScaleYAxis)
1463     Записывает в AxisDir значение -AxisDir
1467 Вызывает UpdateScaleAxis(ArrowElement, AxisDir, InSideDir)
1469 Возвращает ArrowElement
```

<a id="sym-1033701"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1472 · function

```
void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement)
```

AST · строки 1472–1480

```
1474 Если (!InElement)
1476   Завершает вызов без значения
1479 Вызывает UpdateScaleAxis(InElement, InElement->GetDirection(), InElement->GetSideDirection())
```

<a id="sym-1033702"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1482 · function

```
void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement,const EAxis::Type InAxis)
```

AST · строки 1482–1492

```
1484 Если (!InElement)
1486   Завершает вызов без значения
1489 Объявляет — using namespace UE::EditorInteractiveToolsFramework::Private::TransformGizmoLocals;
1491 Вызывает UpdateScaleAxis(InElement, GetAxisVector(InAxis), GetAxisSideVector(InAxis))
```

<a id="sym-1033703"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1494 · function

```
void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement,const FVector & InAxisDir,const FVector & InSideDir)
```

AST · строки 1494–1509

```
1496 Если (!InElement)
1498   Завершает вызов без значения
1501 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1503 Вызывает InElement->SetBase(InAxisDir * Style.AxisLengthOffset * Style.AxisSizeMultiplier)
1504 Вызывает InElement->SetDirection(InAxisDir)
1505 Вызывает InElement->SetSideDirection(InSideDir)
1506 Вызывает InElement->SetBodyLength(Style.ScaleAxisLength * Style.AxisSizeMultiplier * SizeCoeff)
1507 Вызывает InElement->SetBodyRadius(Style.AxisRadius)
1508 Вызывает InElement->SetHeadLength(Style.ScaleAxisCubeDim * SizeCoeff)
```

<a id="sym-1033704"></a>

## UTransformGizmo::UpdateAllScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1511 · function

```
void UTransformGizmo::UpdateAllScaleAxis()
```

AST · строки 1511–1527

```
1513 Если (ScaleXAxisElement)
1515   Вызывает UpdateScaleAxis(ScaleXAxisElement, EAxis::X)
1518 Если (ScaleYAxisElement)
1520   Вызывает UpdateScaleAxis(ScaleYAxisElement, EAxis::Y)
1523 Если (ScaleZAxisElement)
1525   Вызывает UpdateScaleAxis(ScaleZAxisElement, EAxis::Z)
```

<a id="sym-1033705"></a>

## UTransformGizmo::MakeUniformScaleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1529 · function

```
UGizmoElementBox * UTransformGizmo::MakeUniformScaleHandle()
```

AST · строки 1529–1540

```
1531 Объявляет — UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>();
1532 Вызывает BoxElement->SetPartIdentifier(static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleUniform))
1533 Вызывает BoxElement->SetCenter(FVector::ZeroVector)
1534 Вызывает BoxElement->SetUpDirection(FVector::UpVector)
1535 Вызывает BoxElement->SetSideDirection(FVector::RightVector)
1536 Вызывает BoxElement->SetMaterial(GreyMaterial)
1537 Вызывает UpdateUniformScaleHandle(BoxElement)
1539 Возвращает BoxElement
```

<a id="sym-1033706"></a>

## UTransformGizmo::UpdateUniformScaleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1542 · function

```
void UTransformGizmo::UpdateUniformScaleHandle(UGizmoElementBox * InElement)
```

AST · строки 1542–1552

```
1544 Если (!InElement)
1546   Завершает вызов без значения
1549 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1551 Вызывает InElement->SetDimensions(FVector( Style.ScaleAxisCubeDim, Style.ScaleAxisCubeDim, Style.ScaleAxisCubeDim) * SizeCoeff)
```

<a id="sym-1033707"></a>

## UTransformGizmo::MakePlanarHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1554 · function

```
UGizmoElementBox * UTransformGizmo::MakePlanarHandle(ETransformGizmoPartIdentifier InPartId,const FVector & InUpDirection,const FVector & InSideDirection,const FVector & InPlaneNormal,UMaterialInterface * InMaterial)
```

AST · строки 1554–1581

```
1557 Объявляет — FVector UpDirection = InUpDirection;
1558 Объявляет — FVector SideDirection = InSideDirection;
1559 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
1561   Если (InPartId == ETransformGizmoPartIdentifier::TranslateXYPlanar || InPartId == ETransformGizmoPartIdentifier::ScaleXYPlanar)
1563     Записывает в SideDirection значение -SideDirection
1565   Если (InPartId == ETransformGizmoPartIdentifier::TranslateYZPlanar || InPartId == ETransformGizmoPartIdentifier::ScaleYZPlanar)
1567     Записывает в UpDirection значение -UpDirection
1571 Объявляет — UGizmoElementBox* BoxElement = NewObject<UGizmoElementBox>();
1572 Вызывает BoxElement->SetPartIdentifier(static_cast<uint32>(InPartId))
1573 Вызывает BoxElement->SetUpDirection(UpDirection)
1574 Вызывает BoxElement->SetSideDirection(SideDirection)
1575 Вызывает BoxElement->SetMaterial(InMaterial)
1576 Вызывает BoxElement->SetViewDependentType(EGizmoElementViewDependentType::Plane)
1577 Вызывает BoxElement->SetViewDependentAxis(InPlaneNormal)
1578 Вызывает UpdatePlanarHandle(BoxElement, UpDirection, SideDirection)
1580 Возвращает BoxElement
```

<a id="sym-1033708"></a>

## UTransformGizmo::UpdatePlanarHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1583 · function

```
void UTransformGizmo::UpdatePlanarHandle(UGizmoElementBox * InElement,const FVector & InUpDirection,const FVector & InSideDirection)
```

AST · строки 1583–1596

```
1585 Если (!InElement)
1587   Завершает вызов без значения
1590 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1592 Объявляет — FVector PlanarHandleCenter = (InUpDirection + InSideDirection) * ((Style.TranslateAxisLength * Style.AxisSizeMultiplier) + Style.PlanarHandleOffset) * SizeCoeff;
1594 Вызывает InElement->SetCenter(PlanarHandleCenter)
1595 Вызывает InElement->SetDimensions(FVector(Style.PlanarHandleThickness, Style.PlanarHandleSize, Style.PlanarHandleSize) * SizeCoeff)
```

<a id="sym-1033709"></a>

## UTransformGizmo::MakeTranslateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1598 · function

```
UGizmoElementRectangle * UTransformGizmo::MakeTranslateScreenSpaceHandle()
```

AST · строки 1598–1619

```
1600 Объявляет — UGizmoElementRectangle* RectangleElement = NewObject<UGizmoElementRectangle>();
1601 Вызывает RectangleElement->SetPartIdentifier(static_cast<uint32>(ETransformGizmoPartIdentifier::TranslateScreenSpace))
1602 Вызывает RectangleElement->SetUpDirection(FVector::UpVector)
1603 Вызывает RectangleElement->SetSideDirection(FVector::RightVector)
1604 Вызывает RectangleElement->SetCenter(FVector::ZeroVector)
1605 Вызывает RectangleElement->SetViewAlignType(EGizmoElementViewAlignType::PointScreen)
1606 Вызывает RectangleElement->SetViewAlignAxis(FVector::UpVector)
1607 Вызывает RectangleElement->SetViewAlignNormal(-FVector::ForwardVector)
1608 Вызывает RectangleElement->SetMaterial(TransparentVertexColorMaterial)
1609 Вызывает RectangleElement->SetLineColor(Style.ScreenSpaceColor)
1610 Вызывает RectangleElement->SetHitMesh(true)
1611 Вызывает RectangleElement->SetDrawMesh(false)
1612 Вызывает RectangleElement->SetDrawLine(true)
1613 Вызывает RectangleElement->SetLineThickness(Style.AxisRadius * 2.0f)
1614 Вызывает RectangleElement->SetHoverLineThicknessMultiplier(1.5f)
1615 Вызывает RectangleElement->SetInteractLineThicknessMultiplier(1.5f)
1616 Вызывает UpdateTranslateScreenSpaceHandle(RectangleElement)
1618 Возвращает RectangleElement
```

<a id="sym-1033710"></a>

## UTransformGizmo::UpdateTranslateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1621 · function

```
void UTransformGizmo::UpdateTranslateScreenSpaceHandle(UGizmoElementRectangle * InElement)
```

AST · строки 1621–1632

```
1623 Если (!InElement)
1625   Завершает вызов без значения
1628 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1630 Вызывает InElement->SetHeight(Style.TranslateScreenSpaceHandleSize * SizeCoeff)
1631 Вызывает InElement->SetWidth(Style.TranslateScreenSpaceHandleSize * SizeCoeff)
```

<a id="sym-1033711"></a>

## UTransformGizmo::MakeDefaultRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1634 · function

```
UGizmoElementTorus * UTransformGizmo::MakeDefaultRotateAxis(const ETransformGizmoPartIdentifier InPartId)
```

AST · строки 1634–1656

```
1636 Выбор ветви — switch (InPartId)
1638   Ветка ETransformGizmoPartIdentifier::RotateXAxis
1639   Ветка ETransformGizmoPartIdentifier::RotateXGimbal
1640     Возвращает MakeRotateAxis(InPartId, FVector::YAxisVector, FVector::ZAxisVector, AxisMaterialX, CurrentAxisMaterial)
1642   Ветка ETransformGizmoPartIdentifier::RotateYAxis
1643   Ветка ETransformGizmoPartIdentifier::RotateYGimbal
1644     Возвращает MakeRotateAxis(InPartId, FVector::ZAxisVector, FVector::XAxisVector, AxisMaterialY, CurrentAxisMaterial)
1646   Ветка ETransformGizmoPartIdentifier::RotateZAxis
1647   Ветка ETransformGizmoPartIdentifier::RotateZGimbal
1648     Возвращает MakeRotateAxis(InPartId, FVector::XAxisVector, FVector::YAxisVector, AxisMaterialZ, CurrentAxisMaterial)
1650   Ветка default
1651     Выходит из ближайшего цикла или switch — break;
1654 Вызывает ensure(false)
1655 Возвращает nullptr
```

<a id="sym-1033712"></a>

## UTransformGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1658 · function

```
UGizmoElementTorus * UTransformGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial,UMaterialInterface * InCurrentMaterial)
```

AST · строки 1658–1681

```
1661 Объявляет — UGizmoElementTorus* RotateAxisElement = NewObject<UGizmoElementTorus>();
1662 Вызывает RotateAxisElement->SetPartIdentifier(static_cast<uint32>(InPartId))
1663 Вызывает RotateAxisElement->SetCenter(FVector::ZeroVector)
1664 Вызывает RotateAxisElement->SetNumSegments(Style.RotateAxisNumSegments)
1665 Вызывает RotateAxisElement->SetNumInnerSlices(Style.RotateAxisInnerSlices)
1666 Вызывает RotateAxisElement->SetAxisBitangent(TorusAxis0)
1667 Вызывает RotateAxisElement->SetAxisTangent(TorusAxis1)
1668 Объявляет — const FVector TorusNormal = RotateAxisElement->GetAxisTangent() ^ RotateAxisElement->GetAxisBitangent();
1669 Вызывает RotateAxisElement->SetPartialType(EGizmoElementPartialType::PartialViewDependent)
1670 Вызывает RotateAxisElement->SetPartialStartAngle(0.0f)
1671 Вызывает RotateAxisElement->SetPartialEndAngle(UE_PI)
1672 Вызывает RotateAxisElement->SetViewDependentAxis(TorusNormal)
1673 Вызывает RotateAxisElement->SetViewAlignType(EGizmoElementViewAlignType::Axial)
1674 Вызывает RotateAxisElement->SetViewAlignAxialAngleTol(static_cast<float>(UE_DOUBLE_SMALL_NUMBER))
1675 Вызывает RotateAxisElement->SetViewAlignAxis(TorusNormal)
1676 Вызывает RotateAxisElement->SetViewAlignNormal(TorusAxis1)
1677 Вызывает RotateAxisElement->SetMaterial(InMaterial)
1678 Вызывает UpdateRotateAxis(RotateAxisElement)
1680 Возвращает RotateAxisElement
```

<a id="sym-1033713"></a>

## UTransformGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1683 · function

```
void UTransformGizmo::UpdateRotateAxis(UGizmoElementTorus * InElement)
```

AST · строки 1683–1694

```
1685 Если (!InElement)
1687   Завершает вызов без значения
1690 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1692 Вызывает InElement->SetRadius(((Style.RotateAxisRadius * Style.AxisSizeMultiplier) + Style.RotateAxisOuterRadiusOffset) * SizeCoeff)
1693 Вызывает InElement->SetInnerRadius((Style.RotateAxisInnerRadius * Style.LineThicknessMultiplier) * SizeCoeff)
```

<a id="sym-1033714"></a>

## UTransformGizmo::MakeArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1696 · function

```
UGizmoElementCircle * UTransformGizmo::MakeArcballCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor)
```

AST · строки 1696–1707

```
1698 Объявляет — const FLinearColor RotateArcballCircleLineColor = 0.25f * Style.RotateArcballCircleColor.CopyWithNewOpacity(1.0f);
1700 Объявляет — UGizmoElementCircle* CircleElement = MakeRotateCircleHandle(ETransformGizmoPartIdentifier::RotateArcball, Style.RotateArcballSphereRadius, Style.RotateArcballCircleColor, EGizmoElementDrawType::FillAndLine, RotateArcballCircleLineColor);
1704 Вызывает CircleElement->SetLineColor(FLinearColor::Transparent)
1706 Возвращает CircleElement
```

<a id="sym-1033715"></a>

## UTransformGizmo::MakeRotateCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1709 · function

```
UGizmoElementCircle * UTransformGizmo::MakeRotateCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor,const EGizmoElementDrawType InDrawType,const TOptional<FLinearColor> & InLineColorOverride)
```

AST · строки 1709–1762

```
1712 Объявляет — UGizmoElementCircle* CircleElement = NewObject<UGizmoElementCircle>();
1713 Вызывает CircleElement->SetPartIdentifier(static_cast<uint32>(InPartId))
1714 Вызывает CircleElement->SetCenter(FVector::ZeroVector)
1715 Вызывает CircleElement->SetAxisBitangent(FVector::UpVector)
1716 Вызывает CircleElement->SetAxisTangent(-FVector::RightVector)
1717 Вызывает CircleElement->SetLineColor(InColor)
1718 Вызывает CircleElement->SetViewAlignType(EGizmoElementViewAlignType::PointOnly)
1719 Вызывает CircleElement->SetViewAlignNormal(-FVector::ForwardVector)
1722 Вызывает CircleElement->SetDrawMesh(false)
1723 Вызывает CircleElement->SetHitMesh(false)
1724 Вызывает CircleElement->SetDrawLine(false)
1725 Вызывает CircleElement->SetHitLine(false)
1727 Если (EnumHasAnyFlags(InDrawType, EGizmoElementDrawType::Fill))
1729   Вызывает CircleElement->SetDrawMesh(true)
1730   Вызывает CircleElement->SetHitMesh(true)
1732   Вызывает CircleElement->SetVertexColor(FLinearColor::Transparent)
1733   Вызывает CircleElement->SetMaterial(TransparentVertexColorMaterial)
1735   Объявляет — const FLinearColor LightColor(InColor.R, InColor.G, InColor.B, 0.15f);
1737   Вызывает CircleElement->SetHoverVertexColor(LightColor)
1738   Вызывает CircleElement->SetHoverMaterial(TransparentVertexColorMaterial)
1740   Вызывает CircleElement->SetInteractVertexColor(LightColor)
1741   Вызывает CircleElement->SetInteractMaterial(TransparentVertexColorMaterial)
1744 Если (EnumHasAnyFlags(InDrawType, EGizmoElementDrawType::Line))
1746   Вызывает CircleElement->SetDrawLine(true)
1747   Вызывает CircleElement->SetHitLine(true)
1749   Если (InLineColorOverride.IsSet())
1751     Объявляет — const FLinearColor LineColor = InLineColorOverride.GetValue();
1753     Вызывает CircleElement->SetLineColor(LineColor)
1754     Вызывает CircleElement->SetHoverLineColor(LineColor)
1755     Вызывает CircleElement->SetInteractLineColor(LineColor)
1759 Вызывает UpdateRotateCircleHandle(CircleElement, InRadius)
1761 Возвращает CircleElement
```

<a id="sym-1033716"></a>

## UTransformGizmo::UpdateRotateCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1764 · function

```
void UTransformGizmo::UpdateRotateCircleHandle(UGizmoElementCircle * InElement,float InRadius)
```

AST · строки 1764–1775

```
1766 Если (!InElement)
1768   Завершает вызов без значения
1771 Объявляет — const float SizeCoeff = GetSizeCoefficient();
1773 Вызывает InElement->SetRadius((InRadius * Style.AxisSizeMultiplier) * SizeCoeff)
1774 Вызывает InElement->SetLineThickness(Style.LineThicknessMultiplier)
```

<a id="sym-1033717"></a>

## UTransformGizmo::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1777 · function

```
void UTransformGizmo::UpdateElements()
```

AST · строки 1777–1809

```
1779 Объявляет — const FVector XAxis = FVector::XAxisVector;
1780 Объявляет — const FVector YAxis = FVector::YAxisVector;
1781 Объявляет — const FVector ZAxis = FVector::ZAxisVector;
1783 Вызывает UpdateTranslateAxis(TranslateXAxisElement)
1784 Вызывает UpdateTranslateAxis(TranslateYAxisElement)
1785 Вызывает UpdateTranslateAxis(TranslateZAxisElement)
1787 Вызывает UpdatePlanarHandle(TranslatePlanarXYElement, XAxis, YAxis)
1788 Вызывает UpdatePlanarHandle(TranslatePlanarYZElement, YAxis, ZAxis)
1789 Вызывает UpdatePlanarHandle(TranslatePlanarXZElement, XAxis, ZAxis)
1791 Вызывает UpdateTranslateScreenSpaceHandle(TranslateScreenSpaceElement)
1793 Вызывает UpdateScaleAxis(ScaleXAxisElement)
1794 Вызывает UpdateScaleAxis(ScaleYAxisElement)
1795 Вызывает UpdateScaleAxis(ScaleZAxisElement)
1797 Вызывает UpdatePlanarHandle(ScalePlanarXYElement, XAxis, YAxis)
1798 Вызывает UpdatePlanarHandle(ScalePlanarYZElement, YAxis, ZAxis)
1799 Вызывает UpdatePlanarHandle(ScalePlanarXZElement, XAxis, ZAxis)
1801 Вызывает UpdateUniformScaleHandle(ScaleUniformElement)
1803 Вызывает UpdateRotateAxis(RotateXAxisElement)
1804 Вызывает UpdateRotateAxis(RotateYAxisElement)
1805 Вызывает UpdateRotateAxis(RotateZAxisElement)
1807 Вызывает UpdateRotateCircleHandle(RotateArcballElement, Style.RotateArcballSphereRadius)
1808 Вызывает UpdateRotateCircleHandle(RotateScreenSpaceElement, Style.RotateCircleRadius + Style.RotateScreenSpaceRadiusOffset)
```

<a id="sym-1033718"></a>

## UTransformGizmo::ClearActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1811 · function

```
void UTransformGizmo::ClearActiveTarget()
```

AST · строки 1811–1823

```
1813 Записывает в StateTarget значение nullptr
1815 Если (ActiveTarget)
1817   Вызывает OnAboutToClearActiveTarget.Broadcast(this, ActiveTarget)
1819   Вызывает ActiveTarget->OnBeginTransformEdit.RemoveAll(this)
1820   Вызывает ActiveTarget->OnEndTransformEdit.RemoveAll(this)
1821   Записывает в ActiveTarget значение nullptr
```

<a id="sym-1033719"></a>

## UTransformGizmo::PositionSnapFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1826 · function

```
bool UTransformGizmo::PositionSnapFunction(const FVector & WorldPosition,FVector & SnappedPositionOut) const
```

AST · строки 1826–1858

```
1828 Записывает в SnappedPositionOut значение WorldPosition
1829 Ветка препроцессора — #if 0
1831   Если (bSnapToWorldGrid == false)
1833     Возвращает false
1837   Если (GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem() != EToolContextCoordinateSystem::World)
1839     Возвращает false
1842   Объявляет — FSceneSnapQueryRequest Request;
1843   Записывает в Request.RequestType значение ESceneSnapQueryType::Position
1844   Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
1845   Записывает в Request.Position значение WorldPosition
1846   Если ( bGridSizeIsExplicit )
1848     Записывает в Request.GridSize значение ExplicitGridSize
1850   Объявляет — TArray<FSceneSnapQueryResult> Results;
1851   Если (GetGizmoManager()->GetContextQueriesAPI()->ExecuteSceneSnapQuery(Request, Results))
1853     Записывает в SnappedPositionOut значение Results[0].Position
1854     Возвращает true
1855   Операция — ;
1857 Возвращает false
```

<a id="sym-1033720"></a>

## UTransformGizmo::RotationSnapFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1861 · function

```
FQuat UTransformGizmo::RotationSnapFunction(const FQuat & DeltaRotation) const
```

AST · строки 1861–1884

```
1863 Объявляет — FQuat SnappedDeltaRotation = DeltaRotation;
1864 Ветка препроцессора — #if 0
1866   Если (bSnapToWorldRotGrid)
1868     Объявляет — FSceneSnapQueryRequest Request;
1869     Записывает в Request.RequestType значение ESceneSnapQueryType::Rotation
1870     Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
1871     Записывает в Request.DeltaRotation значение DeltaRotation
1872     Если ( bRotationGridSizeIsExplicit )
1874       Записывает в Request.RotGridSize значение ExplicitRotationGridSize
1876     Объявляет — TArray<FSceneSnapQueryResult> Results;
1877     Если (GetGizmoManager()->GetContextQueriesAPI()->ExecuteSceneSnapQuery(Request, Results))
1879       Записывает в SnappedDeltaRotation значение Results[0].DeltaRotation
1880     Операция — ;
1883 Возвращает SnappedDeltaRotation
```

<a id="sym-1033721"></a>

## UTransformGizmo::GetWorldAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1886 · function

```
FVector UTransformGizmo::GetWorldAxis(const FVector & InAxis) const
```

AST · строки 1886–1903

```
1888 Объявляет — auto GetCoordinateSystem = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoCoordSystemSpace(); } return GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem(); };
1897 Если (GetCoordinateSystem() == EToolContextCoordinateSystem::Local)
1899   Возвращает CurrentTransform.TransformVectorNoScale(InAxis)
1902 Возвращает InAxis
```

<a id="sym-1033722"></a>

## UTransformGizmo::GetWorldAxis::__anon8c600a571a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1889 · function

```
UTransformGizmo::GetWorldAxis::__anon8c600a571a02()
```

Лямбда AST · строки 1889–1895

```
1888 Захват лямбды — [&]
1890 Если (TransformGizmoSource)
1892   Возвращает TransformGizmoSource->GetGizmoCoordSystemSpace()
1894 Возвращает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem()
```

<a id="sym-1033723"></a>

## UTransformGizmo::GetGimbalRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1905 · function

```
FVector UTransformGizmo::GetGimbalRotationAxis(const int32 InAxis) const
```

AST · строки 1905–1908

```
1907 Возвращает UE::GizmoRotationUtil::GetRotationAxis(CurrentTransform, GetRotationContext(), InAxis)
```

<a id="sym-1033724"></a>

## UTransformGizmo::SetupOnClickFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1910 · function

```
void UTransformGizmo::SetupOnClickFunctions()
```

AST · строки 1910–1985

```
1912 Объявляет — int NumParts = static_cast<int>(ETransformGizmoPartIdentifier::Max);
1913 Вызывает OnClickPressFunctions.SetNum(NumParts)
1914 Вызывает OnClickDragFunctions.SetNum(NumParts)
1915 Вызывает OnClickReleaseFunctions.SetNum(NumParts)
1917 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение &UTransformGizmo::OnClickPressTranslateXAxis
1918 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение &UTransformGizmo::OnClickPressTranslateYAxis
1919 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение &UTransformGizmo::OnClickPressTranslateZAxis
1920 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение &UTransformGizmo::OnClickPressTranslateXYPlanar
1921 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение &UTransformGizmo::OnClickPressTranslateYZPlanar
1922 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение &UTransformGizmo::OnClickPressTranslateXZPlanar
1923 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение &UTransformGizmo::OnClickPressScreenSpaceTranslate
1924 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение &UTransformGizmo::OnClickPressScaleXAxis
1925 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение &UTransformGizmo::OnClickPressScaleYAxis
1926 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение &UTransformGizmo::OnClickPressScaleZAxis
1927 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение &UTransformGizmo::OnClickPressScaleXYPlanar
1928 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение &UTransformGizmo::OnClickPressScaleYZPlanar
1929 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение &UTransformGizmo::OnClickPressScaleXZPlanar
1930 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение &UTransformGizmo::OnClickPressScaleXYZ
1931 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение &UTransformGizmo::OnClickPressRotateXAxis
1932 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение &UTransformGizmo::OnClickPressRotateYAxis
1933 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение &UTransformGizmo::OnClickPressRotateZAxis
1934 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение &UTransformGizmo::OnClickPressScreenSpaceRotate
1935 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение &UTransformGizmo::OnClickPressArcBallRotate
1936 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение &UTransformGizmo::OnClickPressGimbalRotateAxis
1937 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение &UTransformGizmo::OnClickPressGimbalRotateAxis
1938 Записывает в OnClickPressFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение &UTransformGizmo::OnClickPressGimbalRotateAxis
1940 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение &UTransformGizmo::OnClickDragTranslateAxis
1941 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение &UTransformGizmo::OnClickDragTranslateAxis
1942 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение &UTransformGizmo::OnClickDragTranslateAxis
1943 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение &UTransformGizmo::OnClickDragTranslatePlanar
1944 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение &UTransformGizmo::OnClickDragTranslatePlanar
1945 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение &UTransformGizmo::OnClickDragTranslatePlanar
1946 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение &UTransformGizmo::OnClickDragScreenSpaceTranslate
1947 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение &UTransformGizmo::OnClickDragScaleAxis
1948 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение &UTransformGizmo::OnClickDragScaleAxis
1949 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение &UTransformGizmo::OnClickDragScaleAxis
1950 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение &UTransformGizmo::OnClickDragScalePlanar
1951 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение &UTransformGizmo::OnClickDragScalePlanar
1952 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение &UTransformGizmo::OnClickDragScalePlanar
1953 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение &UTransformGizmo::OnClickDragScaleXYZ
1954 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение &UTransformGizmo::OnClickDragRotateAxis
1955 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение &UTransformGizmo::OnClickDragRotateAxis
1956 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение &UTransformGizmo::OnClickDragRotateAxis
1957 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение &UTransformGizmo::OnClickDragScreenSpaceRotate
1958 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение &UTransformGizmo::OnClickDragArcBallRotate
1959 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение &UTransformGizmo::OnClickDragGimbalRotateAxis
1960 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение &UTransformGizmo::OnClickDragGimbalRotateAxis
1961 Записывает в OnClickDragFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение &UTransformGizmo::OnClickDragGimbalRotateAxis
1963 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXAxis)] значение &UTransformGizmo::OnClickReleaseTranslateAxis
1964 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYAxis)] значение &UTransformGizmo::OnClickReleaseTranslateAxis
1965 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateZAxis)] значение &UTransformGizmo::OnClickReleaseTranslateAxis
1966 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXYPlanar)] значение &UTransformGizmo::OnClickReleaseTranslatePlanar
1967 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateYZPlanar)] значение &UTransformGizmo::OnClickReleaseTranslatePlanar
1968 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateXZPlanar)] значение &UTransformGizmo::OnClickReleaseTranslatePlanar
1969 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::TranslateScreenSpace)] значение &UTransformGizmo::OnClickReleaseScreenSpaceTranslate
1970 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXAxis)] значение &UTransformGizmo::OnClickReleaseScaleAxis
1971 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYAxis)] значение &UTransformGizmo::OnClickReleaseScaleAxis
1972 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleZAxis)] значение &UTransformGizmo::OnClickReleaseScaleAxis
1973 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXYPlanar)] значение &UTransformGizmo::OnClickReleaseScalePlanar
1974 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleYZPlanar)] значение &UTransformGizmo::OnClickReleaseScalePlanar
1975 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleXZPlanar)] значение &UTransformGizmo::OnClickReleaseScalePlanar
1976 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::ScaleUniform)] значение &UTransformGizmo::OnClickReleaseScaleXYZ
1977 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXAxis)] значение &UTransformGizmo::OnClickReleaseRotateAxis
1978 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYAxis)] значение &UTransformGizmo::OnClickReleaseRotateAxis
1979 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZAxis)] значение &UTransformGizmo::OnClickReleaseRotateAxis
1980 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateScreenSpace)] значение &UTransformGizmo::OnClickReleaseScreenSpaceRotate
1981 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateArcball)] значение &UTransformGizmo::OnClickReleaseArcBallRotate
1982 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateXGimbal)] значение &UTransformGizmo::OnClickReleaseRotateAxis
1983 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateYGimbal)] значение &UTransformGizmo::OnClickReleaseRotateAxis
1984 Записывает в OnClickReleaseFunctions[static_cast<int>(ETransformGizmoPartIdentifier::RotateZGimbal)] значение &UTransformGizmo::OnClickReleaseRotateAxis
```

<a id="sym-1033725"></a>

## UTransformGizmo::GetNearestRayParamToInteractionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1988 · function

```
float UTransformGizmo::GetNearestRayParamToInteractionAxis(const FInputDeviceRay & InRay)
```

AST · строки 1988–1996

```
1990 Объявляет — float RayNearestParam, AxisNearestParam;
1991 Объявляет — FVector RayNearestPt, AxisNearestPoint;
1992 Вызывает GizmoMath::NearestPointOnLineToRay(InteractionAxisOrigin, InteractionAxisDirection, InRay.WorldRay.Origin, InRay.WorldRay.Direction, AxisNearestPoint, AxisNearestParam, RayNearestPt, RayNearestParam)
1995 Возвращает AxisNearestParam
```

<a id="sym-1033726"></a>

## UTransformGizmo::GetRayParamIntersectionWithInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 1998 · function

```
bool UTransformGizmo::GetRayParamIntersectionWithInteractionPlane(const FInputDeviceRay & InRay,FVector::FReal & OutHitParam)
```

AST · строки 1998–2014

```
2001 Если (FMath::IsNearlyZero(FVector::DotProduct(InteractionPlanarNormal, InRay.WorldRay.Direction)))
2003   Возвращает false
2006 Объявляет — FPlane Plane(InteractionPlanarOrigin, InteractionPlanarNormal);
2007 Записывает в OutHitParam значение FMath::RayPlaneIntersectionParam(InRay.WorldRay.Origin, InRay.WorldRay.Direction, Plane)
2008 Если (OutHitParam < 0)
2010   Возвращает false
2013 Возвращает true
```

<a id="sym-1033727"></a>

## UTransformGizmo::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2016 · function

```
void UTransformGizmo::UpdateHoverState(const bool bInHover,const ETransformGizmoPartIdentifier InHitPartId)
```

AST · строки 2016–2060

```
2018 Если (!ensure(HitTarget))
2020   Завершает вызов без значения
2023 Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(InHitPartId))
2025 Выбор ветви — switch (InHitPartId)
2027   Ветка ETransformGizmoPartIdentifier::ScaleXAxis
2028     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2029     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2030     Выходит из ближайшего цикла или switch — break;
2031   Ветка ETransformGizmoPartIdentifier::ScaleYAxis
2032     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2033     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2034     Выходит из ближайшего цикла или switch — break;
2035   Ветка ETransformGizmoPartIdentifier::ScaleZAxis
2036     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2037     Вызывает HitTarget->UpdateHoverState(!bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2038     Выходит из ближайшего цикла или switch — break;
2040   Ветка ETransformGizmoPartIdentifier::ScaleUniform
2041     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2042     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2043     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2044     Выходит из ближайшего цикла или switch — break;
2045   Ветка ETransformGizmoPartIdentifier::ScaleXYPlanar
2046     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2047     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2048     Выходит из ближайшего цикла или switch — break;
2049   Ветка ETransformGizmoPartIdentifier::ScaleYZPlanar
2050     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2051     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2052     Выходит из ближайшего цикла или switch — break;
2053   Ветка ETransformGizmoPartIdentifier::ScaleXZPlanar
2054     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2055     Вызывает HitTarget->UpdateHoverState(bInHover, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2056     Выходит из ближайшего цикла или switch — break;
2057   Ветка default
2058     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033728"></a>

## UTransformGizmo::ResetHoverStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2062 · function

```
void UTransformGizmo::ResetHoverStates(const EGizmoTransformMode InMode)
```

AST · строки 2062–2090

```
2064 Объявляет — ETransformGizmoPartIdentifier IdBegin = ETransformGizmoPartIdentifier::Default;
2065 Объявляет — ETransformGizmoPartIdentifier IdEnd = ETransformGizmoPartIdentifier::Max;
2067 Выбор ветви — switch (InMode)
2069   Ветка EGizmoTransformMode::Translate
2070     Записывает в IdBegin значение ETransformGizmoPartIdentifier::TranslateAll
2071     Записывает в IdEnd значение ETransformGizmoPartIdentifier::RotateAll
2072     Выходит из ближайшего цикла или switch — break;
2073   Ветка EGizmoTransformMode::Rotate
2074     Записывает в IdBegin значение ETransformGizmoPartIdentifier::RotateAll
2075     Записывает в IdEnd значение ETransformGizmoPartIdentifier::ScaleAll
2076     Выходит из ближайшего цикла или switch — break;
2077   Ветка EGizmoTransformMode::Scale
2078     Записывает в IdBegin значение ETransformGizmoPartIdentifier::ScaleAll
2079     Записывает в IdEnd значение ETransformGizmoPartIdentifier::Max
2080     Выходит из ближайшего цикла или switch — break;
2081   Ветка default
2082     Выходит из ближайшего цикла или switch — break;
2085 Объявляет — static constexpr bool bInHover = false;
2086 Цикл — for (uint32 Id = static_cast<uint32>(IdBegin); Id < static_cast<uint32>(IdEnd); ++Id)
2088   Вызывает UpdateHoverState(bInHover, static_cast<ETransformGizmoPartIdentifier>(Id))
```

<a id="sym-1033729"></a>

## UTransformGizmo::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2092 · function

```
void UTransformGizmo::UpdateInteractingState(const bool bInInteracting,const ETransformGizmoPartIdentifier InHitPartId,const bool bIdOnly)
```

AST · строки 2092–2139

```
2094 Если (!ensure(HitTarget))
2096   Завершает вызов без значения
2099 Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(InHitPartId))
2101 Если (!bIdOnly)
2103   Выбор ветви — switch (InHitPartId)
2105     Ветка ETransformGizmoPartIdentifier::RotateArcball
2107       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::RotateArcball))
2108       Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::RotateScreenSpace))
2109       Выходит из ближайшего цикла или switch — break;
2112     Ветка ETransformGizmoPartIdentifier::ScaleUniform
2114       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2115       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2116       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2117       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleUniform))
2118       Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXYPlanar))
2119       Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYZPlanar))
2120       Вызывает GizmoElementRoot->UpdatePartVisibleState(!bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXZPlanar))
2121       Выходит из ближайшего цикла или switch — break;
2123     Ветка ETransformGizmoPartIdentifier::ScaleXYPlanar
2124       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2125       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2126       Выходит из ближайшего цикла или switch — break;
2127     Ветка ETransformGizmoPartIdentifier::ScaleYZPlanar
2128       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleYAxis))
2129       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2130       Выходит из ближайшего цикла или switch — break;
2131     Ветка ETransformGizmoPartIdentifier::ScaleXZPlanar
2132       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleXAxis))
2133       Вызывает HitTarget->UpdateInteractingState(bInInteracting, static_cast<uint32>(ETransformGizmoPartIdentifier::ScaleZAxis))
2134       Выходит из ближайшего цикла или switch — break;
2135     Ветка default
2136       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033730"></a>

## UTransformGizmo::ResetInteractingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2141 · function

```
void UTransformGizmo::ResetInteractingStates(const EGizmoTransformMode InMode)
```

AST · строки 2141–2171

```
2143 Объявляет — ETransformGizmoPartIdentifier IdBegin = ETransformGizmoPartIdentifier::Default;
2144 Объявляет — ETransformGizmoPartIdentifier IdEnd = ETransformGizmoPartIdentifier::Max;
2145 Объявляет — bool bIdOnly = true;
2147 Выбор ветви — switch (InMode)
2149   Ветка EGizmoTransformMode::Translate
2150     Записывает в IdBegin значение ETransformGizmoPartIdentifier::TranslateAll
2151     Записывает в IdEnd значение ETransformGizmoPartIdentifier::RotateAll
2152     Выходит из ближайшего цикла или switch — break;
2153   Ветка EGizmoTransformMode::Rotate
2154     Записывает в IdBegin значение ETransformGizmoPartIdentifier::RotateAll
2155     Записывает в IdEnd значение ETransformGizmoPartIdentifier::ScaleAll
2156     Выходит из ближайшего цикла или switch — break;
2157   Ветка EGizmoTransformMode::Scale
2158     Записывает в IdBegin значение ETransformGizmoPartIdentifier::ScaleAll
2159     Записывает в IdEnd значение ETransformGizmoPartIdentifier::Max
2160     Записывает в bIdOnly значение false
2161     Выходит из ближайшего цикла или switch — break;
2162   Ветка default
2163     Выходит из ближайшего цикла или switch — break;
2166 Объявляет — static constexpr bool bInInteracting = false;
2167 Цикл — for (uint32 Id = static_cast<uint32>(IdBegin); Id < static_cast<uint32>(IdEnd); ++Id)
2169   Вызывает UpdateInteractingState(bInInteracting, static_cast<ETransformGizmoPartIdentifier>(Id), bIdOnly)
```

<a id="sym-1033731"></a>

## UTransformGizmo::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2173 · function

```
void UTransformGizmo::BeginTransformEditSequence()
```

AST · строки 2173–2197

```
2177 Записывает в DebugData.bIsEditing значение true
2178 Записывает в DebugData.TransformStart значение CurrentTransform
2181 Если (ensure(ActiveTarget))
2183   Если (ActiveTarget->bSetPivotMode)
2185     Вызывает ActiveTarget->BeginPivotEditSequence()
2187   Иначе
2189     Вызывает ActiveTarget->BeginTransformEditSequence()
2193 Если (ensure(StateTarget))
2195   Вызывает StateTarget->BeginUpdate()
```

<a id="sym-1033732"></a>

## UTransformGizmo::EndTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2199 · function

```
void UTransformGizmo::EndTransformEditSequence()
```

AST · строки 2199–2222

```
2203 Записывает в DebugData.bIsEditing значение false
2206 Если (ensure(StateTarget))
2208   Вызывает StateTarget->EndUpdate()
2211 Если (ensure(ActiveTarget))
2213   Если (ActiveTarget->bSetPivotMode)
2215     Вызывает ActiveTarget->EndPivotEditSequence()
2217   Иначе
2219     Вызывает ActiveTarget->EndTransformEditSequence()
```

<a id="sym-1033733"></a>

## UTransformGizmo::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2224 · function

```
void UTransformGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 2224–2250

```
2226 Вызывает PendingDragFunction.Reset()
2228 Вызывает check(OnClickPressFunctions.Num() == static_cast<int>(ETransformGizmoPartIdentifier::Max))
2230 Объявляет — const ETransformGizmoPartIdentifier ModeLastHitPart = GetCurrentModeLastHitPart();
2232 Если (OnClickPressFunctions[static_cast<int>(LastHitPart)])
2234   Вызывает OnClickPressFunctions[static_cast<int>(LastHitPart)](this, PressPos)
2237 Если (bInInteraction)
2239   Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
2241     Если (LastHitPart != ModeLastHitPart)
2243       Вызывает UpdateInteractingState(false, ModeLastHitPart, true)
2245     Вызывает UpdateInteractingState(true, LastHitPart)
2248   Вызывает BeginTransformEditSequence()
```

<a id="sym-1033734"></a>

## UTransformGizmo::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2252 · function

```
void UTransformGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 2252–2276

```
2254 Если (!bInInteraction)
2256   Завершает вызов без значения
2259 Объявляет — int HitPartIndex = static_cast<int>(LastHitPart);
2260 Вызывает check(HitPartIndex < OnClickDragFunctions.Num())
2262 Если (OnClickDragFunctions[HitPartIndex])
2264   Если (bDeferDrag)
2266     Записывает в PendingDragFunction значение [this, DragPos, HitPartIndex]() { OnClickDragFunctions[HitPartIndex](this, DragPos); }
2271   Иначе
2273     Вызывает OnClickDragFunctions[HitPartIndex](this, DragPos)
```

<a id="sym-1033735"></a>

## UTransformGizmo::OnClickDrag::__anon8c600a571b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2267 · function

```
UTransformGizmo::OnClickDrag::__anon8c600a571b02()
```

Лямбда AST · строки 2267–2269

```
2266 Захват лямбды — [this, DragPos, HitPartIndex]
2268 Вызывает OnClickDragFunctions[HitPartIndex](this, DragPos)
```

<a id="sym-1033736"></a>

## UTransformGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2278 · function

```
void UTransformGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 2278–2310

```
2280 Если (!bInInteraction)
2282   Завершает вызов без значения
2285 Объявляет — const int HitPartIndex = static_cast<int>(LastHitPart);
2286 Вызывает check(HitPartIndex < OnClickReleaseFunctions.Num())
2288 Если (OnClickReleaseFunctions[HitPartIndex])
2290   Вызывает OnClickReleaseFunctions[HitPartIndex](this, ReleasePos)
2293 Вызывает EndTransformEditSequence()
2295 Записывает в bInInteraction значение false
2297 Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
2299   Вызывает UpdateInteractingState(false, LastHitPart)
2300   Вызывает UpdateInteractingState(true, GetCurrentModeLastHitPart(), true)
2303 Вызывает PendingDragFunction.Reset()
2305 Если (OnPostInteractionDelegate.IsBound())
2307   Объявляет — FGizmoInteractionDescription Desc({.Ray=ReleasePos, .bIndirect=bIndirectManipulation});
2308   Вызывает OnPostInteractionDelegate.Broadcast(Desc)
```

<a id="sym-1033737"></a>

## UTransformGizmo::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2312 · function

```
void UTransformGizmo::OnTerminateDragSequence()
```

AST · строки 2312–2329

```
2314 Если (!bInInteraction)
2316   Завершает вызов без значения
2319 Если (StateTarget)
2321   Вызывает StateTarget->EndUpdate()
2323 Записывает в bInInteraction значение false
2325 Если (HitTarget && LastHitPart != ETransformGizmoPartIdentifier::Default)
2327   Вызывает HitTarget->UpdateInteractingState(false, static_cast<uint32>(LastHitPart))
```

<a id="sym-1033738"></a>

## UTransformGizmo::OnClickPressTranslateXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2331 · function

```
void UTransformGizmo::OnClickPressTranslateXAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2331–2337

```
2333 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
2334 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::XAxisVector)
2335 Вызывает SetInteractionAxisList(EAxisList::X)
2336 Вызывает OnClickPressAxis(PressPos)
```

<a id="sym-1033739"></a>

## UTransformGizmo::OnClickPressTranslateYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2339 · function

```
void UTransformGizmo::OnClickPressTranslateYAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2339–2345

```
2341 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
2342 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::YAxisVector)
2343 Вызывает SetInteractionAxisList(EAxisList::Y)
2344 Вызывает OnClickPressAxis(PressPos)
```

<a id="sym-1033740"></a>

## UTransformGizmo::OnClickPressTranslateZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2347 · function

```
void UTransformGizmo::OnClickPressTranslateZAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2347–2353

```
2349 Записывает в InteractionAxisOrigin значение CurrentTransform.GetLocation()
2350 Записывает в InteractionAxisDirection значение GetWorldAxis(FVector::ZAxisVector)
2351 Вызывает SetInteractionAxisList(EAxisList::Z)
2352 Вызывает OnClickPressAxis(PressPos)
```

<a id="sym-1033741"></a>

## UTransformGizmo::OnClickPressAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2355 · function

```
void UTransformGizmo::OnClickPressAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2355–2415

```
2357 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2358 Записывает в InteractionAxisStartParam значение GetNearestRayParamToInteractionAxis(PressPos)
2359 Записывает в InteractionAxisCurrParam значение InteractionAxisStartParam
2362 Если (bIndirectManipulation)
2364   Записывает в InteractionScreenCurrPos значение PressPos.ScreenPosition
2365   Записывает в StartRotation значение CurrentRotation = ActiveTarget->GetTransform().GetRotation()
2366   Записывает в bInInteraction значение true
2367   Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, LastHitPart)
2368   Завершает вызов без значения
2372 Объявляет — const FVector XAxis = GetWorldAxis(FVector::XAxisVector);
2373 Объявляет — const FVector YAxis = GetWorldAxis(FVector::YAxisVector);
2374 Объявляет — const FVector ZAxis = GetWorldAxis(FVector::ZAxisVector);
2376 Объявляет — const FVector ViewDirection = GizmoViewContext->GetViewDirection();
2377 Объявляет — const FVector::FReal XDot = FMath::Abs(FVector::DotProduct(ViewDirection, XAxis));
2378 Объявляет — const FVector::FReal YDot = FMath::Abs(FVector::DotProduct(ViewDirection, YAxis));
2379 Объявляет — const FVector::FReal ZDot = FMath::Abs(FVector::DotProduct(ViewDirection, ZAxis));
2381 Если (FVector::DotProduct(InteractionAxisDirection, XAxis) > 0.1)
2383   Записывает в InteractionPlanarNormal значение (YDot > ZDot) ? YAxis : ZAxis
2384   Записывает в NormalToRemove значение (YDot > ZDot) ? ZAxis : YAxis
2386 Иначе
2386   Если (FVector::DotProduct(InteractionAxisDirection, YAxis) > 0.1)
2388     Записывает в InteractionPlanarNormal значение (XDot > ZDot) ? XAxis : ZAxis
2389     Записывает в NormalToRemove значение (XDot > ZDot) ? ZAxis : XAxis
2391   Иначе
2393     Записывает в InteractionPlanarNormal значение (XDot > YDot) ? XAxis : YAxis
2394     Записывает в NormalToRemove значение (XDot > YDot) ? YAxis : XAxis
2397 Объявляет — FVector::FReal HitDepth;
2398 Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
2400   Записывает в InteractionPlanarStartPoint значение PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth
2401   Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint
2404   Если (GizmoLocals::bDebugDraw)
2406     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
2407     Вызывает DebugData.InteractionStart.SetLocation(InteractionPlanarStartPoint)
2408     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarStartPoint)
2409     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
2413 Записывает в bInInteraction значение true
2414 Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, LastHitPart)
```

<a id="sym-1033742"></a>

## UTransformGizmo::SnapTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2417 · function

```
void UTransformGizmo::SnapTranslateDelta(FVector & InOutWorldDelta) const
```

AST · строки 2417–2466

```
2419 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
2420 Если (!GizmoManager)
2422   Завершает вызов без значения
2425 Объявляет — IToolsContextQueriesAPI* QueriesAPI = GizmoManager->GetContextQueriesAPI();
2426 Если (!QueriesAPI)
2428   Завершает вызов без значения
2431 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
2433   Объявляет — FSceneSnapQueryRequest SnapRequest;
2434   Записывает в SnapRequest.RequestCoordinateSpace значение QueriesAPI->GetCurrentCoordinateSystem()
2435   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Position
2436   Записывает в SnapRequest.AxisList значение GetInteractionAxisList()
2438   Объявляет — FVector PositionToSnap = InOutWorldDelta;
2439   Если (SnapRequest.RequestCoordinateSpace == EToolContextCoordinateSystem::Local)
2442     Объявляет — const FQuat Rotation = ActiveTarget->GetTransform().GetRotation();
2443     Записывает в PositionToSnap значение Rotation.Inverse() * InOutWorldDelta
2446   Записывает в SnapRequest.Position значение PositionToSnap
2448   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
2449   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
2451     Вызывает check(!SnapResults.IsEmpty())
2452     Объявляет — const FSceneSnapQueryResult& SnapResult = SnapResults[0];
2455     Если (SnapResult.GetCoordinateSpace(SnapRequest) == EToolContextCoordinateSystem::Local)
2457       Объявляет — const FQuat Rotation = ActiveTarget->GetTransform().GetRotation();
2458       Записывает в InOutWorldDelta значение Rotation * SnapResult.Position
2460     Иначе
2462       Записывает в InOutWorldDelta значение SnapResult.Position
```

<a id="sym-1033743"></a>

## UTransformGizmo::SnapRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2468 · function

```
void UTransformGizmo::SnapRotateDelta(FQuat & InOutWorldDelta) const
```

AST · строки 2468–2498

```
2470 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
2471 Если (!GizmoManager)
2473   Завершает вызов без значения
2476 Объявляет — IToolsContextQueriesAPI* QueriesAPI = GizmoManager->GetContextQueriesAPI();
2477 Если (!QueriesAPI)
2479   Завершает вызов без значения
2482 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
2484   Объявляет — FSceneSnapQueryRequest SnapRequest;
2485   Записывает в SnapRequest.RequestCoordinateSpace значение QueriesAPI->GetCurrentCoordinateSystem()
2486   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Rotation
2487   Записывает в SnapRequest.AxisList значение GetInteractionAxisList()
2488   Записывает в SnapRequest.DeltaRotation значение InOutWorldDelta
2490   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
2491   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
2493     Вызывает check(!SnapResults.IsEmpty())
2495     Записывает в InOutWorldDelta значение SnapResults[0].DeltaRotation
```

<a id="sym-1033744"></a>

## UTransformGizmo::SnapRotateAngleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2500 · function

```
void UTransformGizmo::SnapRotateAngleDelta(double & InOutAngleDelta) const
```

AST · строки 2500–2530

```
2502 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
2503 Если (!GizmoManager)
2505   Завершает вызов без значения
2508 Объявляет — IToolsContextQueriesAPI* QueriesAPI = GizmoManager->GetContextQueriesAPI();
2509 Если (!QueriesAPI)
2511   Завершает вызов без значения
2514 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
2516   Объявляет — FSceneSnapQueryRequest SnapRequest;
2517   Записывает в SnapRequest.RequestCoordinateSpace значение QueriesAPI->GetCurrentCoordinateSystem()
2518   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::RotationAngle
2519   Записывает в SnapRequest.AxisList значение GetInteractionAxisList()
2520   Записывает в SnapRequest.RotationAngle значение InOutAngleDelta
2522   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
2523   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
2525     Вызывает check(!SnapResults.IsEmpty())
2527     Записывает в InOutAngleDelta значение SnapResults[0].RotationAngle
```

<a id="sym-1033745"></a>

## UTransformGizmo::SnapScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2532 · function

```
void UTransformGizmo::SnapScaleDelta(FVector & InOutLocalScaleDelta) const
```

AST · строки 2532–2564

```
2534 Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
2535 Если (!GizmoManager)
2537   Завершает вызов без значения
2540 Объявляет — IToolsContextQueriesAPI* QueriesAPI = GizmoManager->GetContextQueriesAPI();
2541 Если (!QueriesAPI)
2543   Завершает вызов без значения
2546 Если (const USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GizmoManager))
2548   Объявляет — FSceneSnapQueryRequest SnapRequest;
2551   Записывает в SnapRequest.RequestCoordinateSpace значение EToolContextCoordinateSystem::Local
2552   Записывает в SnapRequest.RequestType значение ESceneSnapQueryType::Scale
2553   Записывает в SnapRequest.AxisList значение GetInteractionAxisList()
2554   Записывает в SnapRequest.Scale значение InOutLocalScaleDelta
2556   Объявляет — TArray<FSceneSnapQueryResult> SnapResults;
2557   Если (SnapManager->ExecuteSceneSnapQuery(SnapRequest, SnapResults))
2559     Вызывает check(!SnapResults.IsEmpty())
2561     Записывает в InOutLocalScaleDelta значение SnapResults[0].Scale
```

<a id="sym-1033746"></a>

## UTransformGizmo::OnClickDragTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2566 · function

```
void UTransformGizmo::OnClickDragTranslateAxis(const FInputDeviceRay & DragPos)
```

AST · строки 2566–2614

```
2569 Если (bIndirectManipulation)
2571   Объявляет — const FVector2D DragDir = DragPos.ScreenPosition - InteractionScreenCurrPos;
2573   Объявляет — const FVector2D XAxisDir = GetScreenProjectedAxis(GizmoViewContext, FVector::XAxisVector, CurrentTransform);
2574   Объявляет — const FVector2D YAxisDir = GetScreenProjectedAxis(GizmoViewContext, FVector::YAxisVector, CurrentTransform);
2575   Объявляет — const FVector2D ZAxisDir = GetScreenProjectedAxis(GizmoViewContext, FVector::ZAxisVector, CurrentTransform);
2577   Объявляет — const float PixelToWorldRatio = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, CurrentTransform.GetLocation(), true);
2579   Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
2580   Объявляет — FVector Delta((AxisList == EAxisList::X) ? PixelToWorldRatio * FVector2D::DotProduct(XAxisDir, DragDir) : 0.0, (AxisList == EAxisList::Y) ? PixelToWorldRatio * FVector2D::DotProduct(YAxisDir, DragDir) : 0.0, (AxisList == EAxisList::Z) ? PixelToWorldRatio * FVector2D::DotProduct(ZAxisDir, DragDir) : 0.0);
2583   Записывает в Delta значение CurrentRotation * Delta
2585   Вызывает ApplyTranslateDelta(Delta)
2587   Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
2588   Завершает вызов без значения
2591 Объявляет — FVector::FReal HitDepth;
2592 Если (GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth))
2594   Объявляет — FVector HitPoint = DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth;
2596   Объявляет — const FVector DeltaToStart = HitPoint-InteractionPlanarStartPoint;
2597   Объявляет — const FVector AxisToRemove = NormalToRemove * FVector::DotProduct(DeltaToStart, NormalToRemove);
2599   Обновляет HitPoint операцией -= с AxisToRemove
2601   Объявляет — FVector Delta = ComputePlanarTranslateDelta(InteractionPlanarCurrPoint, HitPoint);
2603   Вызывает SnapTranslateDelta(Delta)
2604   Вызывает ApplyTranslateDelta(Delta)
2606   Обновляет InteractionPlanarCurrPoint операцией += с Delta
2609   Если (GizmoLocals::bDebugDraw)
2611     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarCurrPoint)
```

<a id="sym-1033747"></a>

## UTransformGizmo::OnClickReleaseTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2616 · function

```
void UTransformGizmo::OnClickReleaseTranslateAxis(const FInputDeviceRay & InReleasePos)
```

Выполняет присваивание bInInteraction из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2616–2619

```
2618 Записывает в bInInteraction значение false
```

<a id="sym-1033748"></a>

## UTransformGizmo::OnClickPressTranslateXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2621 · function

```
void UTransformGizmo::OnClickPressTranslateXYPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2621–2629

```
2623 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2624 Записывает в InteractionPlanarNormal значение GetWorldAxis(FVector::ZAxisVector)
2625 Записывает в InteractionPlanarAxisX значение GetWorldAxis(FVector::XAxisVector)
2626 Записывает в InteractionPlanarAxisY значение GetWorldAxis(FVector::YAxisVector)
2627 Вызывает SetInteractionAxisList(EAxisList::XY)
2628 Вызывает OnClickPressTranslatePlanar(PressPos)
```

<a id="sym-1033749"></a>

## UTransformGizmo::OnClickPressTranslateYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2631 · function

```
void UTransformGizmo::OnClickPressTranslateYZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2631–2639

```
2633 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2634 Записывает в InteractionPlanarNormal значение GetWorldAxis(FVector::XAxisVector)
2635 Записывает в InteractionPlanarAxisX значение GetWorldAxis(FVector::YAxisVector)
2636 Записывает в InteractionPlanarAxisY значение GetWorldAxis(FVector::ZAxisVector)
2637 Вызывает SetInteractionAxisList(EAxisList::YZ)
2638 Вызывает OnClickPressTranslatePlanar(PressPos)
```

<a id="sym-1033750"></a>

## UTransformGizmo::OnClickPressTranslateXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2641 · function

```
void UTransformGizmo::OnClickPressTranslateXZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2641–2649

```
2643 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2644 Записывает в InteractionPlanarNormal значение GetWorldAxis(FVector::YAxisVector)
2645 Записывает в InteractionPlanarAxisX значение GetWorldAxis(FVector::ZAxisVector)
2646 Записывает в InteractionPlanarAxisY значение GetWorldAxis(FVector::XAxisVector)
2647 Вызывает SetInteractionAxisList(EAxisList::XZ)
2648 Вызывает OnClickPressTranslatePlanar(PressPos)
```

<a id="sym-1033751"></a>

## UTransformGizmo::OnClickPressPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2651 · function

```
void UTransformGizmo::OnClickPressPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2651–2671

```
2653 Объявляет — FVector::FReal HitDepth;
2654 Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
2656   Записывает в InteractionPlanarStartPoint значение PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth
2657   Записывает в InteractionPlanarCurrPoint значение InteractionPlanarStartPoint
2658   Записывает в bInInteraction значение true
2661   Если (GizmoLocals::bDebugDraw)
2663     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
2664     Вызывает DebugData.InteractionStart.SetLocation(InteractionPlanarStartPoint)
2665     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarStartPoint)
2666     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
2669   Вызывает SetModeLastHitPart(EGizmoTransformMode::Translate, LastHitPart)
```

<a id="sym-1033752"></a>

## UTransformGizmo::OnClickPressTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2673 · function

```
void UTransformGizmo::OnClickPressTranslatePlanar(const FInputDeviceRay & PressPos)
```

Передаёт управление OnClickPressPlanar с аргументами PressPos. Сам вызов записан как отдельная инструкция.

AST · строки 2673–2676

```
2675 Вызывает OnClickPressPlanar(PressPos)
```

<a id="sym-1033753"></a>

## UTransformGizmo::OnClickDragTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2678 · function

```
void UTransformGizmo::OnClickDragTranslatePlanar(const FInputDeviceRay & DragPos)
```

AST · строки 2678–2695

```
2680 Объявляет — FVector::FReal HitDepth;
2681 Если (GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth))
2683   Объявляет — const FVector HitPoint = DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth;
2684   Объявляет — FVector Delta = ComputePlanarTranslateDelta(InteractionPlanarCurrPoint, HitPoint);
2685   Вызывает SnapTranslateDelta(Delta)
2686   Вызывает ApplyTranslateDelta(Delta)
2687   Обновляет InteractionPlanarCurrPoint операцией += с Delta
2690   Если (GizmoLocals::bDebugDraw)
2692     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionPlanarCurrPoint)
```

<a id="sym-1033754"></a>

## UTransformGizmo::OnClickReleaseTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2697 · function

```
void UTransformGizmo::OnClickReleaseTranslatePlanar(const FInputDeviceRay & InReleasePos)
```

Выполняет присваивание bInInteraction из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2697–2700

```
2699 Записывает в bInInteraction значение false
```

<a id="sym-1033755"></a>

## UTransformGizmo::ComputeAxisTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2702 · function

```
FVector UTransformGizmo::ComputeAxisTranslateDelta(double InStartParam,double InEndParam)
```

AST · строки 2702–2706

```
2704 Объявляет — const double ParamDelta = InEndParam - InStartParam;
2705 Возвращает InteractionAxisDirection * ParamDelta
```

<a id="sym-1033756"></a>

## UTransformGizmo::ComputePlanarTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2708 · function

```
FVector UTransformGizmo::ComputePlanarTranslateDelta(const FVector & InStartPoint,const FVector & InEndPoint)
```

AST · строки 2708–2711

```
2710 Возвращает InEndPoint - InStartPoint
```

<a id="sym-1033757"></a>

## UTransformGizmo::OnClickPressScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2713 · function

```
void UTransformGizmo::OnClickPressScreenSpaceTranslate(const FInputDeviceRay & PressPos)
```

AST · строки 2713–2723

```
2715 Вызывает check(GizmoViewContext)
2717 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2718 Записывает в InteractionPlanarNormal значение -GizmoViewContext->GetViewDirection()
2719 Записывает в InteractionPlanarAxisX значение GizmoViewContext->GetViewUp()
2720 Записывает в InteractionPlanarAxisY значение GizmoViewContext->GetViewRight()
2721 Вызывает SetInteractionAxisList(EAxisList::Screen)
2722 Вызывает OnClickPressPlanar(PressPos)
```

<a id="sym-1033758"></a>

## UTransformGizmo::OnClickDragScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2725 · function

```
void UTransformGizmo::OnClickDragScreenSpaceTranslate(const FInputDeviceRay & DragPos)
```

Передаёт управление OnClickDragTranslatePlanar с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 2725–2728

```
2727 Вызывает OnClickDragTranslatePlanar(DragPos)
```

<a id="sym-1033759"></a>

## UTransformGizmo::OnClickReleaseScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2730 · function

```
void UTransformGizmo::OnClickReleaseScreenSpaceTranslate(const FInputDeviceRay & InReleasePos)
```

Выполняет присваивание bInInteraction из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2730–2733

```
2732 Записывает в bInInteraction значение false
```

<a id="sym-1033760"></a>

## UTransformGizmo::OnClickPressScaleXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2735 · function

```
void UTransformGizmo::OnClickPressScaleXAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2735–2739

```
2737 Вызывает SetInteractionAxisList(EAxisList::X)
2738 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033761"></a>

## UTransformGizmo::OnClickPressScaleYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2741 · function

```
void UTransformGizmo::OnClickPressScaleYAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2741–2745

```
2743 Вызывает SetInteractionAxisList(EAxisList::Y)
2744 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033762"></a>

## UTransformGizmo::OnClickPressScaleZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2747 · function

```
void UTransformGizmo::OnClickPressScaleZAxis(const FInputDeviceRay & PressPos)
```

AST · строки 2747–2751

```
2749 Вызывает SetInteractionAxisList(EAxisList::Z)
2750 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033763"></a>

## UTransformGizmo::OnClickPressScaleXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2753 · function

```
void UTransformGizmo::OnClickPressScaleXYPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2753–2757

```
2755 Вызывает SetInteractionAxisList(EAxisList::XY)
2756 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033764"></a>

## UTransformGizmo::OnClickPressScaleYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2759 · function

```
void UTransformGizmo::OnClickPressScaleYZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2759–2763

```
2761 Вызывает SetInteractionAxisList(EAxisList::YZ)
2762 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033765"></a>

## UTransformGizmo::OnClickPressScaleXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2765 · function

```
void UTransformGizmo::OnClickPressScaleXZPlanar(const FInputDeviceRay & PressPos)
```

AST · строки 2765–2769

```
2767 Вызывает SetInteractionAxisList(EAxisList::XZ)
2768 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033766"></a>

## UTransformGizmo::OnClickPressScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2771 · function

```
void UTransformGizmo::OnClickPressScaleXYZ(const FInputDeviceRay & PressPos)
```

AST · строки 2771–2775

```
2773 Вызывает SetInteractionAxisList(EAxisList::XYZ)
2774 Вызывает OnClickPressScale(PressPos)
```

<a id="sym-1033767"></a>

## UTransformGizmo::OnClickPressScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2777 · function

```
void UTransformGizmo::OnClickPressScale(const FInputDeviceRay & PressPos)
```

AST · строки 2777–2814

```
2779 Объявляет — FVector2D AxisDir(0.0, 0.0);
2781 Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
2782 Если (AxisList & EAxisList::X)
2784   Обновляет AxisDir операцией += с GetScreenProjectedAxis(GizmoViewContext, FVector::XAxisVector, CurrentTransform)
2786 Если (AxisList & EAxisList::Y)
2788   Обновляет AxisDir операцией += с GetScreenProjectedAxis(GizmoViewContext, FVector::YAxisVector, CurrentTransform)
2790 Если (AxisList & EAxisList::Z)
2792   Обновляет AxisDir операцией += с GetScreenProjectedAxis(GizmoViewContext, FVector::ZAxisVector, CurrentTransform)
2795 Записывает в InteractionScreenAxisDirection значение AxisDir.GetSafeNormal()
2796 Записывает в InteractionScreenStartPos значение InteractionScreenEndPos = InteractionScreenCurrPos = PressPos.ScreenPosition
2797 Записывает в bInInteraction значение true
2800 Если (GizmoLocals::bDebugDraw)
2802   Объявляет — FVector::FReal HitDepth;
2803   Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
2805     Объявляет — const FVector HitPoint = PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth;
2806     Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
2807     Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
2808     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
2809     Записывает в DebugData.InteractionScreenDirection значение InteractionScreenAxisDirection
2813 Вызывает SetModeLastHitPart(EGizmoTransformMode::Scale, LastHitPart)
```

<a id="sym-1033768"></a>

## UTransformGizmo::OnClickDragScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2816 · function

```
void UTransformGizmo::OnClickDragScaleAxis(const FInputDeviceRay & DragPos)
```

Передаёт управление OnClickDragScale с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 2816–2819

```
2818 Вызывает OnClickDragScale(DragPos)
```

<a id="sym-1033769"></a>

## UTransformGizmo::OnClickDragScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2821 · function

```
void UTransformGizmo::OnClickDragScalePlanar(const FInputDeviceRay & DragPos)
```

Передаёт управление OnClickDragScale с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 2821–2824

```
2823 Вызывает OnClickDragScale(DragPos)
```

<a id="sym-1033770"></a>

## UTransformGizmo::OnClickDragScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2826 · function

```
void UTransformGizmo::OnClickDragScaleXYZ(const FInputDeviceRay & DragPos)
```

Передаёт управление OnClickDragScale с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 2826–2829

```
2828 Вызывает OnClickDragScale(DragPos)
```

<a id="sym-1033771"></a>

## UTransformGizmo::OnClickDragScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2831 · function

```
void UTransformGizmo::OnClickDragScale(const FInputDeviceRay & DragPos)
```

AST · строки 2831–2872

```
2833 Объявляет — FVector2D ScreenDelta = DragPos.ScreenPosition - InteractionScreenCurrPos;
2835 Объявляет — auto GetScaleType = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetScaleType(); } return EGizmoTransformScaleType::Default; };
2844 Если (GetScaleType() != EGizmoTransformScaleType::PercentageBased)
2846   Обновляет ScreenDelta операцией *= с ScaleMultiplier
2849 Обновляет InteractionScreenEndPos операцией += с ScreenDelta
2851 Объявляет — FVector ScaleDelta = ComputeScaleDelta(InteractionScreenStartPos, InteractionScreenEndPos, ScreenDelta);
2852 Вызывает SnapScaleDelta(ScaleDelta)
2854 Если (ScaleDelta.X != 0.0 || ScaleDelta.Y != 0.0 || ScaleDelta.Z != 0.0)
2856   Вызывает ApplyScaleDelta(ScaleDelta)
2857   Обновляет InteractionScreenEndPos операцией -= с ScreenDelta
2858   Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
2862 Если (GizmoLocals::bDebugDraw)
2864   Объявляет — FVector::FReal HitDepth;
2865   Если (GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth))
2867     Объявляет — const FVector HitPoint = DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth;
2868     Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
2869     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
```

<a id="sym-1033772"></a>

## UTransformGizmo::OnClickDragScale::__anon8c600a571c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2836 · function

```
UTransformGizmo::OnClickDragScale::__anon8c600a571c02()
```

Лямбда AST · строки 2836–2842

```
2835 Захват лямбды — [&]
2837 Если (TransformGizmoSource)
2839   Возвращает TransformGizmoSource->GetScaleType()
2841 Возвращает EGizmoTransformScaleType::Default
```

<a id="sym-1033773"></a>

## UTransformGizmo::OnClickReleaseScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2874 · function

```
void UTransformGizmo::OnClickReleaseScaleAxis(const FInputDeviceRay & InReleasePos)
```

AST · строки 2874–2879

```
2876 Вызывает UpdateAllScaleAxis()
2878 Записывает в bInInteraction значение false
```

<a id="sym-1033774"></a>

## UTransformGizmo::OnClickReleaseScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2881 · function

```
void UTransformGizmo::OnClickReleaseScalePlanar(const FInputDeviceRay & InReleasePos)
```

AST · строки 2881–2886

```
2883 Вызывает UpdateAllScaleAxis()
2885 Записывает в bInInteraction значение false
```

<a id="sym-1033775"></a>

## UTransformGizmo::OnClickReleaseScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2888 · function

```
void UTransformGizmo::OnClickReleaseScaleXYZ(const FInputDeviceRay & InReleasePos)
```

AST · строки 2888–2893

```
2890 Вызывает UpdateAllScaleAxis()
2892 Записывает в bInInteraction значение false
```

<a id="sym-1033776"></a>

## UTransformGizmo::ComputeScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2895 · function

```
FVector UTransformGizmo::ComputeScaleDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,FVector2D & OutScreenDelta)
```

AST · строки 2895–2913

```
2897 Объявляет — const FVector2D DragDir = InEndPos - InStartPos;
2898 Объявляет — const double ScaleDelta = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
2900 Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
2901 Объявляет — const FVector Scale( (AxisList & EAxisList::X) ? ScaleDelta : 0.0f, (AxisList & EAxisList::Y) ? ScaleDelta : 0.0f, (AxisList & EAxisList::Z) ? ScaleDelta : 0.0f);
2906 Объявляет — const FVector::FReal ScaleMax = Scale.GetMax();
2907 Объявляет — const FVector::FReal ScaleMin = Scale.GetMin();
2908 Объявляет — const FVector::FReal ScaleApplied = (ScaleMax > -ScaleMin) ? ScaleMax : ScaleMin;
2910 Записывает в OutScreenDelta значение InteractionScreenAxisDirection * ScaleApplied
2912 Возвращает Scale
```

<a id="sym-1033777"></a>

## UTransformGizmo::OnClickPressRotateArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2915 · function

```
bool UTransformGizmo::OnClickPressRotateArc(const FInputDeviceRay & InPressPos,const FVector & InPlaneNormal,const FVector & InPlaneAxis1,const FVector & InPlaneAxis2,const EAxis::Type InAxis)
```

AST · строки 2915–2962

```
2919 Объявляет — const FRay& Ray = InPressPos.WorldRay;
2922 Объявляет — const FVector WorldOrigin = CurrentTransform.GetLocation();
2923 Объявляет — const FVector ViewDirection = GizmoViewContext->IsPerspectiveProjection() ? (WorldOrigin - GizmoViewContext->ViewLocation).GetSafeNormal() : GizmoViewContext->GetViewDirection();
2926 Объявляет — const bool bAxisPerpendicularToView = FMath::Abs(FVector::DotProduct(InPlaneNormal, ViewDirection)) < GizmoLocals::DotThreshold;
2927 Объявляет — const bool bRayPerpendicularToAxis = FMath::IsNearlyZero(FVector::DotProduct(InPlaneNormal, Ray.Direction));
2930 Объявляет — const bool bCanProject = bIndirectManipulation || bAxisPerpendicularToView || bRayPerpendicularToAxis;
2931 Если (!bCanProject)
2933   Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
2934   Записывает в InteractionPlanarNormal значение InPlaneNormal
2935   Записывает в InteractionPlanarAxisX значение InPlaneAxis1
2936   Записывает в InteractionPlanarAxisY значение InPlaneAxis2
2938   Объявляет — FVector::FReal HitDepth;
2939   Если (GetRayParamIntersectionWithInteractionPlane(InPressPos, HitDepth))
2941     Объявляет — const FVector HitPoint = InPressPos.WorldRay.Origin + InPressPos.WorldRay.Direction * HitDepth;
2942     Записывает в InteractionStartAngle значение GizmoMath::ComputeAngleInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY)
2944     Записывает в InteractionCurrAngle значение InteractionStartAngle
2945     Записывает в bInInteraction значение true
2948     Если (GizmoLocals::bDebugDraw)
2950       Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
2951       Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
2952       Записывает в DebugData.InteractionAngleStart значение InteractionStartAngle
2953       Записывает в DebugData.InteractionAngleCurrent значение InteractionCurrAngle
2954       Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionStart.GetLocation())
2955       Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
2958     Возвращает true
2961 Возвращает false
```

<a id="sym-1033778"></a>

## UTransformGizmo::OnClickPressRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 2964 · function

```
void UTransformGizmo::OnClickPressRotateAxis(const FInputDeviceRay & InPressPos)
```

AST · строки 2964–3008

```
2966 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateYAxis, ETransformGizmoPartIdentifier::RotateZAxis});
2970 Объявляет — const int32 RotateID = RotateIDs.IndexOfByKey(LastHitPart);
2971 Если (!ensure(RotateID != INDEX_NONE))
2973   Записывает в bTrySwitchingToNormalPull значение false
2974   Записывает в bInInteraction значение false
2975   Завершает вызов без значения
2978 Объявляет — static const TArray AxisList({EAxisList::X, EAxisList::Y, EAxisList::Z});
2980 Записывает в DebugData.bDebugRotate значение true
2983 Записывает в InteractionScreenAxisDirection значение GetScreenRotateAxisDir(InPressPos)
2984 Вызывает SetInteractionAxisList(AxisList[RotateID])
2985 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
2986 Записывает в RotateMode значение EAxisRotateMode::Pull
2989 Объявляет — const bool bRotatePull = bIndirectManipulation || DefaultRotateMode == EAxisRotateMode::Pull;
2990 Если (!bRotatePull)
2992   Объявляет — static const TArray RotateAxis({FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector});
2993   Объявляет — const FVector WorldPlaneNormal = GetWorldAxis(RotateAxis[RotateID]);
2994   Объявляет — const FVector WorldPlaneAxis1 = GetWorldAxis(RotateAxis[(RotateID+1) % 3]);
2995   Объявляет — const FVector WorldPlaneAxis2 = GetWorldAxis(RotateAxis[(RotateID+2) % 3]);
2997   Объявляет — const bool bCanRotateArc = OnClickPressRotateArc(InPressPos, WorldPlaneNormal, WorldPlaneAxis1, WorldPlaneAxis2);
2998   Если (bCanRotateArc)
3000     Записывает в RotateMode значение EAxisRotateMode::Arc
3004 Записывает в bTrySwitchingToNormalPull значение bIndirectManipulation && RotateMode == EAxisRotateMode::Pull
3006 Записывает в bInInteraction значение true
3007 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033779"></a>

## UTransformGizmo::OnClickPressRotateXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3010 · function

```
void UTransformGizmo::OnClickPressRotateXAxis(const FInputDeviceRay & InPressPos)
```

Передаёт управление OnClickPressRotateAxis с аргументами InPressPos. Сам вызов записан как отдельная инструкция.

AST · строки 3010–3013

```
3012 Вызывает OnClickPressRotateAxis(InPressPos)
```

<a id="sym-1033780"></a>

## UTransformGizmo::OnClickPressRotateYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3015 · function

```
void UTransformGizmo::OnClickPressRotateYAxis(const FInputDeviceRay & InPressPos)
```

Передаёт управление OnClickPressRotateAxis с аргументами InPressPos. Сам вызов записан как отдельная инструкция.

AST · строки 3015–3018

```
3017 Вызывает OnClickPressRotateAxis(InPressPos)
```

<a id="sym-1033781"></a>

## UTransformGizmo::OnClickPressRotateZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3020 · function

```
void UTransformGizmo::OnClickPressRotateZAxis(const FInputDeviceRay & InPressPos)
```

Передаёт управление OnClickPressRotateAxis с аргументами InPressPos. Сам вызов записан как отдельная инструкция.

AST · строки 3020–3023

```
3022 Вызывает OnClickPressRotateAxis(InPressPos)
```

<a id="sym-1033782"></a>

## UTransformGizmo::GetWorldToScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3025 · function

```
FVector2D UTransformGizmo::GetWorldToScreenRotateAxisDir(const FInputDeviceRay & InPressPos,const FVector & InWorldAxis)
```

AST · строки 3025–3107

```
3028 Объявляет — const auto PrintProjection = [this](const TCHAR* const InMessage) { if (DebugData.bDebugRotate && GizmoLocals::bDebugDraw) { UE_LOGF(LogTransformGizmo, Warning, "%ls", InMessage); } };
3036 Объявляет — const FRay& Ray = InPressPos.WorldRay;
3039 Объявляет — const FVector WorldOrigin = CurrentTransform.GetLocation();
3042 Объявляет — const FVector ViewDirection = GizmoViewContext->IsPerspectiveProjection() ? (WorldOrigin - GizmoViewContext->ViewLocation).GetSafeNormal() : GizmoViewContext->GetViewDirection();
3045 Объявляет — const bool bAxisPerpendicularToView = FMath::Abs(FVector::DotProduct(InWorldAxis, ViewDirection)) < GizmoLocals::DotThreshold;
3047 Объявляет — const bool bRayPerpendicularToAxis = FMath::IsNearlyZero(FVector::DotProduct(InWorldAxis, Ray.Direction));
3050 Объявляет — const bool bUseRayForIndirect = bIndirectManipulation && !GizmoLocals::ProjectIndirect;
3051 Объявляет — const bool bUseRayOrigin = bUseRayForIndirect || bAxisPerpendicularToView || bRayPerpendicularToAxis;
3053 Объявляет — FVector QueryPoint = Ray.Origin;
3054 Если (!bUseRayOrigin)
3056   Объявляет — const FPlane Plane(WorldOrigin, InWorldAxis);
3059   Объявляет — const double HitDepth = FMath::RayPlaneIntersectionParam(Ray.Origin, Ray.Direction, Plane);
3060   Если (HitDepth >= 0.0)
3062     Вызывает PrintProjection(TEXT("front"))
3063     Записывает в QueryPoint значение Ray.Origin + Ray.Direction * HitDepth
3065   Иначе
3067     Вызывает PrintProjection(TEXT("behind"))
3070 Иначе
3072   Вызывает PrintProjection(TEXT("ray origin"))
3076 Объявляет — const float Radius = GetWorldRadius(Style.RotateAxisRadius + Style.RotateAxisOuterRadiusOffset);
3077 Объявляет — FVector ClosestPointOnCircle;
3078 Вызывает GizmoMath::ClosetPointOnCircle(QueryPoint, WorldOrigin, InWorldAxis, Radius, ClosestPointOnCircle)
3081 Объявляет — const FVector ToClosestDirection = (ClosestPointOnCircle - WorldOrigin).GetSafeNormal();
3082 Объявляет — const FVector PullDirection = FVector::CrossProduct(ToClosestDirection, InWorldAxis);
3085 Объявляет — const FTransform ToClosest(ClosestPointOnCircle);
3086 Объявляет — const FVector2D PullProjection = GetScreenProjectedAxis(GizmoViewContext, PullDirection, ToClosest);
3087 Объявляет — const FVector2D AxisProjection = GetScreenProjectedAxis(GizmoViewContext, InWorldAxis, ToClosest);
3088 Объявляет — const FVector2D ToClosestProjection = GetScreenProjectedAxis(GizmoViewContext, ToClosestDirection, ToClosest);
3091 Объявляет — const double DotAxis = FMath::Abs( FVector2D::DotProduct(PullProjection, AxisProjection) );
3092 Объявляет — const double DotClosest = FMath::Abs( FVector2D::DotProduct(PullProjection, ToClosestProjection) );
3093 Записывает в NormalProjectionToRemove значение (DotAxis < DotClosest) ? AxisProjection : ToClosestProjection
3096 Если (GizmoLocals::bDebugDraw)
3098   Вызывает DebugData.InteractionStart.SetLocation(QueryPoint)
3099   Записывает в DebugData.DebugNormalRemoved значение (DotAxis < DotClosest) ? InWorldAxis : ToClosestDirection
3100   Записывает в DebugData.DebugNormalSkip значение (DotAxis < DotClosest) ? ToClosestDirection : InWorldAxis
3101   Записывает в DebugData.DebugDirection значение PullDirection
3102   Записывает в DebugData.DebugClosest значение ClosestPointOnCircle
3103   Записывает в DebugData.InteractionRadius значение Radius
3106 Возвращает PullProjection
```

<a id="sym-1033783"></a>

## UTransformGizmo::GetWorldToScreenRotateAxisDir::__anon8c600a571d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3029 · function

```
UTransformGizmo::GetWorldToScreenRotateAxisDir::__anon8c600a571d02(const TCHAR* const InMessage)
```

Лямбда AST · строки 3029–3034

```
3028 Захват лямбды — [this]
3030 Если (DebugData.bDebugRotate && GizmoLocals::bDebugDraw)
3032   Вызывает UE_LOGF(LogTransformGizmo, Warning, "%ls", InMessage)
```

<a id="sym-1033784"></a>

## UTransformGizmo::GetScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3109 · function

```
FVector2D UTransformGizmo::GetScreenRotateAxisDir(const FInputDeviceRay & InPressPos)
```

AST · строки 3109–3126

```
3111 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXAxis, ETransformGizmoPartIdentifier::RotateYAxis, ETransformGizmoPartIdentifier::RotateZAxis, ETransformGizmoPartIdentifier::RotateScreenSpace});
3115 Объявляет — const int32 RotateID = RotateIDs.IndexOfByKey(LastHitPart);
3116 Если (!ensure(RotateID != INDEX_NONE))
3118   Возвращает FVector2D::ZeroVector
3122 Объявляет — static const TArray RotateAxis({FVector::XAxisVector, FVector::YAxisVector, -FVector::ZAxisVector});
3123 Объявляет — const FVector WorldAxis = RotateAxis.IsValidIndex(RotateID) ? GetWorldAxis(RotateAxis[RotateID]) : GizmoViewContext->GetViewDirection();
3125 Возвращает GetWorldToScreenRotateAxisDir(InPressPos, WorldAxis)
```

<a id="sym-1033785"></a>

## UTransformGizmo::GetScreenGimbalRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3128 · function

```
FVector2D UTransformGizmo::GetScreenGimbalRotateAxisDir(const FInputDeviceRay & InPressPos)
```

AST · строки 3128–3140

```
3130 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal});
3133 Объявляет — const int32 RotateID = RotateIDs.IndexOfByKey(LastHitPart);
3134 Если (!ensure(RotateID != INDEX_NONE))
3136   Возвращает FVector2D::ZeroVector
3139 Возвращает GetWorldToScreenRotateAxisDir(InPressPos, GetGimbalRotationAxis(RotateID))
```

<a id="sym-1033786"></a>

## UTransformGizmo::OnClickDragRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3142 · function

```
void UTransformGizmo::OnClickDragRotateAxis(const FInputDeviceRay & DragPos)
```

AST · строки 3142–3212

```
3144 Выбор ветви — switch (RotateMode)
3146   Ветка EAxisRotateMode::Pull
3148     Объявляет — double DeltaAngle = FMath::DegreesToRadians(ComputeAxisRotateDeltaAngle(InteractionScreenCurrPos, DragPos));
3149     Вызывает SnapRotateAngleDelta(DeltaAngle)
3151     Объявляет — const FQuat DeltaRot = ComputeAxisRotateDelta(FMath::RadiansToDegrees(DeltaAngle));
3153     Вызывает ApplyRotateDelta(DeltaRot)
3155     Записывает в InteractionScreenCurrPos значение DragPos.ScreenPosition
3158     Если (GizmoLocals::bDebugDraw)
3160       Объявляет — FVector::FReal HitDepth;
3161       Вызывает GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth)
3163       Объявляет — const FVector HitPoint = DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth;
3164       Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
3166       Объявляет — const double HitAngle = InteractionCurrAngle + DeltaAngle;
3167       Обновляет DebugData.InteractionAngleCurrent операцией += с FMath::FindDeltaAngleRadians(DebugData.InteractionAngleCurrent, HitAngle)
3168       Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3170       Записывает в DebugData.InteractionPlaneNormal значение DeltaRot.GetRotationAxis()
3173     Выходит из ближайшего цикла или switch — break;
3175   Ветка EAxisRotateMode::Arc
3176   Ветка EAxisRotateMode::ScreenArc
3178     Объявляет — FVector::FReal HitDepth;
3179     Если (GetRayParamIntersectionWithInteractionPlane(DragPos, HitDepth))
3181       Объявляет — const FVector HitPoint = DragPos.WorldRay.Origin + DragPos.WorldRay.Direction * HitDepth;
3182       Объявляет — double HitAngle = GizmoMath::ComputeAngleInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY);
3185       Объявляет — double HitAngleDelta = HitAngle - InteractionCurrAngle;
3186       Вызывает SnapRotateAngleDelta(HitAngleDelta)
3189       Записывает в HitAngle значение InteractionCurrAngle + HitAngleDelta
3191       Объявляет — FQuat Delta = ComputeAngularRotateDelta(InteractionCurrAngle, HitAngle);
3193       Вызывает ApplyRotateDelta(Delta)
3195       Записывает в InteractionCurrAngle значение HitAngle
3198       Если (GizmoLocals::bDebugDraw)
3200         Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
3201         Обновляет DebugData.InteractionAngleCurrent операцией += с FMath::FindDeltaAngleRadians(DebugData.InteractionAngleCurrent, HitAngle)
3202         Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3203         Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
3206     Выходит из ближайшего цикла или switch — break;
3208   Ветка default
3209     Вызывает ensure(false)
3210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033787"></a>

## UTransformGizmo::ComputeAxisRotateDeltaAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3214 · function

```
double UTransformGizmo::ComputeAxisRotateDeltaAngle(const FVector2D & InStartPos,const FInputDeviceRay & InDragPos)
```

AST · строки 3214–3235

```
3216 Объявляет — FVector2D DragDir = InDragPos.ScreenPosition - InStartPos;
3218 Если (bTrySwitchingToNormalPull)
3220   Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
3221   Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
3222   Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
3224     Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
3225     Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
3226     Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
3228   Записывает в bTrySwitchingToNormalPull значение false
3231 Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
3232 Обновляет DragDir операцией -= с DragDirToRemove
3234 Возвращает FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir) * 0.25
```

<a id="sym-1033788"></a>

## UTransformGizmo::ComputeAxisRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3237 · function

```
FQuat UTransformGizmo::ComputeAxisRotateDelta(const double & InDeltaAngle)
```

AST · строки 3237–3269

```
3239 Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
3241 Объявляет — double DeltaAngle = InDeltaAngle;
3242 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward && AxisList == EAxisList::Left)
3244   Обновляет DeltaAngle операцией *= с -1
3247 Объявляет — FRotator DeltaRot( AxisList == EAxisList::Y || AxisList == EAxisList::Left ? DeltaAngle : 0.0, AxisList == EAxisList::Z || AxisList == EAxisList::Up ? DeltaAngle : 0.0, AxisList == EAxisList::X || AxisList == EAxisList::Forward ? DeltaAngle : 0.0);
3252 Объявляет — auto GetCoordinateSystem = [&]() { if (TransformGizmoSource) { return TransformGizmoSource->GetGizmoCoordSystemSpace(); } return GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem(); };
3261 Если (GetCoordinateSystem() == EToolContextCoordinateSystem::Local)
3263   Вызывает check(ActiveTarget)
3264   Объявляет — const FMatrix CurrCoordSystem = ActiveTarget->GetTransform().ToMatrixNoScale();
3265   Записывает в DeltaRot значение (CurrCoordSystem.Inverse() * FRotationMatrix(DeltaRot) * CurrCoordSystem).Rotator()
3268 Возвращает DeltaRot.Quaternion()
```

<a id="sym-1033789"></a>

## UTransformGizmo::ComputeAxisRotateDelta::__anon8c600a571e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3253 · function

```
UTransformGizmo::ComputeAxisRotateDelta::__anon8c600a571e02()
```

Лямбда AST · строки 3253–3259

```
3252 Захват лямбды — [&]
3254 Если (TransformGizmoSource)
3256   Возвращает TransformGizmoSource->GetGizmoCoordSystemSpace()
3258 Возвращает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem()
```

<a id="sym-1033790"></a>

## UTransformGizmo::ComputeGimbalRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3271 · function

```
FQuat UTransformGizmo::ComputeGimbalRotateDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,const double InAngleSign)
```

AST · строки 3271–3301

```
3273 Объявляет — FVector2D DragDir = InEndPos - InStartPos;
3275 Если (bTrySwitchingToNormalPull)
3277   Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
3278   Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
3279   Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
3281     Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
3282     Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
3283     Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
3285   Записывает в bTrySwitchingToNormalPull значение false
3288 Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
3289 Обновляет DragDir операцией -= с DragDirToRemove
3291 Объявляет — const double Delta = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir) * 0.25;
3293 Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
3294 Объявляет — const FVector DeltaRot( AxisList == EAxisList::X || AxisList == EAxisList::Forward ? Delta : 0.0, AxisList == EAxisList::Y || AxisList == EAxisList::Left ? Delta : 0.0, AxisList == EAxisList::Z || AxisList == EAxisList::Up ? Delta : 0.0);
3299 Объявляет — static constexpr bool bUseUEHandyness = true;
3300 Возвращает AnimationCore::QuatFromEuler(DeltaRot, GetRotationContext().RotationOrder, bUseUEHandyness)
```

<a id="sym-1033791"></a>

## UTransformGizmo::OnClickReleaseRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3303 · function

```
void UTransformGizmo::OnClickReleaseRotateAxis(const FInputDeviceRay & InReleasePos)
```

AST · строки 3303–3308

```
3305 Записывает в bInInteraction значение false
3306 Записывает в DebugData.bDebugRotate значение false
3307 Записывает в bTrySwitchingToNormalPull значение false
```

<a id="sym-1033792"></a>

## UTransformGizmo::OnClickPressGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3310 · function

```
void UTransformGizmo::OnClickPressGimbalRotateAxis(const FInputDeviceRay & InPressPos)
```

AST · строки 3310–3355

```
3312 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal});
3316 Объявляет — const int32 RotateID = RotateIDs.IndexOfByKey(LastHitPart);
3317 Если (!ensure(RotateID != INDEX_NONE))
3319   Записывает в bTrySwitchingToNormalPull значение false
3320   Записывает в bInInteraction значение false
3321   Завершает вызов без значения
3324 Объявляет — static const TArray AxisList({EAxisList::X, EAxisList::Y, EAxisList::Z});
3326 Записывает в DebugData.bDebugRotate значение true
3329 Записывает в InteractionScreenAxisDirection значение GetScreenGimbalRotateAxisDir(InPressPos)
3330 Записывает в InteractionAxisDirection значение GetGimbalRotationAxis(RotateID)
3331 Вызывает SetInteractionAxisList(AxisList[RotateID])
3332 Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
3333 Записывает в RotateMode значение EAxisRotateMode::Pull
3336 Объявляет — const bool bRotatePull = bIndirectManipulation || DefaultRotateMode == EAxisRotateMode::Pull;
3337 Если (!bRotatePull)
3339   Объявляет — const FVector WorldPlaneNormal = GetGimbalRotationAxis(RotateID);
3341   Объявляет — FVector WorldPlaneAxis1, WorldPlaneAxis2;
3342   Вызывает UE::Geometry::VectorUtil::MakePerpVectors(WorldPlaneNormal, WorldPlaneAxis1, WorldPlaneAxis2)
3344   Объявляет — const bool bCanRotateArc = OnClickPressRotateArc(InPressPos, WorldPlaneNormal, WorldPlaneAxis1, WorldPlaneAxis2);
3345   Если (bCanRotateArc)
3347     Записывает в RotateMode значение EAxisRotateMode::Arc
3351 Записывает в bTrySwitchingToNormalPull значение bIndirectManipulation && RotateMode == EAxisRotateMode::Pull
3353 Записывает в bInInteraction значение true
3354 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033793"></a>

## UTransformGizmo::OnClickDragGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3357 · function

```
void UTransformGizmo::OnClickDragGimbalRotateAxis(const FInputDeviceRay & InDragPos)
```

AST · строки 3357–3438

```
3359 Объявляет — static const TArray RotateIDs({ ETransformGizmoPartIdentifier::RotateXGimbal, ETransformGizmoPartIdentifier::RotateYGimbal, ETransformGizmoPartIdentifier::RotateZGimbal});
3363 Объявляет — const int32 RotateID = RotateIDs.IndexOfByKey(LastHitPart);
3364 Если (!ensure(RotateID != INDEX_NONE))
3366   Завершает вызов без значения
3369 Выбор ветви — switch (RotateMode)
3371   Ветка EAxisRotateMode::Pull
3373     Объявляет — FQuat DeltaRot = ComputeGimbalRotateDelta(InteractionScreenCurrPos, InDragPos.ScreenPosition);
3374     Вызывает SnapRotateDelta(DeltaRot)
3375     Вызывает ApplyRotateDelta(DeltaRot)
3376     Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
3379     Если (GizmoLocals::bDebugDraw)
3381       Объявляет — FVector::FReal HitDepth;
3382       Если (GetRayParamIntersectionWithInteractionPlane(InDragPos, HitDepth))
3384         Объявляет — const FVector HitPoint = InDragPos.WorldRay.Origin + InDragPos.WorldRay.Direction * HitDepth;
3385         Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
3388       Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3389       Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
3392     Выходит из ближайшего цикла или switch — break;
3394   Ветка EAxisRotateMode::Arc
3395   Ветка EAxisRotateMode::ScreenArc
3397     Объявляет — FVector::FReal HitDepth;
3398     Если (GetRayParamIntersectionWithInteractionPlane(InDragPos, HitDepth))
3400       Объявляет — const FVector HitPoint = InDragPos.WorldRay.Origin + InDragPos.WorldRay.Direction * HitDepth;
3401       Объявляет — double HitAngle = GizmoMath::ComputeAngleInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY);
3404       Объявляет — double HitAngleDelta = HitAngle - InteractionCurrAngle;
3405       Вызывает SnapRotateAngleDelta(HitAngleDelta)
3408       Записывает в HitAngle значение InteractionCurrAngle + HitAngleDelta
3410       Объявляет — const double DeltaAngle = FMath::RadiansToDegrees(InteractionCurrAngle - HitAngle);
3412       Объявляет — const EAxisList::Type AxisList = GetInteractionAxisList();
3413       Объявляет — const FVector DeltaRot( AxisList == EAxisList::X ? DeltaAngle : 0.0, AxisList == EAxisList::Y ? DeltaAngle : 0.0, AxisList == EAxisList::Z ? DeltaAngle : 0.0);
3418       Объявляет — static constexpr bool bUseUEHandyness = true;
3419       Объявляет — const FQuat Delta = AnimationCore::QuatFromEuler(DeltaRot, GetRotationContext().RotationOrder, bUseUEHandyness);
3421       Вызывает ApplyRotateDelta(Delta)
3422       Записывает в InteractionCurrAngle значение HitAngle
3425       Если (GizmoLocals::bDebugDraw)
3427         Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
3428         Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3429         Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
3432     Выходит из ближайшего цикла или switch — break;
3434   Ветка default
3435     Вызывает ensure(false)
3436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033794"></a>

## UTransformGizmo::OnClickPressScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3440 · function

```
void UTransformGizmo::OnClickPressScreenSpaceRotate(const FInputDeviceRay & InPressPos)
```

AST · строки 3440–3486

```
3442 Вызывает check(GizmoViewContext)
3444 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
3445 Записывает в InteractionPlanarNormal значение -GizmoViewContext->GetViewDirection()
3446 Записывает в InteractionPlanarAxisX значение GizmoViewContext->GetViewUp()
3447 Записывает в InteractionPlanarAxisY значение GizmoViewContext->GetViewRight()
3448 Вызывает SetInteractionAxisList(EAxisList::Screen)
3450 Записывает в bTrySwitchingToNormalPull значение false
3451 Записывает в bInInteraction значение false
3452 Записывает в DebugData.bDebugRotate значение false
3454 Если (bIndirectManipulation)
3456   Записывает в InteractionScreenAxisDirection значение GetScreenRotateAxisDir(InPressPos)
3457   Записывает в InteractionScreenStartPos значение InteractionScreenCurrPos = InPressPos.ScreenPosition
3458   Записывает в bTrySwitchingToNormalPull значение true
3459   Записывает в DebugData.bDebugRotate значение true
3461 Иначе
3463   Объявляет — FVector::FReal HitDepth;
3464   Если (!GetRayParamIntersectionWithInteractionPlane(InPressPos, HitDepth))
3466     Завершает вызов без значения
3468   Объявляет — const FVector HitPoint = InPressPos.WorldRay.Origin + InPressPos.WorldRay.Direction * HitDepth;
3469   Записывает в InteractionStartAngle значение GizmoMath::ComputeAngleInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY)
3471   Записывает в InteractionCurrAngle значение InteractionStartAngle
3474   Если (GizmoLocals::bDebugDraw)
3476     Вызывает DebugData.InteractionStart.SetLocation(HitPoint)
3477     Записывает в DebugData.InteractionAngleStart значение InteractionStartAngle
3478     Записывает в DebugData.InteractionAngleCurrent значение InteractionCurrAngle
3479     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
3480     Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3484 Записывает в bInInteraction значение true
3485 Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033795"></a>

## UTransformGizmo::OnClickDragScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3488 · function

```
void UTransformGizmo::OnClickDragScreenSpaceRotate(const FInputDeviceRay & InDragPos)
```

AST · строки 3488–3552

```
3490 Вызывает check(GizmoViewContext)
3492 Если (bIndirectManipulation)
3494   Объявляет — FVector2D DragDir = InDragPos.ScreenPosition - InteractionScreenCurrPos;
3496   Если (bTrySwitchingToNormalPull)
3498     Объявляет — const double DotTangent = FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir);
3499     Объявляет — const double DotNormal = FVector2D::DotProduct(NormalProjectionToRemove, DragDir);
3500     Если (FMath::Abs(DotNormal) > FMath::Abs(DotTangent))
3502       Вызывает ::Swap(NormalProjectionToRemove, InteractionScreenAxisDirection)
3503       Вызывает ::Swap(DebugData.DebugDirection, DebugData.DebugNormalRemoved)
3504       Обновляет InteractionScreenAxisDirection операцией *= с FMath::Sign(DotTangent) * FMath::Sign(DotNormal)
3506     Записывает в bTrySwitchingToNormalPull значение false
3509   Объявляет — const FVector2D DragDirToRemove = NormalProjectionToRemove * FVector2D::DotProduct(DragDir, NormalProjectionToRemove);
3510   Обновляет DragDir операцией -= с DragDirToRemove
3512   Объявляет — double DeltaAngle = FMath::DegreesToRadians(FVector2D::DotProduct(InteractionScreenAxisDirection, DragDir));
3513   Вызывает SnapRotateAngleDelta(DeltaAngle)
3515   Объявляет — const FQuat DeltaRotAxis(InteractionPlanarNormal, DeltaAngle);
3517   Вызывает ApplyRotateDelta(DeltaRotAxis)
3519   Записывает в InteractionScreenCurrPos значение InDragPos.ScreenPosition
3521   Завершает вызов без значения
3524 Объявляет — FVector::FReal HitDepth;
3525 Если (GetRayParamIntersectionWithInteractionPlane(InDragPos, HitDepth))
3527   Объявляет — const FVector HitPoint = InDragPos.WorldRay.Origin + InDragPos.WorldRay.Direction * HitDepth;
3528   Объявляет — double HitAngle = GizmoMath::ComputeAngleInPlane(HitPoint, InteractionPlanarOrigin, InteractionPlanarNormal, InteractionPlanarAxisX, InteractionPlanarAxisY);
3531   Объявляет — double HitAngleDelta = HitAngle - InteractionCurrAngle;
3532   Вызывает SnapRotateAngleDelta(HitAngleDelta)
3535   Записывает в HitAngle значение InteractionCurrAngle + HitAngleDelta
3537   Объявляет — const FQuat Delta = ComputeAngularRotateDelta(InteractionCurrAngle, HitAngle);
3539   Вызывает ApplyRotateDelta(Delta)
3541   Записывает в InteractionCurrAngle значение HitAngle
3544   Если (GizmoLocals::bDebugDraw)
3547     Вызывает DebugData.InteractionCurrent.SetLocation(HitPoint)
3548     Обновляет DebugData.InteractionAngleCurrent операцией += с FMath::FindDeltaAngleRadians(DebugData.InteractionAngleCurrent, HitAngle)
3549     Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
```

<a id="sym-1033796"></a>

## UTransformGizmo::ComputeAngularRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3554 · function

```
FQuat UTransformGizmo::ComputeAngularRotateDelta(FQuat::FReal InStartAngle,FQuat::FReal InEndAngle)
```

AST · строки 3554–3558

```
3556 Объявляет — const FQuat::FReal DeltaAngle = InEndAngle - InStartAngle;
3557 Возвращает FQuat(InteractionPlanarNormal, DeltaAngle)
```

<a id="sym-1033797"></a>

## UTransformGizmo::OnClickReleaseScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3560 · function

```
void UTransformGizmo::OnClickReleaseScreenSpaceRotate(const FInputDeviceRay & InReleasePos)
```

AST · строки 3560–3565

```
3562 Записывает в bInInteraction значение false
3563 Записывает в DebugData.bDebugRotate значение false
3564 Записывает в bTrySwitchingToNormalPull значение false
```

<a id="sym-1033798"></a>

## ArcBallLocals::GetSphereAndHyperbolicProjection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3573 · function

```
bool ArcBallLocals::GetSphereAndHyperbolicProjection(const FVector & SphereOrigin,const double SphereRadius,const FVector & RayOrigin,const FVector & RayDirection,const UGizmoViewContext & ViewContext,FVector & OutProjection)
```

AST · строки 3573–3615

```
3581 Объявляет — const FVector CircleNormal = -ViewContext.GetViewDirection();
3584 Если (FMath::IsNearlyZero(FVector::DotProduct(CircleNormal, RayDirection)))
3586   Возвращает false
3589 Объявляет — const FPlane Plane(SphereOrigin, CircleNormal);
3590 Объявляет — const double Param = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
3592 Если (Param < 0)
3594   Возвращает false
3597 Объявляет — const FVector HitPoint = RayOrigin + RayDirection * Param;
3598 Объявляет — FVector Offset = HitPoint - SphereOrigin;
3601 Объявляет — FVector OffsetProjection = ViewContext.ViewMatrices.GetInvViewMatrix().InverseTransformVector(Offset);
3603 Объявляет — const double OffsetSquared = Offset.SizeSquared();
3604 Объявляет — const double CircleRadiusSquared = SphereRadius * SphereRadius;
3606 Записывает в OffsetProjection.Z значение (OffsetSquared <= CircleRadiusSquared * 0.5) ? -FMath::Sqrt(CircleRadiusSquared - OffsetSquared) : // spherical projection -CircleRadiusSquared * 0.5 / Offset.Length()
3611 Записывает в Offset значение ViewContext.ViewMatrices.GetInvViewMatrix().TransformVector(OffsetProjection)
3612 Записывает в OutProjection значение SphereOrigin + Offset
3614 Возвращает true
```

<a id="sym-1033799"></a>

## UTransformGizmo::OnClickPressArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3618 · function

```
void UTransformGizmo::OnClickPressArcBallRotate(const FInputDeviceRay & PressPos)
```

AST · строки 3618–3684

```
3620 Если (bGimbalRotationMode)
3623   Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
3624   Записывает в bInInteraction значение false
3625   Завершает вызов без значения
3628 Вызывает check(GizmoViewContext)
3630 Объявляет — const FVector& RayOrigin = PressPos.WorldRay.Origin;
3631 Объявляет — const FVector& RayDir = PressPos.WorldRay.Direction;
3632 Объявляет — const double SphereRadius = GetWorldRadius(Style.RotateArcballSphereRadius);
3634 Записывает в StartRotation значение CurrentRotation = CurrentTransform.GetRotation()
3635 Записывает в InteractionPlanarOrigin значение CurrentTransform.GetLocation()
3636 Записывает в InteractionPlanarNormal значение -GizmoViewContext->GetViewDirection()
3637 Записывает в InteractionPlanarAxisX значение GizmoViewContext->GetViewUp()
3638 Записывает в InteractionPlanarAxisY значение GizmoViewContext->GetViewRight()
3639 Вызывает SetInteractionAxisList(EAxisList::XYZ)
3641 Объявляет — auto NeedsInteraction = [&]() { const bool bIntersect = IntersectionUtil::RaySphereTest(RayOrigin, RayDir, InteractionPlanarOrigin, SphereRadius); if (bIntersect) { return true; } if (bIndirectManipulation) { // change the arc ball center in indirect manipulation if we didn't hit the sphere FVector::FReal HitDepth; if (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth)) { InteractionPlanarOrigin = PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth; return true; } } return false; };
3663 Если (NeedsInteraction())
3666   Вызывает ArcBallLocals::GetSphereAndHyperbolicProjection( InteractionPlanarOrigin, SphereRadius, RayOrigin, RayDir, *GizmoViewContext, InteractionArcBallStartPoint)
3671   Если (GizmoLocals::bDebugDraw)
3673     Вызывает DebugData.TransformStart.SetLocation(InteractionPlanarOrigin)
3674     Вызывает DebugData.InteractionStart.SetLocation(InteractionArcBallStartPoint)
3675     Вызывает DebugData.InteractionCurrent.SetLocation(InteractionArcBallStartPoint)
3676     Записывает в DebugData.InteractionPlaneNormal значение InteractionPlanarNormal
3677     Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3680   Записывает в bInInteraction значение true
3682   Вызывает SetModeLastHitPart(EGizmoTransformMode::Rotate, LastHitPart)
```

<a id="sym-1033800"></a>

## UTransformGizmo::OnClickPressArcBallRotate::__anon8c600a571f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3642 · function

```
UTransformGizmo::OnClickPressArcBallRotate::__anon8c600a571f02()
```

Лямбда AST · строки 3642–3661

```
3641 Захват лямбды — [&]
3643 Объявляет — const bool bIntersect = IntersectionUtil::RaySphereTest(RayOrigin, RayDir, InteractionPlanarOrigin, SphereRadius);
3644 Если (bIntersect)
3646   Возвращает true
3649 Если (bIndirectManipulation)
3652   Объявляет — FVector::FReal HitDepth;
3653   Если (GetRayParamIntersectionWithInteractionPlane(PressPos, HitDepth))
3655     Записывает в InteractionPlanarOrigin значение PressPos.WorldRay.Origin + PressPos.WorldRay.Direction * HitDepth
3656     Возвращает true
3660 Возвращает false
```

<a id="sym-1033801"></a>

## UTransformGizmo::OnClickDragArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3686 · function

```
void UTransformGizmo::OnClickDragArcBallRotate(const FInputDeviceRay & DragPos)
```

AST · строки 3686–3727

```
3688 Объявляет — const FVector& RayOrigin = DragPos.WorldRay.Origin;
3689 Объявляет — const FVector& RayDir = DragPos.WorldRay.Direction;
3690 Объявляет — const float SphereRadius = GetWorldRadius(Style.RotateArcballSphereRadius);
3693 Вызывает ArcBallLocals::GetSphereAndHyperbolicProjection( InteractionPlanarOrigin, SphereRadius, RayOrigin, RayDir, *GizmoViewContext, InteractionArcBallCurrPoint)
3697 Если ((InteractionArcBallCurrPoint-InteractionArcBallStartPoint).Length() <= 0.0)
3699   Завершает вызов без значения
3703 Объявляет — const FVector Axis1 = (InteractionArcBallCurrPoint - InteractionPlanarOrigin).GetSafeNormal();
3704 Объявляет — const FVector Axis0 = (InteractionArcBallStartPoint - InteractionPlanarOrigin).GetSafeNormal();
3706 Объявляет — const FQuat DeltaQ = FQuat::FindBetweenNormals(Axis0, Axis1);
3709 Объявляет — const FQuat FinalRotation = DeltaQ * StartRotation;
3710 Объявляет — const FQuat InvCurrentRot = CurrentRotation.Inverse();
3712 Объявляет — FQuat DeltaRot = (FinalRotation * InvCurrentRot).GetNormalized();
3713 Если (!DeltaRot.IsIdentity())
3715   Вызывает SnapRotateDelta(DeltaRot)
3716   Вызывает ApplyRotateDelta(DeltaRot)
3717   Записывает в CurrentRotation значение DeltaRot * CurrentRotation
3721 Если (GizmoLocals::bDebugDraw)
3723   Вызывает DebugData.InteractionCurrent.SetLocation(InteractionArcBallCurrPoint)
3724   Записывает в DebugData.InteractionRadius значение FVector::Distance(DebugData.TransformStart.GetLocation(), DebugData.InteractionCurrent.GetLocation())
3725   Записывает в DebugData.InteractionPlaneNormal значение FVector::CrossProduct(Axis1, Axis0)
```

<a id="sym-1033802"></a>

## UTransformGizmo::OnClickReleaseArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3729 · function

```
void UTransformGizmo::OnClickReleaseArcBallRotate(const FInputDeviceRay & ReleasePos)
```

Выполняет присваивание bInInteraction из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3729–3732

```
3731 Записывает в bInInteraction значение false
```

<a id="sym-1033803"></a>

## UTransformGizmo::GetWorldRadius

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3734 · function

```
float UTransformGizmo::GetWorldRadius(const float InRadius) const
```

AST · строки 3734–3739

```
3736 Объявляет — const float PixelToWorldScale = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, CurrentTransform.GetLocation(), true);
3737 Объявляет — const float GizmoScale = TransformGizmoSource ? TransformGizmoSource->GetGizmoScale() : 1.0f;
3738 Возвращает InRadius * GetSizeCoefficient() * PixelToWorldScale * GizmoScale
```

<a id="sym-1033804"></a>

## UTransformGizmo::GetSizeCoefficient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3741 · function

```
float UTransformGizmo::GetSizeCoefficient() const
```

AST · строки 3741–3744

```
3743 Возвращает CustomizationFunction ? CustomizationFunction().SizeCoefficient : 1.5f
```

<a id="sym-1033805"></a>

## UTransformGizmo::GetScreenProjectedAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3746 · function

```
FVector2D UTransformGizmo::GetScreenProjectedAxis(const UGizmoViewContext * View,const FVector & InLocalAxis,const FTransform & InLocalToWorld)
```

AST · строки 3746–3772

```
3748 Объявляет — FVector2D Origin;
3749 Объявляет — FVector2D AxisEnd;
3750 Объявляет — const FVector WorldOrigin = InLocalToWorld.GetTranslation();
3751 Объявляет — const FVector WorldAxisEnd = WorldOrigin + InLocalToWorld.TransformVectorNoScale(InLocalAxis * 64.0);
3753 Если (View->ScreenToPixel(View->WorldToScreen(WorldOrigin), Origin) && View->ScreenToPixel(View->WorldToScreen(WorldAxisEnd), AxisEnd))
3757   Возвращает (AxisEnd - Origin).GetSafeNormal()
3762 Объявляет — const FMatrix InvViewMatrix = View->ViewMatrices.GetInvViewMatrix();
3763 Объявляет — const FVector ViewLocation = InvViewMatrix.GetOrigin();
3764 Объявляет — const FVector ViewDirection = InvViewMatrix.GetUnitAxis(EAxis::Z);
3765 Объявляет — const FVector Offset = ViewDirection * (FVector::DotProduct(ViewLocation - WorldOrigin, ViewDirection) + 100.0f);
3766 Объявляет — const FVector AdjustedWidgetOrigin = WorldOrigin + Offset;
3767 Объявляет — const FVector AdjustedWidgetAxisEnd = WorldAxisEnd + Offset;
3769 Вызывает View->ScreenToPixel(View->WorldToScreen(AdjustedWidgetOrigin), Origin)
3770 Вызывает View->ScreenToPixel(View->WorldToScreen(AdjustedWidgetAxisEnd), AxisEnd)
3771 Возвращает -(AxisEnd - Origin).GetSafeNormal()
```

<a id="sym-1033806"></a>

## UTransformGizmo::ApplyTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3774 · function

```
void UTransformGizmo::ApplyTranslateDelta(const FVector & InTranslateDelta)
```

AST · строки 3774–3778

```
3776 Вызывает CurrentTransform.AddToTranslation(InTranslateDelta)
3777 Вызывает ActiveTarget->SetTransform(CurrentTransform)
```

<a id="sym-1033807"></a>

## UTransformGizmo::ApplyRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3780 · function

```
void UTransformGizmo::ApplyRotateDelta(const FQuat & InRotateDelta)
```

AST · строки 3780–3786

```
3783 Объявляет — const FQuat NewRotation = InRotateDelta * CurrentTransform.GetRotation();
3784 Вызывает CurrentTransform.SetRotation(NewRotation)
3785 Вызывает ActiveTarget->SetTransform(CurrentTransform)
```

<a id="sym-1033808"></a>

## UTransformGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3788 · function

```
void UTransformGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

AST · строки 3788–3794

```
3790 Объявляет — const FVector StartScale = CurrentTransform.GetScale3D();
3791 Объявляет — const FVector NewScale = StartScale + InScaleDelta;
3792 Вызывает CurrentTransform.SetScale3D(NewScale)
3793 Вызывает ActiveTarget->SetTransform(CurrentTransform)
```

<a id="sym-1033809"></a>

## UTransformGizmo::OnPreCanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3796 · function

```
FOnGizmoInteraction & UTransformGizmo::OnPreCanInteract()
```

Границы Ctags · строки 3796–3799

```
3798 Возвращает OnPreCanInteractDelegate
```

<a id="sym-1033810"></a>

## UTransformGizmo::OnPostInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmo.cpp, строка 3801 · function

```
FOnGizmoInteraction & UTransformGizmo::OnPostInteraction()
```

Границы Ctags · строки 3801–3804

```
3803 Возвращает OnPostInteractionDelegate
```

<a id="sym-1033811"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 9 · function

```
ETransformGizmoPartIdentifier UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetLastHitPart(const UTransformGizmo & InGizmo) const
```

AST · строки 9–12

```
11 Возвращает InGizmo.LastHitPart
```

<a id="sym-1033812"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::IsPartSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 14 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::IsPartSelected(const UTransformGizmo & InGizmo,const ETransformGizmoPartIdentifier InPartId) const
```

AST · строки 14–22

```
16 Если (InGizmo.GizmoElementRoot)
18   Возвращает InGizmo.GizmoElementRoot->GetPartInteractionState(static_cast<uint32>(InPartId)) == EGizmoElementInteractionState::Selected
21 Возвращает false
```

<a id="sym-1033813"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 24 · function

```
FTransform UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetGizmoTransform(const UTransformGizmo & InGizmo) const
```

Возвращает результат InGizmo.GetGizmoTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает InGizmo.GetGizmoTransform()
```

<a id="sym-1033814"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetHitTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 29 · function

```
UGizmoElementHitMultiTarget * UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetHitTarget(const UTransformGizmo & InGizmo) const
```

AST · строки 29–32

```
31 Возвращает InGizmo.HitTarget
```

<a id="sym-1033815"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetCurrentMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 34 · function

```
EGizmoTransformMode UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetCurrentMode(const UTransformGizmo & InGizmo) const
```

AST · строки 34–37

```
36 Возвращает InGizmo.CurrentMode
```

<a id="sym-1033816"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetScreenProjectedDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/TransformGizmoAccessor.cpp, строка 39 · function

```
FVector2D UE::Editor::InteractiveToolsFramework::FTransformGizmoAccessor::GetScreenProjectedDirection(const UTransformGizmo & InGizmo,const FVector & InLocalAxis) const
```

AST · строки 39–47

```
41 Если (!ensure(InGizmo.GizmoViewContext))
43   Возвращает FVector2D::ZeroVector
46 Возвращает InGizmo.GetScreenProjectedAxis(InGizmo.GizmoViewContext, InLocalAxis, InGizmo.CurrentTransform)
```

<a id="sym-1033817"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 12 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION SLATE_IMPLEMENT_WIDGET(SGizmoCursor)
```

Границы Ctags · строки 12–17

```
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Size, EInvalidateWidgetReason::Layout)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Rotation, EInvalidateWidgetReason::Layout)
```

<a id="sym-1033818"></a>

## SGizmoCursor::SGizmoCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 19 · function

```
SGizmoCursor::SGizmoCursor()
```

AST · строки 19–23

```
20 Инициализирует — : Size(*this, FSlateApplication::Get().GetCursorSize()) , Rotation(*this, 0.0f)
22 Пустое тело функции.
```

<a id="sym-1033819"></a>

## SGizmoCursor::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 25 · function

```
void SGizmoCursor::Construct(const FArguments & InArgs)
```

AST · строки 25–39

```
27 Вызывает Size.Assign(*this, InArgs._Size)
28 Вызывает Rotation.Assign(*this, InArgs._Rotation)
30 Операция — ChildSlot [ SNew(SImage) .ColorAndOpacity(InArgs._ColorAndOpacity.IsSet() ? InArgs._ColorAndOpacity : FLinearColor::White) .DesiredSizeOverride(this, &SGizmoCursor::GetSizeOverride) .RenderTransformPivot(FVector2D(0.5f, 0.5f)) .RenderTransform(this, &SGizmoCursor::GetImageTransform) .Image(InArgs._Image.IsSet() ? InArgs._Image : FAppStyle::GetBrush("EditorViewport.Cursor")) ]
```

<a id="sym-1033820"></a>

## SGizmoCursor::AddReferencedObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 41 · function

```
void SGizmoCursor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-1033821"></a>

## SGizmoCursor::GetReferencerName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 46 · function

```
FString SGizmoCursor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGizmoCursor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает TEXT("SGizmoCursor")
```

<a id="sym-1033822"></a>

## SGizmoCursor::SetSize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 51 · function

```
void SGizmoCursor::SetSize(const FVector2f & InSize)
```

Передаёт управление Size.Set с аргументами *this, InSize. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Size.Set(*this, InSize)
```

<a id="sym-1033823"></a>

## SGizmoCursor::GetSizeOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 56 · function

```
TOptional<FVector2D> SGizmoCursor::GetSizeOverride() const
```

AST · строки 56–59

```
58 Возвращает FVector2D(Size.Get())
```

<a id="sym-1033824"></a>

## SGizmoCursor::GetImageTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.cpp, строка 61 · function

```
TOptional<FSlateRenderTransform> SGizmoCursor::GetImageTransform() const
```

AST · строки 61–64

```
63 Возвращает FSlateRenderTransform(FQuat2D(Rotation.Get()))
```

<a id="sym-1033825"></a>

## SGizmoCursor::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 23 · function

```
SGizmoCursor::SLATE_BEGIN_ARGS(SGizmoCursor)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1033826"></a>

## SGizmoCursor::SLATE_ATTRIBUTE

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 26 · prototype

```
SGizmoCursor::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Image resource
```

<a id="sym-1033827"></a>

## SGizmoCursor::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 41 · prototype

```
void SGizmoCursor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033819)

Комментарий исходника

```
Constructs the cursor widget from the provided Slate arguments.
```

<a id="sym-1033828"></a>

## SGizmoCursor::AddReferencedObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 44 · prototype

```
void SGizmoCursor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033820)

Комментарий исходника

```
Reports various uobjects to the garbage collector so it is not collected while this widget is alive.
```

<a id="sym-1033829"></a>

## SGizmoCursor::GetReferencerName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 47 · prototype

```
FString SGizmoCursor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033821)

Комментарий исходника

```
Returns the name of this referencer for GC debugging and logging.
```

<a id="sym-1033830"></a>

## SGizmoCursor::SetSize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 50 · prototype

```
void SGizmoCursor::SetSize(const FVector2f & InSize)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033822)

Комментарий исходника

```
Sets the size of the cursor widget. This will overwrite any attribute binding present.
```

<a id="sym-1033831"></a>

## SGizmoCursor::GetSizeOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 54 · prototype

```
TOptional<FVector2D> SGizmoCursor::GetSizeOverride() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033823)

Комментарий исходника

```
Returns the desired size override for the cursor widget, or empty to use default sizing.
```

<a id="sym-1033832"></a>

## SGizmoCursor::GetImageTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoCursor.h, строка 57 · prototype

```
TOptional<FSlateRenderTransform> SGizmoCursor::GetImageTransform() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033824)

Комментарий исходника

```
Returns the render transform (rotation) to apply to the cursor image, or empty for no transform.
```

<a id="sym-1033833"></a>

## UE::Editor::InteractiveToolsFramework::SGizmoElementValue::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoElementValue.cpp, строка 17 · function

```
void UE::Editor::InteractiveToolsFramework::SGizmoElementValue::Construct(const FArguments & InArgs)
```

AST · строки 17–57

```
21 Объявляет — constexpr float Height = 28.0f;
22 Объявляет — constexpr float MinWidth = 80.0f;
24 Объявляет — const FSlateColor DefaultBackgroundColor = FSlateColor(FLinearColor::Black.CopyWithNewOpacity(0.65f));
26 Объявляет — TAttribute<FSlateColor> BackgroundColorAndOpacity = InArgs._BackgroundColorAndOpacity.IsSet() ? InArgs._BackgroundColorAndOpacity : DefaultBackgroundColor;
31 Записывает в RoundedBoxBrush значение MakeShared<FSlateRoundedBoxBrush>(FStyleColors::White, 4.0f)
33 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex(0) // Default to label + SWidgetSwitcher::Slot() [ SNew(SBox) .MinDesiredWidth(MinWidth) .HeightOverride(Height) [ SNew(SBorder) .BorderImage(RoundedBoxBrush.Get()) .BorderBackgroundColor(BackgroundColorAndOpacity) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._Text) .ColorAndOpacity(FSlateColor(FLinearColor::White)) ] ] ] ]
```

<a id="sym-1033834"></a>

## UE::Editor::InteractiveToolsFramework::SGizmoElementValue::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoElementValue.h, строка 17 · function

```
UE::Editor::InteractiveToolsFramework::SGizmoElementValue::SLATE_BEGIN_ARGS(SGizmoElementValue)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1033835"></a>

## UE::Editor::InteractiveToolsFramework::SGizmoElementValue::SLATE_ATTRIBUTE

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorGizmos/Widgets/SGizmoElementValue.h, строка 19 · prototype

```
UE::Editor::InteractiveToolsFramework::SGizmoElementValue::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1033836"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorInteractiveGizmoManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033837"></a>

## UEditorInteractiveGizmoManager::UsesNewTRSGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 45 · function

```
bool UEditorInteractiveGizmoManager::UsesNewTRSGizmos()
```

AST · строки 45–48

```
47 Возвращает GetTransformGizmoVersion() >= 1
```

<a id="sym-1033838"></a>

## UEditorInteractiveGizmoManager::SetUsesNewTRSGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 50 · function

```
void UEditorInteractiveGizmoManager::SetUsesNewTRSGizmos(const bool bUseNewTRSGizmos)
```

AST · строки 50–55

```
52 Объявляет — constexpr int32 LegacyGizmoVersion = 0;
53 Объявляет — constexpr int32 NewGizmoVersion = 2;
54 Вызывает SetTransformGizmoVersion(bUseNewTRSGizmos ? NewGizmoVersion : LegacyGizmoVersion)
```

<a id="sym-1033839"></a>

## UEditorInteractiveGizmoManager::GetTransformGizmoVersion

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 57 · function

```
int32 UEditorInteractiveGizmoManager::GetTransformGizmoVersion()
```

AST · строки 57–73

```
59 Если (const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>())
61   Если (Settings->UsesNewTRSGizmo())
63     Возвращает 2
66   Если (Settings->UsesExperimentalGizmo())
68     Возвращает 1
72 Возвращает 0
```

<a id="sym-1033840"></a>

## UEditorInteractiveGizmoManager::SetTransformGizmoVersion

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 75 · function

```
void UEditorInteractiveGizmoManager::SetTransformGizmoVersion(const int32 InVersion)
```

AST · строки 75–110

```
77 Если (GetTransformGizmoVersion() == InVersion)
79   Завершает вызов без значения
82 Если (!FMath::IsWithinInclusive(InVersion, 0, 2))
84   Вызывает UE_LOGF(LogEditorInteractiveGizmoManager, Error, "Invalid GizmoVersion %d, expected value between 0 and 2 inclusive. No changes applied.", InVersion)
85   Завершает вызов без значения
88 Если (UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>())
90   Объявляет — const bool bUseExperimentalGizmo = InVersion == 1;
91   Объявляет — const bool bUseNew58Gizmo = InVersion == 2;
95   Объявляет — const bool bFromExperimentalToNew = GetTransformGizmoVersion() == 1 && bUseNew58Gizmo;
97   Если (bFromExperimentalToNew)
99     Вызывает Settings->SetUseExperimentalGizmo(bUseExperimentalGizmo)
100     Вызывает Settings->SetUseNewTRSGizmo(bUseNew58Gizmo)
102   Иначе
104     Вызывает Settings->SetUseNewTRSGizmo(bUseNew58Gizmo)
105     Вызывает Settings->SetUseExperimentalGizmo(bUseExperimentalGizmo)
```

<a id="sym-1033841"></a>

## UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 112 · function

```
UEditorInteractiveGizmoManager::FOnUsesNewTRSGizmosChanged & UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate()
```

Границы Ctags · строки 112–115

```
114 Возвращает GizmoManagerLocals::OnUsesNewTRSGizmosChanged
```

<a id="sym-1033842"></a>

## UEditorInteractiveGizmoManager::SetGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 117 · function

```
void UEditorInteractiveGizmoManager::SetGizmosParameters(const FGizmosParameters & InParameters)
```

AST · строки 117–123

```
119 Если (UTransformGizmoEditorSettings* const TransformGizmoEditorSettings = GetMutableDefault<UTransformGizmoEditorSettings>())
121   Вызывает TransformGizmoEditorSettings->SetGizmosParameters(InParameters)
```

<a id="sym-1033843"></a>

## UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 125 · function

```
UEditorInteractiveGizmoManager::FOnGizmosParametersChanged & UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate()
```

Границы Ctags · строки 125–128

```
127 Возвращает GizmoManagerLocals::OnGizmosParametersChanged
```

<a id="sym-1033844"></a>

## UEditorInteractiveGizmoManager::GetDefaultGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 130 · function

```
const TOptional<FGizmosParameters> & UEditorInteractiveGizmoManager::GetDefaultGizmosParameters()
```

Границы Ctags · строки 130–139

```
132 Если (const UTransformGizmoEditorSettings* TransformGizmoEditorSettings = GetDefault<UTransformGizmoEditorSettings>())
134   Записывает в GizmoManagerLocals::OptDefaultParameters значение TransformGizmoEditorSettings->GizmosParameters
137 Объявляет — static TOptional<FGizmosParameters> Invalid;
138 Возвращает GizmoManagerLocals::OptDefaultParameters.IsSet() ? GizmoManagerLocals::OptDefaultParameters : Invalid
```

<a id="sym-1033845"></a>

## UEditorInteractiveGizmoManager::IsExplicitModeEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 141 · function

```
bool UEditorInteractiveGizmoManager::IsExplicitModeEnabled()
```

AST · строки 141–144

```
143 Возвращает GetDefaultGizmosParameters().IsSet() ? GetDefaultGizmosParameters()->bEnableExplicit : false
```

<a id="sym-1033846"></a>

## UEditorInteractiveGizmoManager::UEditorInteractiveGizmoManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 146 · function

```
UEditorInteractiveGizmoManager::UEditorInteractiveGizmoManager()
```

AST · строки 146–150

```
148 Записывает в Registry значение NewObject<UEditorInteractiveGizmoRegistry>()
149 Записывает в bShowEditorGizmos значение UsesNewTRSGizmos()
```

<a id="sym-1033847"></a>

## UEditorInteractiveGizmoManager::InitializeWithEditorModeManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 153 · function

```
void UEditorInteractiveGizmoManager::InitializeWithEditorModeManager(IToolsContextQueriesAPI * QueriesAPIIn,IToolsContextTransactionsAPI * TransactionsAPIIn,UInputRouter * InputRouterIn,FEditorModeTools * InEditorModeManager)
```

AST · строки 153–163

```
155 Вызывает Super::Initialize(QueriesAPIIn, TransactionsAPIIn, InputRouterIn)
156 Записывает в EditorModeManager значение InEditorModeManager
158 Если (UModeManagerInteractiveToolsContext* InteractiveToolsContext = EditorModeManager->GetInteractiveToolsContext())
161   Вызывает UE::Editor::Gizmos::RegisterSceneSnappingManager(InteractiveToolsContext)
```

<a id="sym-1033848"></a>

## UEditorInteractiveGizmoManager::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 165 · function

```
void UEditorInteractiveGizmoManager::Shutdown()
```

AST · строки 165–183

```
170 Если (EditorModeManager)
172   Если (UModeManagerInteractiveToolsContext* InteractiveToolsContext = EditorModeManager->GetInteractiveToolsContext())
174     Если (InteractiveToolsContext->GizmoManager == this)
176       Вызывает UE::Editor::Gizmos::DeregisterSceneSnappingManager(InteractiveToolsContext)
181 Вызывает Registry->Shutdown()
182 Вызывает Super::Shutdown()
```

<a id="sym-1033849"></a>

## UEditorInteractiveGizmoManager::RegisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 185 · function

```
void UEditorInteractiveGizmoManager::RegisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 185–189

```
187 Вызывает check(Registry)
188 Вызывает Registry->RegisterEditorGizmoType(InGizmoCategory, InGizmoBuilder)
```

<a id="sym-1033850"></a>

## UEditorInteractiveGizmoManager::DeregisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 191 · function

```
void UEditorInteractiveGizmoManager::DeregisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 191–195

```
193 Вызывает check(Registry)
194 Вызывает Registry->DeregisterEditorGizmoType(InGizmoCategory, InGizmoBuilder)
```

<a id="sym-1033851"></a>

## UEditorInteractiveGizmoManager::GetQualifiedEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 197 · function

```
void UEditorInteractiveGizmoManager::GetQualifiedEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

AST · строки 197–212

```
199 Вызывает check(Registry)
200 Вызывает Registry->GetQualifiedEditorGizmoBuilders(InGizmoCategory, InToolBuilderState, InFoundBuilders)
202 Объявляет — FEditorGizmoTypePriority FoundPriority = 0;
204 Если (!bSearchLocalBuildersOnly)
206   Объявляет — UEditorInteractiveGizmoSubsystem* GizmoSubsystem = GEditor->GetEditorSubsystem<UEditorInteractiveGizmoSubsystem>();
207   Если (ensure(GizmoSubsystem))
209     Вызывает GizmoSubsystem->GetQualifiedGlobalEditorGizmoBuilders(InGizmoCategory, InToolBuilderState, InFoundBuilders)
```

<a id="sym-1033852"></a>

## UEditorInteractiveGizmoManager::FindDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 214 · function

```
UTransformGizmo * UEditorInteractiveGizmoManager::FindDefaultTransformGizmo() const
```

AST · строки 214–217

```
216 Возвращает Cast<UTransformGizmo>( FindGizmoByInstanceIdentifier(TransformInstanceIdentifier()) )
```

<a id="sym-1033853"></a>

## UEditorInteractiveGizmoManager::DestroyEditorGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 219 · function

```
bool UEditorInteractiveGizmoManager::DestroyEditorGizmo(UInteractiveGizmo * Gizmo)
```

AST · строки 219–238

```
221 Объявляет — auto Pred = [Gizmo](const FActiveEditorGizmo& ActiveEditorGizmo) {return ActiveEditorGizmo.Gizmo == Gizmo; };
222 Если (!ensure(ActiveEditorGizmos.FindByPredicate(Pred)))
224   Возвращает false
227 Вызывает OnGizmosParametersChangedDelegate().RemoveAll(Gizmo)
229 Вызывает InputRouter->DeregisterSource(Gizmo)
231 Вызывает Gizmo->Shutdown()
233 Вызывает ActiveEditorGizmos.RemoveAll(Pred)
235 Вызывает PostInvalidation()
237 Возвращает true
```

<a id="sym-1033854"></a>

## UEditorInteractiveGizmoManager::DestroyEditorGizmo::__anone3a7b52c0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 221 · function

```
UEditorInteractiveGizmoManager::DestroyEditorGizmo::__anone3a7b52c0102(const FActiveEditorGizmo& ActiveEditorGizmo)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [Gizmo]
221 Возвращает ActiveEditorGizmo.Gizmo == Gizmo
```

<a id="sym-1033855"></a>

## UEditorInteractiveGizmoManager::DestroyAllEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 240 · function

```
void UEditorInteractiveGizmoManager::DestroyAllEditorGizmos()
```

AST · строки 240–254

```
242 Цикл — for (int i = 0; i < ActiveEditorGizmos.Num(); i++)
244   Объявляет — UInteractiveGizmo* Gizmo = ActiveEditorGizmos[i].Gizmo;
245   Если (ensure(Gizmo))
247     Вызывает DestroyEditorGizmo(Gizmo)
251 Вызывает ActiveEditorGizmos.Reset()
253 Вызывает PostInvalidation()
```

<a id="sym-1033856"></a>

## UEditorInteractiveGizmoManager::CreateGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 256 · function

```
UInteractiveGizmo * UEditorInteractiveGizmoManager::CreateGizmo(const FString & BuilderIdentifier,const FString & InstanceIdentifier,void * Owner)
```

AST · строки 256–285

```
258 Если (BuilderIdentifier == TransformBuilderIdentifier() && InstanceIdentifier == TransformInstanceIdentifier())
261   Если (UTransformGizmo* ExistingGizmo = FindDefaultTransformGizmo())
263     Возвращает ExistingGizmo
267   Объявляет — UInteractiveGizmo* NewGizmo = Super::CreateGizmo(BuilderIdentifier, InstanceIdentifier, Owner);
268   Если (!NewGizmo)
270     Возвращает nullptr
273   Если (IEditorInteractiveGizmoSelectionBuilder* SelectionBuilder = Cast<IEditorInteractiveGizmoSelectionBuilder>(GizmoBuilders[BuilderIdentifier]))
275     Объявляет — FToolBuilderState CurrentSceneState;
276     Вызывает QueriesAPI->GetCurrentSelectionState(CurrentSceneState)
278     Вызывает SelectionBuilder->UpdateGizmoForSelection(NewGizmo, CurrentSceneState)
281   Возвращает NewGizmo
284 Возвращает Super::CreateGizmo(BuilderIdentifier, InstanceIdentifier, Owner)
```

<a id="sym-1033857"></a>

## UEditorInteractiveGizmoManager::DestroyGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 287 · function

```
bool UEditorInteractiveGizmoManager::DestroyGizmo(UInteractiveGizmo * InGizmo)
```

AST · строки 287–299

```
289 Объявляет — const bool bHasGizmo = ActiveGizmos.ContainsByPredicate([InGizmo](const FActiveGizmo& ActiveGizmo) { return ActiveGizmo.Gizmo == InGizmo; });
293 Если (bHasGizmo)
295   Вызывает OnGizmosParametersChangedDelegate().RemoveAll(InGizmo)
298 Возвращает Super::DestroyGizmo(InGizmo)
```

<a id="sym-1033858"></a>

## UEditorInteractiveGizmoManager::DestroyGizmo::__anone3a7b52c0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 290 · function

```
UEditorInteractiveGizmoManager::DestroyGizmo::__anone3a7b52c0202(const FActiveGizmo& ActiveGizmo)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [InGizmo]
291 Возвращает ActiveGizmo.Gizmo == InGizmo
```

<a id="sym-1033859"></a>

## UEditorInteractiveGizmoManager::GetShowEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 302 · function

```
bool UEditorInteractiveGizmoManager::GetShowEditorGizmos()
```

AST · строки 302–305

```
304 Возвращает bShowEditorGizmos
```

<a id="sym-1033860"></a>

## UEditorInteractiveGizmoManager::GetShowEditorGizmosForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 307 · function

```
bool UEditorInteractiveGizmoManager::GetShowEditorGizmosForView(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 307–313

```
309 Объявляет — const bool bEngineShowFlagsModeWidget = (RenderAPI && RenderAPI->GetSceneView() && RenderAPI->GetSceneView()->Family && RenderAPI->GetSceneView()->Family->EngineShowFlags.ModeWidgets);
312 Возвращает bShowEditorGizmos && bEngineShowFlagsModeWidget
```

<a id="sym-1033861"></a>

## UEditorInteractiveGizmoManager::AreEditorGizmosAllowed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 315 · function

```
bool UEditorInteractiveGizmoManager::AreEditorGizmosAllowed() const
```

AST · строки 315–318

```
317 Возвращает bAllowEditorGizmos && UsesNewTRSGizmos()
```

<a id="sym-1033862"></a>

## UEditorInteractiveGizmoManager::SetAllowEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 320 · function

```
void UEditorInteractiveGizmoManager::SetAllowEditorGizmos(bool bInAllowed)
```

AST · строки 320–336

```
322 Если (bAllowEditorGizmos != bInAllowed)
324   Записывает в bAllowEditorGizmos значение bInAllowed
326   Если (UContextObjectStore* Store = GetContextObjectStore())
328     Если (UEditorTransformGizmoContextObject* GizmoContext = Store->FindContext<UEditorTransformGizmoContextObject>())
330       Вызывает GizmoContext->SetGizmosEnabled(AreEditorGizmosAllowed())
334   Вызывает UpdateActiveEditorGizmos()
```

<a id="sym-1033863"></a>

## UEditorInteractiveGizmoManager::AreEditorGizmosAllowed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 338 · function

```
bool UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(const FEditorModeTools * ModeTools)
```

AST · строки 338–352

```
340 Если (ModeTools && ModeTools->SupportsViewportITF())
342   Если (const UModeManagerInteractiveToolsContext* Context = ModeTools->GetInteractiveToolsContext())
344     Если (const UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(Context->GizmoManager))
346       Возвращает GizmoManager->AreEditorGizmosAllowed()
351 Возвращает false
```

<a id="sym-1033864"></a>

## UEditorInteractiveGizmoManager::UpdateActiveEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 354 · function

```
void UEditorInteractiveGizmoManager::UpdateActiveEditorGizmos()
```

AST · строки 354–391

```
356 Если (!AreEditorGizmosAllowed())
358   Если (UTransformGizmo* Gizmo = FindDefaultTransformGizmo())
360     Вызывает DestroyGizmo(Gizmo)
363   Если (bShowEditorGizmos)
365     Вызывает DestroyAllEditorGizmos()
366     Записывает в bShowEditorGizmos значение false
369   Завершает вызов без значения
372 Объявляет — const bool bGizmosShouldBeVisible = EditorModeManager ? EditorModeManager->GetShowWidget() : true;
374 Если (UTransformGizmo* Gizmo = FindDefaultTransformGizmo())
376   Если (Gizmo->bVisible != bGizmosShouldBeVisible)
378     Вызывает Gizmo->SetVisibility(bGizmosShouldBeVisible)
382 Если (bShowEditorGizmos != bGizmosShouldBeVisible)
384   Записывает в bShowEditorGizmos значение bGizmosShouldBeVisible
386   Если (!bShowEditorGizmos)
388     Вызывает DestroyAllEditorGizmos()
```

<a id="sym-1033865"></a>

## UEditorInteractiveGizmoManager::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 393 · function

```
void UEditorInteractiveGizmoManager::Tick(float DeltaTime)
```

AST · строки 393–403

```
395 Вызывает UpdateActiveEditorGizmos()
397 Вызывает Super::Tick(DeltaTime)
399 Перебор — for (FActiveEditorGizmo& ActiveEditorGizmo : ActiveEditorGizmos)
401   Вызывает ActiveEditorGizmo.Gizmo->Tick(DeltaTime)
```

<a id="sym-1033866"></a>

## UEditorInteractiveGizmoManager::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 406 · function

```
void UEditorInteractiveGizmoManager::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 406–417

```
408 Вызывает Super::Render(RenderAPI)
410 Если (GetShowEditorGizmosForView(RenderAPI))
412   Перебор — for (FActiveEditorGizmo& ActiveEditorGizmo : ActiveEditorGizmos)
414     Вызывает ActiveEditorGizmo.Gizmo->Render(RenderAPI)
```

<a id="sym-1033867"></a>

## UEditorInteractiveGizmoManager::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 419 · function

```
void UEditorInteractiveGizmoManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 419–430

```
421 Вызывает Super::DrawHUD(Canvas, RenderAPI)
423 Если (GetShowEditorGizmosForView(RenderAPI))
425   Перебор — for (FActiveEditorGizmo& ActiveEditorGizmo : ActiveEditorGizmos)
427     Вызывает ActiveEditorGizmo.Gizmo->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-1033868"></a>

## UEditorInteractiveGizmoManager::TransformInstanceIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 432 · function

```
const FString & UEditorInteractiveGizmoManager::TransformInstanceIdentifier()
```

Границы Ctags · строки 432–436

```
434 Объявляет — static const FString Identifier(TEXT("EditorTransformGizmoInstance"));
435 Возвращает Identifier
```

<a id="sym-1033869"></a>

## UEditorInteractiveGizmoManager::TransformBuilderIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoManager.cpp, строка 438 · function

```
const FString & UEditorInteractiveGizmoManager::TransformBuilderIdentifier()
```

Границы Ctags · строки 438–442

```
440 Объявляет — static const FString Identifier(TEXT("EditorTransformGizmoBuilder"));
441 Возвращает Identifier
```

<a id="sym-1033870"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorInteractiveGizmoRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033871"></a>

## UEditorGizmoRegistryCategoryEntry::RegisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 24 · function

```
void UEditorGizmoRegistryCategoryEntry::RegisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 24–36

```
26 Вызывает check(InGizmoBuilder)
28 Если (GizmoTypes.Contains(InGizmoBuilder))
30   Вызывает UE_LOGF(LogEditorInteractiveGizmoRegistry, Warning, "gizmo builder type %ls has already been registered!", *InGizmoBuilder->GetPathName())
32   Завершает вызов без значения
35 Вызывает GizmoTypes.Add(InGizmoBuilder)
```

<a id="sym-1033872"></a>

## UEditorGizmoRegistryCategoryEntry::DeregisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 38 · function

```
void UEditorGizmoRegistryCategoryEntry::DeregisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 38–51

```
40 Вызывает check(InGizmoBuilder)
42 Если (GizmoTypes.Contains(InGizmoBuilder))
44   Вызывает GizmoTypes.Remove(InGizmoBuilder)
46 Иначе
48   Вызывает UE_LOGF(LogEditorInteractiveGizmoRegistry, Warning, "UInteractiveGizmoRegistry::DeregisterEditorGizmoType: gizmo type not found in registry %ls for category %ls", *InGizmoBuilder->GetName(), *CategoryName)
```

<a id="sym-1033873"></a>

## UEditorGizmoRegistryCategoryEntry::ClearGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 53 · function

```
void UEditorGizmoRegistryCategoryEntry::ClearGizmoTypes()
```

Передаёт управление GizmoTypes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает GizmoTypes.Reset()
```

<a id="sym-1033874"></a>

## UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 58 · function

```
void UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 58–82

```
60 Если (!InGizmoBuilder->Implements<UEditorInteractiveGizmoConditionalBuilder>())
62   Вызывает UE_LOGF(LogEditorInteractiveGizmoRegistry, Warning, "%ls gizmo builder '%ls' of type '%ls' does not implement the IEditorInteractiveGizmoConditionalBuilder interface! Skipping registration.", *CategoryName, *InGizmoBuilder->GetPathName(), *InGizmoBuilder->GetClass()->GetName())
64   Завершает вызов без значения
67 Если (!InGizmoBuilder->Implements<UEditorInteractiveGizmoSelectionBuilder>())
69   Вызывает UE_LOGF(LogEditorInteractiveGizmoRegistry, Warning, "%ls gizmo builder '%ls' of type '%ls' does not implement the IEditorInteractiveGizmoSelectionBuilder interface! Skipping registration.", *CategoryName, *InGizmoBuilder->GetPathName(), *InGizmoBuilder->GetClass()->GetName())
71   Завершает вызов без значения
74 Вызывает Super::RegisterGizmoType(InGizmoBuilder)
76 Вызывает GizmoTypes.StableSort( [](UInteractiveGizmoBuilder& A, UInteractiveGizmoBuilder& B) { IEditorInteractiveGizmoConditionalBuilder* AA = Cast<IEditorInteractiveGizmoConditionalBuilder>(&A); IEditorInteractiveGizmoConditionalBuilder* BB = Cast<IEditorInteractiveGizmoConditionalBuilder>(&B); return (AA)->GetPriority() > (BB)->GetPriority(); })
```

<a id="sym-1033875"></a>

## UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType::__anon855b036a0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 77 · function

```
UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType::__anon855b036a0102(UInteractiveGizmoBuilder& A, UInteractiveGizmoBuilder& B)
```

Лямбда AST · строки 77–81

```
77 Захват лямбды — []
78 Объявляет — IEditorInteractiveGizmoConditionalBuilder* AA = Cast<IEditorInteractiveGizmoConditionalBuilder>(&A);
79 Объявляет — IEditorInteractiveGizmoConditionalBuilder* BB = Cast<IEditorInteractiveGizmoConditionalBuilder>(&B);
80 Возвращает (AA)->GetPriority() > (BB)->GetPriority()
```

<a id="sym-1033876"></a>

## UEditorGizmoRegistryCategoryEntry_Primary::UEditorGizmoRegistryCategoryEntry_Primary

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 84 · function

```
UEditorGizmoRegistryCategoryEntry_Primary::UEditorGizmoRegistryCategoryEntry_Primary()
```

AST · строки 84–87

```
86 Записывает в CategoryName значение TEXT("Primary")
```

<a id="sym-1033877"></a>

## UEditorGizmoRegistryCategoryEntry_Primary::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 89 · function

```
void UEditorGizmoRegistryCategoryEntry_Primary::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & FoundBuilders)
```

AST · строки 89–119

```
91 Объявляет — FEditorGizmoTypePriority FoundPriority = 0;
93 Если (FoundBuilders.Num() > 0)
95   Если (IEditorInteractiveGizmoConditionalBuilder* Builder = Cast<IEditorInteractiveGizmoConditionalBuilder>(FoundBuilders[0]))
97     Записывает в FoundPriority значение Builder->GetPriority()
101 Перебор — for (const TObjectPtr<UInteractiveGizmoBuilder>& GizmoBuilder : GizmoTypes)
103   Если (IEditorInteractiveGizmoConditionalBuilder* Builder = Cast<IEditorInteractiveGizmoConditionalBuilder>(GizmoBuilder))
105     Если (Builder->GetPriority() < FoundPriority)
107       Выходит из ближайшего цикла или switch — break;
110     Если (Builder->SatisfiesCondition(InToolBuilderState))
113       Вызывает FoundBuilders.Reset()
114       Вызывает FoundBuilders.Add(GizmoBuilder)
115       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1033878"></a>

## UEditorGizmoRegistryCategoryEntry_Accessory::UEditorGizmoRegistryCategoryEntry_Accessory

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 121 · function

```
UEditorGizmoRegistryCategoryEntry_Accessory::UEditorGizmoRegistryCategoryEntry_Accessory()
```

AST · строки 121–124

```
123 Записывает в CategoryName значение TEXT("Accessory")
```

<a id="sym-1033879"></a>

## UEditorGizmoRegistryCategoryEntry_Accessory::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 126 · function

```
void UEditorGizmoRegistryCategoryEntry_Accessory::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & FoundBuilders)
```

AST · строки 126–159

```
128 Объявляет — FEditorGizmoTypePriority FoundPriority = 0;
130 Если (FoundBuilders.Num() > 0)
132   Если (IEditorInteractiveGizmoConditionalBuilder* Builder = Cast<IEditorInteractiveGizmoConditionalBuilder>(FoundBuilders[0]))
134     Записывает в FoundPriority значение Builder->GetPriority()
138 Перебор — for (const TObjectPtr<UInteractiveGizmoBuilder>& GizmoBuilder : GizmoTypes)
140   Если (IEditorInteractiveGizmoConditionalBuilder* Builder = Cast<IEditorInteractiveGizmoConditionalBuilder>(GizmoBuilder))
142     Если (Builder->GetPriority() < FoundPriority)
144       Выходит из ближайшего цикла или switch — break;
147     Если (Builder->SatisfiesCondition(InToolBuilderState))
151       Если (Builder->GetPriority() > FoundPriority)
153         Вызывает FoundBuilders.Reset()
155       Вызывает FoundBuilders.Add(GizmoBuilder)
```

<a id="sym-1033880"></a>

## UEditorInteractiveGizmoRegistry::UEditorInteractiveGizmoRegistry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 161 · function

```
UEditorInteractiveGizmoRegistry::UEditorInteractiveGizmoRegistry()
```

AST · строки 161–165

```
163 Вызывает GizmoCategoryMap.Add(EEditorGizmoCategory::Primary, NewObject<UEditorGizmoRegistryCategoryEntry_Primary>())
164 Вызывает GizmoCategoryMap.Add(EEditorGizmoCategory::Accessory, NewObject<UEditorGizmoRegistryCategoryEntry_Accessory>())
```

<a id="sym-1033881"></a>

## UEditorInteractiveGizmoRegistry::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 167 · function

```
void UEditorInteractiveGizmoRegistry::Shutdown()
```

Передаёт управление ClearEditorGizmoTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает ClearEditorGizmoTypes()
```

<a id="sym-1033882"></a>

## UEditorInteractiveGizmoRegistry::RegisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 172 · function

```
void UEditorInteractiveGizmoRegistry::RegisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 172–184

```
174 Если (ensure(InGizmoBuilder))
176   Если (TObjectPtr<UEditorGizmoRegistryCategoryEntry>* RegEntry = GizmoCategoryMap.Find(InGizmoCategory))
178     Если (*RegEntry)
180       Вызывает (*RegEntry)->RegisterGizmoType(InGizmoBuilder)
```

<a id="sym-1033883"></a>

## UEditorInteractiveGizmoRegistry::GetQualifiedEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 186 · function

```
void UEditorInteractiveGizmoRegistry::GetQualifiedEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

AST · строки 186–195

```
188 Если (TObjectPtr<UEditorGizmoRegistryCategoryEntry>* RegEntry = GizmoCategoryMap.Find(InGizmoCategory))
190   Если (*RegEntry)
192     Вызывает (*RegEntry)->GetQualifiedGizmoBuilders(InToolBuilderState, InFoundBuilders)
```

<a id="sym-1033884"></a>

## UEditorInteractiveGizmoRegistry::DeregisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 197 · function

```
void UEditorInteractiveGizmoRegistry::DeregisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 197–210

```
199 Если (ensure(InGizmoBuilder))
201   Если (TObjectPtr<UEditorGizmoRegistryCategoryEntry>* RegEntry = GizmoCategoryMap.Find(InGizmoCategory))
203     Если (*RegEntry)
205       Вызывает (*RegEntry)->DeregisterGizmoType(InGizmoBuilder)
```

<a id="sym-1033885"></a>

## UEditorInteractiveGizmoRegistry::ClearEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoRegistry.cpp, строка 212 · function

```
void UEditorInteractiveGizmoRegistry::ClearEditorGizmoTypes()
```

AST · строки 212–221

```
214 Перебор — for (auto& Elem : GizmoCategoryMap)
216   Если (Elem.Value)
218     Вызывает Elem.Value->ClearGizmoTypes()
```

<a id="sym-1033886"></a>

## FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSelectionBuilder.cpp, строка 22 · function

```
UTransformProxy * FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection(const FToolBuilderState & SceneState)
```

AST · строки 22–61

```
26 Если (IAssetEditorContextInterface* AssetEditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<IAssetEditorContextInterface>())
28   Если (const UTypedElementSelectionSet* SelectionSet = AssetEditorContext->GetSelectionSet())
30     Если (SelectionSet->GetNumSelectedElements() > 0)
32       Объявляет — bool bHasSelectedElements = false;
33       Объявляет — UTransformProxy* TransformProxy = NewObject<UTransformProxy>();
35       Вызывает SelectionSet->ForEachSelectedElement<ITypedElementWorldInterface>([TransformProxy, SelectionSet, &bHasSelectedElements](const TTypedElement<ITypedElementWorldInterface>& InWorldElement) { if (InWorldElement.CanMoveElement(ETypedElementWorldType::Editor)) { if (TTypedElement<ITypedElementObjectInterface> ObjectTypedElement = SelectionSet->GetElementList()->GetElement<ITypedElementObjectInterface>(InWorldElement)) { if (AActor* Actor = ObjectTypedElement.GetObjectAs<AActor>()) { USceneComponent* SceneComponent = Actor->GetRootComponent(); TransformProxy->AddComponent(SceneComponent); bHasSelectedElements = true; } } } return true; })
52       Если (bHasSelectedElements)
54         Возвращает TransformProxy
60 Возвращает nullptr
```

<a id="sym-1033887"></a>

## FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection::__anon38127cde0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSelectionBuilder.cpp, строка 36 · function

```
FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection::__anon38127cde0102(const TTypedElement<ITypedElementWorldInterface>& InWorldElement)
```

Лямбда AST · строки 36–50

```
35 Захват лямбды — [TransformProxy, SelectionSet, &bHasSelectedElements]
37 Если (InWorldElement.CanMoveElement(ETypedElementWorldType::Editor))
39   Если (TTypedElement<ITypedElementObjectInterface> ObjectTypedElement = SelectionSet->GetElementList()->GetElement<ITypedElementObjectInterface>(InWorldElement))
41     Если (AActor* Actor = ObjectTypedElement.GetObjectAs<AActor>())
43       Объявляет — USceneComponent* SceneComponent = Actor->GetRootComponent();
44       Вызывает TransformProxy->AddComponent(SceneComponent)
45       Записывает в bHasSelectedElements значение true
49 Возвращает true
```

<a id="sym-1033888"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorInteractiveGizmoSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033889"></a>

## UEditorInteractiveGizmoSubsystem::UEditorInteractiveGizmoSubsystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 21 · function

```
UEditorInteractiveGizmoSubsystem::UEditorInteractiveGizmoSubsystem()
```

AST · строки 21–25

```
22 Инициализирует — : UEditorSubsystem()
24 Записывает в Registry значение NewObject<UEditorInteractiveGizmoRegistry>()
```

<a id="sym-1033890"></a>

## UEditorInteractiveGizmoSubsystem::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 27 · function

```
void UEditorInteractiveGizmoSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 27–37

```
29 Если (GEngine && GEngine->IsInitialized())
31   Вызывает RegisterBuiltinEditorGizmoTypes()
33 Иначе
35   Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UEditorInteractiveGizmoSubsystem::RegisterBuiltinEditorGizmoTypes)
```

<a id="sym-1033891"></a>

## UEditorInteractiveGizmoSubsystem::Deinitialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 39 · function

```
void UEditorInteractiveGizmoSubsystem::Deinitialize()
```

AST · строки 39–44

```
41 Вызывает check(Registry)
42 Вызывает DeregisterBuiltinEditorGizmoTypes()
43 Вызывает Registry->Shutdown()
```

<a id="sym-1033892"></a>

## UEditorInteractiveGizmoSubsystem::RegisterBuiltinEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 46 · function

```
void UEditorInteractiveGizmoSubsystem::RegisterBuiltinEditorGizmoTypes()
```

AST · строки 46–55

```
50 Вызывает RegisterTransformGizmoBuilder(NewObject<UEditorTRSGizmoBuilder>())
54 Вызывает RegisterGlobalEditorGizmoTypesDelegate.Broadcast()
```

<a id="sym-1033893"></a>

## UEditorInteractiveGizmoSubsystem::DeregisterBuiltinEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 57 · function

```
void UEditorInteractiveGizmoSubsystem::DeregisterBuiltinEditorGizmoTypes()
```

AST · строки 57–62

```
59 Вызывает DeregisterGlobalEditorGizmoTypesDelegate.Broadcast()
61 Записывает в TransformGizmoBuilder значение nullptr
```

<a id="sym-1033894"></a>

## UEditorInteractiveGizmoSubsystem::RegisterGlobalEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 64 · function

```
void UEditorInteractiveGizmoSubsystem::RegisterGlobalEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 64–68

```
66 Вызывает check(Registry)
67 Вызывает Registry->RegisterEditorGizmoType(InGizmoCategory, InGizmoBuilder)
```

<a id="sym-1033895"></a>

## UEditorInteractiveGizmoSubsystem::GetQualifiedGlobalEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 70 · function

```
void UEditorInteractiveGizmoSubsystem::GetQualifiedGlobalEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

AST · строки 70–74

```
72 Вызывает check(Registry)
73 Вызывает Registry->GetQualifiedEditorGizmoBuilders(InGizmoCategory, InToolBuilderState, InFoundBuilders)
```

<a id="sym-1033896"></a>

## UEditorInteractiveGizmoSubsystem::RegisterTransformGizmoBuilder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 76 · function

```
void UEditorInteractiveGizmoSubsystem::RegisterTransformGizmoBuilder(UInteractiveGizmoBuilder * InTransformGizmoBuilder)
```

Выполняет присваивание TransformGizmoBuilder из InTransformGizmoBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в TransformGizmoBuilder значение InTransformGizmoBuilder
```

<a id="sym-1033897"></a>

## UEditorInteractiveGizmoSubsystem::DeregisterGlobalEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveGizmoSubsystem.cpp, строка 81 · function

```
void UEditorInteractiveGizmoSubsystem::DeregisterGlobalEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

AST · строки 81–85

```
83 Вызывает check(Registry)
84 Вызывает Registry->DeregisterEditorGizmoType(InGizmoCategory, InGizmoBuilder)
```

<a id="sym-1033898"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorInteractiveToolsFrameworkModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1033899"></a>

## FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 42 · function

```
void FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged(bool bInUsesNewTRSGizmos)
```

AST · строки 42–91

```
44 Объявляет — const bool bWillEditorTRSGizmo = bInUsesNewTRSGizmos && GetDefault<UTransformGizmoEditorSettings>()->bUseEditorTRSGizmo;
46 Объявляет — static bool bUsesEditorTRSGizmo = false;
47 Если (bUsesEditorTRSGizmo == bWillEditorTRSGizmo)
49   Завершает вызов без значения
52 Записывает в bUsesEditorTRSGizmo значение bWillEditorTRSGizmo
54 Объявляет — constexpr const TCHAR* ITFGizmoEnabledCVars[] = { TEXT("Editor.EnableITFCursorOverrideSupport"), TEXT("DragTools.EnableITFTools"), TEXT("ViewportInteractions.EnableITFInteractions"), TEXT("Editor.UnboundedCursorDrag") };
61 Объявляет — constexpr const TCHAR* ITFGizmoDisabledCVars[] = { TEXT("Editor.AlwaysSnapPercentageBasedScale") };
65 Объявляет — auto ToggleCVars = [](TConstArrayView<const TCHAR*> CVars, bool bEnable) { for (const TCHAR* CVarToToggle : CVars) { if (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarToToggle)) { if (CVar->GetBool() != bEnable) { CVar->Set(bEnable); } } } };
79 Вызывает ToggleCVars(ITFGizmoEnabledCVars, bWillEditorTRSGizmo)
80 Вызывает ToggleCVars(ITFGizmoDisabledCVars, !bWillEditorTRSGizmo)
82 Если (bWillEditorTRSGizmo)
85   Объявляет — ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
86   Записывает в ViewportSettings->bAllowTranslateRotateZWidget значение false
88   Объявляет — UTransformGizmoEditorSettings* GizmoSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
89   Записывает в GizmoSettings->bEnableCombinedTranslateRotate значение false
```

<a id="sym-1033900"></a>

## FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged::__anon72d71f100102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 66 · function

```
FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged::__anon72d71f100102(TConstArrayView<const TCHAR*> CVars, bool bEnable)
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — []
67 Перебор — for (const TCHAR* CVarToToggle : CVars)
69   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarToToggle))
71     Если (CVar->GetBool() != bEnable)
73       Вызывает CVar->Set(bEnable)
```

<a id="sym-1033901"></a>

## FEditorInteractiveToolsFrameworkModule::OnPostEngineInit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 93 · function

```
void FEditorInteractiveToolsFrameworkModule::OnPostEngineInit()
```

AST · строки 93–101

```
97 Вызывает OnUsesNewTRSGizmosChanged(UEditorInteractiveGizmoManager::UsesNewTRSGizmos())
98 Записывает в TRSGizmoChangeDelegate значение UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().AddStatic( &FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged )
```

<a id="sym-1033902"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 107 · function

```
void FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands()
```

AST · строки 107–133

```
109 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Gizmos.ShowSettings"), TEXT("Displays a window listing hidden settings for Gizmos"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FEditorInteractiveToolsFrameworkModule::ExecuteShowSettings), ECVF_Default ))
116 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Gizmos.ShowTree"), TEXT("Displays a window with various debug options for Gizmos"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FEditorInteractiveToolsFrameworkModule::ExecuteShowGizmoTree), ECVF_Default ))
123 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Private;
124 Объявляет — constexpr int32 DefaultGizmoVersion = 2;
125 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterDelegatedConsoleVariable( GizmoVersionCVarName, DefaultGizmoVersion, [&]() { return UEditorInteractiveGizmoManager::GetTransformGizmoVersion(); }, [&](int32 Version) { UEditorInteractiveGizmoManager::SetTransformGizmoVersion(Version); }, TEXT("0 = Legacy\n1 = Experimental (<5.8)\n2 = New (5.8+)"), ECVF_Default ))
```

<a id="sym-1033903"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands::__anon72d71f100202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 128 · function

```
FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands::__anon72d71f100202()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [&]
128 Возвращает UEditorInteractiveGizmoManager::GetTransformGizmoVersion()
```

<a id="sym-1033904"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands::__anon72d71f100302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 129 · function

```
FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands::__anon72d71f100302(int32 Version)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [&]
129 Вызывает UEditorInteractiveGizmoManager::SetTransformGizmoVersion(Version)
```

<a id="sym-1033905"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterConsoleCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 135 · function

```
void FEditorInteractiveToolsFrameworkModule::UnregisterConsoleCommands()
```

AST · строки 135–143

```
137 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
139   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
142 Вызывает ConsoleCommands.Empty()
```

<a id="sym-1033906"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterCustomizations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 145 · function

```
void FEditorInteractiveToolsFrameworkModule::RegisterCustomizations()
```

AST · строки 145–201

```
147 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
149 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UTransformGizmoEditorSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FTransformGizmoEditorSettingsCustomization::MakeInstance))
154 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
160 Объявляет — TSharedRef<FPropertySection> SharedSection = PropertyEditorModule.FindOrCreateSection( UTransformGizmoEditorSettings::StaticClass()->GetFName(), TEXT("Shared"), FText::FromString(TEXT("Shared")), -5);
166 Вызывает SharedSection->AddCategory("Shared")
171 Объявляет — TSharedRef<FPropertySection> TranslateSection = PropertyEditorModule.FindOrCreateSection( UTransformGizmoEditorSettings::StaticClass()->GetFName(), TEXT("Translate"), FText::FromString(TEXT("Translate")), -1);
177 Вызывает TranslateSection->AddCategory("Translate")
182 Объявляет — TSharedRef<FPropertySection> RotateSection = PropertyEditorModule.FindOrCreateSection( UTransformGizmoEditorSettings::StaticClass()->GetFName(), TEXT("Rotate"), FText::FromString(TEXT("Rotate")));
187 Вызывает RotateSection->AddCategory("Rotate")
192 Объявляет — TSharedRef<FPropertySection> ScaleSection = PropertyEditorModule.FindOrCreateSection( UTransformGizmoEditorSettings::StaticClass()->GetFName(), TEXT("Scale"), FText::FromString(TEXT("Scale")), 1);
198 Вызывает ScaleSection->AddCategory("Scale")
```

<a id="sym-1033907"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterCustomizations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 203 · function

```
void FEditorInteractiveToolsFrameworkModule::UnregisterCustomizations()
```

AST · строки 203–216

```
205 Объявляет — const FName PropertyEditorModuleName("PropertyEditor");
206 Если (FModuleManager::Get().IsModuleLoaded(PropertyEditorModuleName))
208   Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>(PropertyEditorModuleName))
210     Объявляет — const FName TransformGizmoEditorSettingsClassName = UTransformGizmoEditorSettings::StaticClass()->GetFName();
211     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(TransformGizmoEditorSettingsClassName)
213     Вызывает PropertyEditorModule->NotifyCustomizationModuleChanged()
```

<a id="sym-1033908"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterTabs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 218 · function

```
void FEditorInteractiveToolsFrameworkModule::RegisterTabs()
```

AST · строки 218–265

```
220 Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
222 Вызывает GlobalTabManager->RegisterNomadTabSpawner( GizmoSettingsTabId, FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) { TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGizmoSettings) ]; return DockTab; } ) ) .SetDisplayName(LOCTEXT("GizmoSettingsTabName", "Gizmo Settings")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetAutoGenerateMenuEntry(false)
244 Вызывает GlobalTabManager->RegisterNomadTabSpawner( GizmoTreeTabId, FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) { TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGizmoTree) ]; return DockTab; } ) ) .SetDisplayName(LOCTEXT("GizmoTreeTabName", "Gizmo Tree")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")) .SetAutoGenerateMenuEntry(false)
```

<a id="sym-1033909"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterTabs::__anon72d71f100402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 226 · function

```
FEditorInteractiveToolsFrameworkModule::RegisterTabs::__anon72d71f100402(const FSpawnTabArgs&)
```

Лямбда AST · строки 226–236

```
225 Захват лямбды — [this]
227 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGizmoSettings) ];
235 Возвращает DockTab
```

<a id="sym-1033910"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterTabs::__anon72d71f100502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 248 · function

```
FEditorInteractiveToolsFrameworkModule::RegisterTabs::__anon72d71f100502(const FSpawnTabArgs&)
```

Лямбда AST · строки 248–258

```
247 Захват лямбды — [this]
249 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Content() [ SNew(SGizmoTree) ];
257 Возвращает DockTab
```

<a id="sym-1033911"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterTabs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 267 · function

```
void FEditorInteractiveToolsFrameworkModule::UnregisterTabs()
```

AST · строки 267–279

```
269 Если (FSlateApplication::IsInitialized())
271   Объявляет — const TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
273   Вызывает GlobalTabManager->UnregisterNomadTabSpawner(GizmoSettingsTabId)
274   Вызывает GlobalTabManager->UnregisterNomadTabSpawner(GizmoTreeTabId)
276   Вызывает WeakGizmoSettingsTab.Reset()
277   Вызывает WeakGizmoTreeTab.Reset()
```

<a id="sym-1033912"></a>

## FEditorInteractiveToolsFrameworkModule::ExecuteShowSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 281 · function

```
void FEditorInteractiveToolsFrameworkModule::ExecuteShowSettings(const TArray<FString> & InArgs)
```

AST · строки 281–287

```
283 Если (!WeakGizmoSettingsTab.IsValid())
285   Записывает в WeakGizmoSettingsTab значение FGlobalTabmanager::Get()->TryInvokeTab(GizmoSettingsTabId.Resolve())
```

<a id="sym-1033913"></a>

## FEditorInteractiveToolsFrameworkModule::ExecuteShowGizmoTree

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 289 · function

```
void FEditorInteractiveToolsFrameworkModule::ExecuteShowGizmoTree(const TArray<FString> & InArgs)
```

AST · строки 289–295

```
291 Если (!WeakGizmoTreeTab.IsValid())
293   Записывает в WeakGizmoTreeTab значение FGlobalTabmanager::Get()->TryInvokeTab(GizmoTreeTabId.Resolve())
```

<a id="sym-1033914"></a>

## FEditorInteractiveToolsFrameworkModule::StartupModule

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 301 · function

```
void FEditorInteractiveToolsFrameworkModule::StartupModule()
```

AST · строки 301–332

```
303 Записывает в FEditorInteractiveToolsFrameworkGlobals::RegisteredStaticMeshTargetFactoryKey значение AddComponentTargetFactory( TUniquePtr<FComponentTargetFactory>{new FStaticMeshComponentTargetFactory{} } )
308 Вызывает FModuleManager::Get().LoadModule(TEXT("InteractiveToolsFramework"))
311 Объявляет — using namespace UE::GizmoRotationUtil;
312 Объявляет — FRelativeTransformInterfaceRegistry& Registry = FRelativeTransformInterfaceRegistry::Get();
313 Вызывает Registry.RegisterDefaultInterfaces()
315 Если (!IsRunningCommandlet())
318   Если (GEngine && GEngine->IsInitialized())
320     Вызывает OnPostEngineInit()
322   Иначе
324     Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FEditorInteractiveToolsFrameworkModule::OnPostEngineInit)
328   Вызывает RegisterConsoleCommands()
329   Вызывает RegisterCustomizations()
330   Вызывает RegisterTabs()
```

<a id="sym-1033915"></a>

## FEditorInteractiveToolsFrameworkModule::ShutdownModule

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkModule.cpp, строка 334 · function

```
void FEditorInteractiveToolsFrameworkModule::ShutdownModule()
```

AST · строки 334–349

```
336 Если (!IsRunningCommandlet())
338   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
340   Вызывает UnregisterTabs()
341   Вызывает UnregisterCustomizations()
342   Вызывает UnregisterConsoleCommands()
345 Если (TRSGizmoChangeDelegate.IsValid())
347   Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().Remove(TRSGizmoChangeDelegate)
```

<a id="sym-1033916"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::Get

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.cpp, строка 14 · function

```
FEditorInteractiveToolsFrameworkStyle & UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FEditorInteractiveToolsFrameworkStyle Instance;
17 Возвращает Instance
```

<a id="sym-1033917"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::GetStyleSetName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.cpp, строка 20 · function

```
const FName & UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::GetStyleSetName() const
```

Границы Ctags · строки 20–23

```
22 Возвращает StyleName
```

<a id="sym-1033918"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::FEditorInteractiveToolsFrameworkStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.cpp, строка 25 · function

```
UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::FEditorInteractiveToolsFrameworkStyle()
```

AST · строки 25–37

```
26 Инициализирует — : FSlateStyleSet(StyleName)
28 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
30 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
31 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
34 Вызывает Set("Cursor.ArrowLeftRight", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-leftright", CoreStyleConstants::Icon16x16))
36 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1033919"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::~FEditorInteractiveToolsFrameworkStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.cpp, строка 39 · function

```
UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::~FEditorInteractiveToolsFrameworkStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1033920"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::Get

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.h, строка 17 · prototype

```
FEditorInteractiveToolsFrameworkStyle & UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::Get()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033916)

Комментарий исходника

```
Returns the singleton instance, creating and registering it on first access.
```

<a id="sym-1033921"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::GetStyleSetName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.h, строка 20 · prototype

```
const FName & UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033917)

Комментарий исходника

```
Returns the registered name used to identify this style set.
```

<a id="sym-1033922"></a>

## UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::FEditorInteractiveToolsFrameworkStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorInteractiveToolsFrameworkStyle.h, строка 23 · prototype

```
UE::Editor::InteractiveToolsFramework::Private::FEditorInteractiveToolsFrameworkStyle::FEditorInteractiveToolsFrameworkStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033918)

<a id="sym-1033923"></a>

## FTransformGizmoPreset::GetBuiltInPresets

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 16 · function

```
const TArray<FTransformGizmoPreset> & FTransformGizmoPreset::GetBuiltInPresets()
```

Границы Ctags · строки 16–75

```
18 Объявляет — static TArray<FTransformGizmoPreset> BuiltInPresets;
19 Если (BuiltInPresets.IsEmpty())
21   Объявляет — FTransformGizmoPreset DefaultPreset( TEXT("Default"), LOCTEXT("PresetDefaultDisplayName", "Default"), LOCTEXT("PresetDefaultToolTip", "The default settings for the transform gizmo."));
26   Записывает в DefaultPreset.bDragDuplicateOnRotation значение false
27   Записывает в DefaultPreset.bIncludeExplicitRotation значение false
28   Записывает в DefaultPreset.bUniformIndirectScale значение false
29   Записывает в DefaultPreset.bPersistHandleSelection значение false
30   Записывает в DefaultPreset.bSequentialIndirectAxesButtons значение false
31   Записывает в DefaultPreset.bAdditiveIndirectAxes значение false
32   Записывает в DefaultPreset.bScreenSpaceIndirectOrthographicManipulation значение true
33   Записывает в DefaultPreset.RotateMode значение EAxisRotateMode::ScreenArc
34   Записывает в DefaultPreset.ScaleType значение EGizmoTransformScaleType::PercentageBased
37   Объявляет — FTransformGizmoPreset ClassicPreset( TEXT("Classic"), LOCTEXT("PresetUELegacyDisplayName", "UE Classic"), LOCTEXT("PresetUELegacyToolTip", "Unreal Classic settings for the transform gizmo, similar to the original UE editor behavior."));
42   Записывает в ClassicPreset.bDragDuplicateOnRotation значение true
43   Записывает в ClassicPreset.bIncludeExplicitRotation значение false
44   Записывает в ClassicPreset.bUniformIndirectScale значение true
45   Записывает в ClassicPreset.bPersistHandleSelection значение false
46   Записывает в ClassicPreset.bSequentialIndirectAxesButtons значение false
47   Записывает в ClassicPreset.bAdditiveIndirectAxes значение false
48   Записывает в ClassicPreset.bScreenSpaceIndirectOrthographicManipulation значение true
49   Записывает в ClassicPreset.RotateMode значение EAxisRotateMode::Pull
50   Записывает в ClassicPreset.ScaleType значение EGizmoTransformScaleType::PercentageBased
53   Объявляет — FTransformGizmoPreset MayaPreset( TEXT("Maya"), LOCTEXT("PresetMayaDisplayName", "Maya-Style Interaction"), LOCTEXT("PresetMayaToolTip", "Settings for the transform gizmo that mimic the behavior of Maya."));
58   Записывает в MayaPreset.bDragDuplicateOnRotation значение false
59   Записывает в MayaPreset.bIncludeExplicitRotation значение true
60   Записывает в MayaPreset.bUniformIndirectScale значение false
61   Записывает в MayaPreset.bPersistHandleSelection значение true
62   Записывает в MayaPreset.bSequentialIndirectAxesButtons значение true
63   Записывает в MayaPreset.bAdditiveIndirectAxes значение false
64   Записывает в MayaPreset.bScreenSpaceIndirectOrthographicManipulation значение false
65   Записывает в MayaPreset.RotateMode значение EAxisRotateMode::ScreenArc
66   Записывает в MayaPreset.ScaleType значение EGizmoTransformScaleType::PercentageBased
69   Вызывает BuiltInPresets.Emplace(DefaultPreset)
70   Вызывает BuiltInPresets.Emplace(ClassicPreset)
71   Вызывает BuiltInPresets.Emplace(MayaPreset)
74 Возвращает BuiltInPresets
```

<a id="sym-1033924"></a>

## FTransformGizmoPreset::FindPresetByName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 77 · function

```
const FTransformGizmoPreset * FTransformGizmoPreset::FindPresetByName(FName InName)
```

AST · строки 77–81

```
79 Объявляет — const TArray<FTransformGizmoPreset>& Presets = GetBuiltInPresets();
80 Возвращает Presets.FindByPredicate([InName](const FTransformGizmoPreset& P) { return P.Name == InName; })
```

<a id="sym-1033925"></a>

## FTransformGizmoPreset::FindPresetByName::__anoncffd0d920102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 80 · function

```
FTransformGizmoPreset::FindPresetByName::__anoncffd0d920102(const FTransformGizmoPreset& P)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [InName]
80 Возвращает P.Name == InName
```

<a id="sym-1033926"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::CurrentSettingsMatchPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 85 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::CurrentSettingsMatchPreset(const FTransformGizmoPreset & InPreset) const
```

AST · строки 85–96

```
87 Возвращает GetDragDuplicateOnRotation() == InPreset.bDragDuplicateOnRotation && GetIncludeExplicitRotation() == InPreset.bIncludeExplicitRotation && GetUniformIndirectScale() == InPreset.bUniformIndirectScale && GetPersistHandleSelection() == InPreset.bPersistHandleSelection && GetSequentialIndirectAxesButtons() == InPreset.bSequentialIndirectAxesButtons && GetAdditiveIndirectAxes() == InPreset.bAdditiveIndirectAxes && GetScreenSpaceIndirectOrthographicManipulation() == InPreset.bScreenSpaceIndirectOrthographicManipulation && GetRotateMode() == InPreset.RotateMode && GetScaleType() == InPreset.ScaleType
```

<a id="sym-1033927"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 98 · function

```
TArray<FPresetSettingComparison> UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset(const FTransformGizmoPreset & InPreset) const
```

AST · строки 98–175

```
100 Объявляет — TArray<FPresetSettingComparison> Comparisons;
101 Вызывает Comparisons.Reserve(8)
103 Объявляет — auto AddBoolComparison = [&](const FText& InSettingName, const bool bInCurrentValue, const bool bInPresetValue) { FPresetSettingComparison Comparison; Comparison.SettingName = InSettingName; Comparison.bCurrentValueDiffersToPresetValue = bInCurrentValue != bInPresetValue; Comparison.bIsBool = true; Comparison.bCurrentValue = bInCurrentValue; Comparison.bPresetValue = bInPresetValue; Comparisons.Add(MoveTemp(Comparison)); };
114 Вызывает AddBoolComparison(LOCTEXT("CompareRotateDuplicate", "Drag Duplicate on Rotation"), GetDragDuplicateOnRotation(), InPreset.bDragDuplicateOnRotation)
115 Вызывает AddBoolComparison(LOCTEXT("CompareExplicitRotation", "Include Explicit Rotation"), GetIncludeExplicitRotation(), InPreset.bIncludeExplicitRotation)
116 Вызывает AddBoolComparison(LOCTEXT("CompareUniformScale", "Uniform Indirect Scale"), GetUniformIndirectScale(), InPreset.bUniformIndirectScale)
117 Вызывает AddBoolComparison(LOCTEXT("ComparePersistHandle", "Persist Handle Selection"), GetPersistHandleSelection(), InPreset.bPersistHandleSelection)
118 Вызывает AddBoolComparison(LOCTEXT("CompareSequentialAxes", "Sequential Indirect Axes"), GetSequentialIndirectAxesButtons(), InPreset.bSequentialIndirectAxesButtons)
119 Вызывает AddBoolComparison(LOCTEXT("CompareAdditiveAxes", "Additive Indirect Axes"), GetAdditiveIndirectAxes(), InPreset.bAdditiveIndirectAxes)
120 Вызывает AddBoolComparison(LOCTEXT("CompareScreenSpaceOrtho", "Screen Space Indirect Orthographic Manipulation"), GetScreenSpaceIndirectOrthographicManipulation(), InPreset.bScreenSpaceIndirectOrthographicManipulation)
123 Объявляет — auto RotateModeToText = [](const EAxisRotateMode::Type InMode) -> FText { switch (InMode) { case EAxisRotateMode::Pull: return LOCTEXT("CompareRotateModePull", "Pull"); case EAxisRotateMode::Arc: return LOCTEXT("CompareRotateModeArc", "Arc"); case EAxisRotateMode::ScreenArc: default: return LOCTEXT("CompareRotateModeScreenArc", "Screen Arc"); } };
139 Объявляет — const EAxisRotateMode::Type CurrentRotateMode = GetRotateMode();
140 Вызывает Comparisons.Add({ LOCTEXT("CompareRotateMode", "Rotate Mode"), RotateModeToText(CurrentRotateMode), RotateModeToText(InPreset.RotateMode), CurrentRotateMode != InPreset.RotateMode })
149 Объявляет — auto ScaleTypeToText = [](const EGizmoTransformScaleType InType) -> FText { switch (InType) { case EGizmoTransformScaleType::Default: return LOCTEXT("CompareScaleTypeDefault", "Default"); case EGizmoTransformScaleType::Legacy: return LOCTEXT("CompareScaleTypeLegacy", "Legacy"); case EGizmoTransformScaleType::PercentageBased: default: return LOCTEXT("CompareScaleTypePercentage", "Percentage Based"); } };
165 Объявляет — const EGizmoTransformScaleType CurrentScaleType = GetScaleType();
166 Вызывает Comparisons.Add({ LOCTEXT("CompareScaleType", "Scale Type"), ScaleTypeToText(CurrentScaleType), ScaleTypeToText(InPreset.ScaleType), CurrentScaleType != InPreset.ScaleType })
174 Возвращает Comparisons
```

<a id="sym-1033928"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 104 · function

```
UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920202(const FText& InSettingName, const bool bInCurrentValue, const bool bInPresetValue)
```

Лямбда AST · строки 104–112

```
103 Захват лямбды — [&]
105 Объявляет — FPresetSettingComparison Comparison;
106 Записывает в Comparison.SettingName значение InSettingName
107 Записывает в Comparison.bCurrentValueDiffersToPresetValue значение bInCurrentValue != bInPresetValue
108 Записывает в Comparison.bIsBool значение true
109 Записывает в Comparison.bCurrentValue значение bInCurrentValue
110 Записывает в Comparison.bPresetValue значение bInPresetValue
111 Вызывает Comparisons.Add(MoveTemp(Comparison))
```

<a id="sym-1033929"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 124 · function

```
FText UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920302(const EAxisRotateMode::Type InMode)
```

Лямбда AST · строки 124–137

```
123 Захват лямбды — []
125 Выбор ветви — switch (InMode)
127   Ветка EAxisRotateMode::Pull
128     Возвращает LOCTEXT("CompareRotateModePull", "Pull")
130   Ветка EAxisRotateMode::Arc
131     Возвращает LOCTEXT("CompareRotateModeArc", "Arc")
133   Ветка EAxisRotateMode::ScreenArc
134   Ветка default
135     Возвращает LOCTEXT("CompareRotateModeScreenArc", "Screen Arc")
```

<a id="sym-1033930"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 150 · function

```
FText UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset::__anoncffd0d920402(const EGizmoTransformScaleType InType)
```

Лямбда AST · строки 150–163

```
149 Захват лямбды — []
151 Выбор ветви — switch (InType)
153   Ветка EGizmoTransformScaleType::Default
154     Возвращает LOCTEXT("CompareScaleTypeDefault", "Default")
156   Ветка EGizmoTransformScaleType::Legacy
157     Возвращает LOCTEXT("CompareScaleTypeLegacy", "Legacy")
159   Ветка EGizmoTransformScaleType::PercentageBased
160   Ветка default
161     Возвращает LOCTEXT("CompareScaleTypePercentage", "Percentage Based")
```

<a id="sym-1033931"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::ApplyPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 177 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::ApplyPreset(const FTransformGizmoPreset & InPreset) const
```

AST · строки 177–190

```
179 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyGizmoPreset", "Apply Transform Gizmo Preset"));
181 Вызывает SetDragDuplicateOnRotation(InPreset.bDragDuplicateOnRotation)
182 Вызывает SetIncludeExplicitRotation(InPreset.bIncludeExplicitRotation)
183 Вызывает SetUniformIndirectScale(InPreset.bUniformIndirectScale)
184 Вызывает SetPersistHandleSelection(InPreset.bPersistHandleSelection)
185 Вызывает SetSequentialIndirectAxesButtons(InPreset.bSequentialIndirectAxesButtons)
186 Вызывает SetAdditiveIndirectAxes(InPreset.bAdditiveIndirectAxes)
187 Вызывает SetScreenSpaceIndirectOrthographicManipulation(InPreset.bScreenSpaceIndirectOrthographicManipulation)
188 Вызывает SetRotateMode(InPreset.RotateMode)
189 Вызывает SetScaleType(InPreset.ScaleType)
```

<a id="sym-1033932"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetDragDuplicateOnRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 192 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetDragDuplicateOnRotation() const
```

AST · строки 192–196

```
194 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
195 Возвращает Settings->GizmosParameters.bDragDuplicateOnRotation
```

<a id="sym-1033933"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetDragDuplicateOnRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 198 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetDragDuplicateOnRotation(bool bInValue) const
```

AST · строки 198–204

```
200 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
201 Записывает в Settings->GizmosParameters.bDragDuplicateOnRotation значение bInValue
203 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033934"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetIncludeExplicitRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 206 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetIncludeExplicitRotation() const
```

AST · строки 206–210

```
208 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
209 Возвращает Settings->GizmosParameters.bEnableExplicit
```

<a id="sym-1033935"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetIncludeExplicitRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 212 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetIncludeExplicitRotation(bool bInValue) const
```

AST · строки 212–218

```
214 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
215 Записывает в Settings->GizmosParameters.bEnableExplicit значение bInValue
217 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033936"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetUniformIndirectScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 220 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetUniformIndirectScale() const
```

AST · строки 220–224

```
222 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
223 Возвращает Settings->GizmosParameters.bUniformIndirectScale
```

<a id="sym-1033937"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetUniformIndirectScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 226 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetUniformIndirectScale(bool bInValue) const
```

AST · строки 226–232

```
228 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
229 Записывает в Settings->GizmosParameters.bUniformIndirectScale значение bInValue
231 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033938"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetAdditiveIndirectAxes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 234 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetAdditiveIndirectAxes() const
```

AST · строки 234–238

```
236 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
237 Возвращает Settings->GizmosParameters.bAdditiveIndirectAxes
```

<a id="sym-1033939"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetAdditiveIndirectAxes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 240 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetAdditiveIndirectAxes(bool bInValue) const
```

AST · строки 240–246

```
242 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
243 Записывает в Settings->GizmosParameters.bAdditiveIndirectAxes значение bInValue
245 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033940"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScreenSpaceIndirectOrthographicManipulation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 248 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScreenSpaceIndirectOrthographicManipulation() const
```

AST · строки 248–252

```
250 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
251 Возвращает Settings->GizmosParameters.bScreenSpaceIndirectOrthographicManipulation
```

<a id="sym-1033941"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScreenSpaceIndirectOrthographicManipulation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 254 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScreenSpaceIndirectOrthographicManipulation(bool bInValue) const
```

AST · строки 254–260

```
256 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
257 Записывает в Settings->GizmosParameters.bScreenSpaceIndirectOrthographicManipulation значение bInValue
259 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033942"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetPersistHandleSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 262 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetPersistHandleSelection() const
```

AST · строки 262–266

```
264 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
265 Возвращает Settings->GizmosParameters.bPersistHandleSelection
```

<a id="sym-1033943"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetPersistHandleSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 268 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetPersistHandleSelection(bool bInValue) const
```

AST · строки 268–274

```
270 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
271 Записывает в Settings->GizmosParameters.bPersistHandleSelection значение bInValue
273 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033944"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetSequentialIndirectAxesButtons

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 276 · function

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetSequentialIndirectAxesButtons() const
```

AST · строки 276–280

```
278 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
279 Возвращает Settings->GizmosParameters.bSequentialIndirectAxesButtons
```

<a id="sym-1033945"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetSequentialIndirectAxesButtons

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 282 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetSequentialIndirectAxesButtons(bool bInValue) const
```

AST · строки 282–288

```
284 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
285 Записывает в Settings->GizmosParameters.bSequentialIndirectAxesButtons значение bInValue
287 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033946"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 290 · function

```
EAxisRotateMode::Type UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetRotateMode() const
```

AST · строки 290–294

```
292 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
293 Возвращает Settings->GizmosParameters.RotateMode
```

<a id="sym-1033947"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 296 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetRotateMode(EAxisRotateMode::Type InRotateMode) const
```

AST · строки 296–302

```
298 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
299 Записывает в Settings->GizmosParameters.RotateMode значение InRotateMode
301 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033948"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 304 · function

```
EGizmoTransformScaleType UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScaleType() const
```

AST · строки 304–308

```
306 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
307 Возвращает Settings->GizmosParameters.ScaleType
```

<a id="sym-1033949"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.cpp, строка 310 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScaleType(EGizmoTransformScaleType InScaleType) const
```

AST · строки 310–316

```
312 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
313 Записывает в Settings->GizmosParameters.ScaleType значение InScaleType
315 Вызывает BroadcastPropertyChanged<UTransformGizmoEditorSettings>(Settings, "GizmosParameters")
```

<a id="sym-1033950"></a>

## FTransformGizmoPreset::FTransformGizmoPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 17 · prototype

```
FTransformGizmoPreset::FTransformGizmoPreset()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1033951"></a>

## FTransformGizmoPreset::FTransformGizmoPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 19 · function

```
FTransformGizmoPreset::FTransformGizmoPreset(const FName InName,const FText & InDisplayName,const FText & InToolTipText)
```

AST · строки 19–26

```
23 Инициализирует — : Name(InName) , DisplayName(InDisplayName) , ToolTipText(InToolTipText)
26 Пустое тело функции.
```

<a id="sym-1033952"></a>

## FTransformGizmoPreset::GetBuiltInPresets

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 81 · prototype

```
const TArray<FTransformGizmoPreset> & FTransformGizmoPreset::GetBuiltInPresets()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033923)

Комментарий исходника

```
Returns the array of built-in presets.
```

<a id="sym-1033953"></a>

## FTransformGizmoPreset::FindPresetByName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 84 · prototype

```
const FTransformGizmoPreset * FTransformGizmoPreset::FindPresetByName(FName InName)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033924)

Комментарий исходника

```
Finds a preset by name. Returns nullptr if not found.
```

<a id="sym-1033954"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::CurrentSettingsMatchPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 120 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::CurrentSettingsMatchPreset(const FTransformGizmoPreset & InPreset) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033926)

Комментарий исходника

```
Returns true if the current settings match the given preset.
```

<a id="sym-1033955"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::ApplyPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 123 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::ApplyPreset(const FTransformGizmoPreset & InPreset) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033931)

Комментарий исходника

```
Applies the given preset to the current settings.
```

<a id="sym-1033956"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 126 · prototype

```
TArray<FPresetSettingComparison> UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BuildComparisonWithPreset(const FTransformGizmoPreset & InPreset) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033927)

Комментарий исходника

```
Builds a per-setting comparison between the current settings and the given preset.
```

<a id="sym-1033957"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetDragDuplicateOnRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 129 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetDragDuplicateOnRotation() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033932)

Комментарий исходника

```
Returns the current value of bDragDuplicateOnRotation.
```

<a id="sym-1033958"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetDragDuplicateOnRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 132 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetDragDuplicateOnRotation(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033933)

Комментарий исходника

```
Sets the value of bDragDuplicateOnRotation.
```

<a id="sym-1033959"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetIncludeExplicitRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 135 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetIncludeExplicitRotation() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033934)

Комментарий исходника

```
Returns the current value of bIncludeExplicitRotation.
```

<a id="sym-1033960"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetIncludeExplicitRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 138 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetIncludeExplicitRotation(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033935)

Комментарий исходника

```
Sets the value of bIncludeExplicitRotation.
```

<a id="sym-1033961"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetUniformIndirectScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 141 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetUniformIndirectScale() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033936)

Комментарий исходника

```
Returns the current value of bUniformIndirectScale.
```

<a id="sym-1033962"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetUniformIndirectScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 144 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetUniformIndirectScale(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033937)

Комментарий исходника

```
Sets the value of bUniformIndirectScale.
```

<a id="sym-1033963"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetPersistHandleSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 147 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetPersistHandleSelection() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033942)

Комментарий исходника

```
Returns the current value of bPersistHandleSelection.
```

<a id="sym-1033964"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetPersistHandleSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 150 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetPersistHandleSelection(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033943)

Комментарий исходника

```
Sets the value of bPersistHandleSelection.
```

<a id="sym-1033965"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetSequentialIndirectAxesButtons

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 153 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetSequentialIndirectAxesButtons() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033944)

Комментарий исходника

```
Returns the current value of bSequentialIndirectAxesButtons.
```

<a id="sym-1033966"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetSequentialIndirectAxesButtons

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 156 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetSequentialIndirectAxesButtons(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033945)

Комментарий исходника

```
Sets the value of bSequentialIndirectAxesButtons.
```

<a id="sym-1033967"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetAdditiveIndirectAxes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 159 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetAdditiveIndirectAxes() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033938)

Комментарий исходника

```
Returns the current value of bAdditiveIndirectAxes.
```

<a id="sym-1033968"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetAdditiveIndirectAxes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 162 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetAdditiveIndirectAxes(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033939)

Комментарий исходника

```
Sets the value of bAdditiveIndirectAxes.
```

<a id="sym-1033969"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScreenSpaceIndirectOrthographicManipulation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 165 · prototype

```
bool UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScreenSpaceIndirectOrthographicManipulation() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033940)

Комментарий исходника

```
Returns the current value of bScreenSpaceIndirectOrthographicManipulation.
```

<a id="sym-1033970"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScreenSpaceIndirectOrthographicManipulation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 168 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScreenSpaceIndirectOrthographicManipulation(bool bInValue) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033941)

Комментарий исходника

```
Sets the value of bScreenSpaceIndirectOrthographicManipulation.
```

<a id="sym-1033971"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 171 · prototype

```
EAxisRotateMode::Type UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetRotateMode() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033946)

Комментарий исходника

```
Returns the current RotateMode.
```

<a id="sym-1033972"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 174 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetRotateMode(EAxisRotateMode::Type InRotateMode) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033947)

Комментарий исходника

```
Sets the RotateMode.
```

<a id="sym-1033973"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 177 · prototype

```
EGizmoTransformScaleType UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::GetScaleType() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033948)

Комментарий исходника

```
Returns the current ScaleType.
```

<a id="sym-1033974"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 180 · prototype

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::SetScaleType(EGizmoTransformScaleType InScaleType) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033949)

Комментарий исходника

```
Sets the ScaleType.
```

<a id="sym-1033975"></a>

## UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BroadcastPropertyChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorTRSGizmoPresets.h, строка 184 · function

```
void UE::Editor::InteractiveToolsFramework::FTransformGizmoPresetAccessor::BroadcastPropertyChanged(ObjectType * InObject,const FName InPropertyName) const
```

AST · строки 184–198

```
186 Объявляет — FProperty* RootProperty = FindFProperty<FProperty>(ObjectType::StaticClass(), InPropertyName);
187 Если (!ensure(RootProperty))
189   Завершает вызов без значения
192 Объявляет — FEditPropertyChain PropertyChain;
193 Вызывает PropertyChain.AddHead(RootProperty)
195 Объявляет — FPropertyChangedEvent ChangedEvent(RootProperty, EPropertyChangeType::ValueSet);
196 Объявляет — FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent);
197 Вызывает InObject->PostEditChangeChainProperty(ChangedChainEvent)
```

<a id="sym-1033976"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.cpp, строка 13 · function

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem(const FVector2D & InStartPos,const FVector2D & InEndPos)
```

AST · строки 13–16

```
14 Инициализирует — : FCanvasLineItem(InStartPos, InEndPos)
15 Пустое тело функции.
```

<a id="sym-1033977"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.cpp, строка 19 · function

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem(const FVector & InStartPos,const FVector & InEndPos)
```

AST · строки 19–22

```
20 Инициализирует — : FCanvasLineItem(InStartPos, InEndPos)
21 Пустое тело функции.
```

<a id="sym-1033978"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.cpp, строка 24 · function

```
void UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::Draw(FCanvas * InCanvas)
```

AST · строки 24–70

```
26 Если (DashLength <= 0.0f || DashGap <= 0.0f)
28   Завершает вызов без значения
31 Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements(FCanvas::ET_Line);
32 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
34 Объявляет — FVector CurrentPosition = Origin;
35 Объявляет — bool bIsDash = true;
36 Объявляет — float NextDistance = DashLength;
38 Объявляет — bool bContinue = false;
39 Цикл с условием — while (!bContinue)
41   Объявляет — FVector ToEndDelta = EndPos - CurrentPosition;
42   Объявляет — bool bFlipDash = false;
44   Объявляет — FVector NextPosition;
45   Если (ToEndDelta.SquaredLength() < NextDistance * NextDistance)
47     Записывает в NextPosition значение EndPos
48     Записывает в NextDistance значение NextDistance - static_cast<float>(ToEndDelta.Length())
49     Записывает в bContinue значение true
51   Иначе
53     Записывает в NextPosition значение CurrentPosition + ToEndDelta.GetSafeNormal() * NextDistance
54     Записывает в bFlipDash значение true
55     Записывает в NextDistance значение bIsDash ? DashGap : DashLength
58   Если (bIsDash)
60     Вызывает BatchedElements->AddLine(CurrentPosition, NextPosition, Color, HitProxyId, LineThickness)
63   Записывает в CurrentPosition значение NextPosition
65   Если (bFlipDash)
67     Записывает в bIsDash значение !bIsDash
```

<a id="sym-1033979"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.h, строка 15 · prototype

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1033980"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.h, строка 18 · prototype

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem(const VectorType & InStartPos,const VectorType & InEndPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1033981"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.h, строка 21 · prototype

```
void UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033978)

Комментарий исходника

```
Draws a dashed line on the canvas between the configured start and end positions.
```

<a id="sym-1033982"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.h, строка 31 · prototype

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem(const FVector2D & InStartPos,const FVector2D & InEndPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033976)

<a id="sym-1033983"></a>

## UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/EditorToolDataVisualizer.h, строка 34 · prototype

```
UE::Editor::InteractiveToolsFramework::ToolDataVisualizer::FCanvasDashedLineItem::FCanvasDashedLineItem(const FVector & InStartPos,const FVector & InEndPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033977)

<a id="sym-1033984"></a>

## FInteractiveToolStack::RegisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 36 · function

```
void FInteractiveToolStack::RegisterToolStack(UEdMode * EdMode,UEditorInteractiveToolsContext * UseToolsContext,TSharedPtr<FUICommandInfo> UICommand,FString ToolStackIdentifier)
```

AST · строки 36–183

```
39 Объявляет — UToolStackContext* ToolStackContext = nullptr;
40 Если (ensure(UseToolsContext && UseToolsContext->ContextObjectStore))
42   Записывает в ToolStackContext значение UseToolsContext->ContextObjectStore->FindContext<UToolStackContext>()
43   Если (!ensure(ToolStackContext))
45     Завершает вызов без значения
49 Объявляет — auto ExecuteLastActiveStackTool = [ToolStackIdentifier, UseToolsContext, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { const FString& Tool = ToolStack->GetLastActiveTool(); if (!UseToolsContext->IsToolActive(EToolSide::Mouse, Tool)) { ToolStack->NotifyToolActivated(Tool); UseToolsContext->StartTool(Tool); } } };
62 Объявляет — auto CanExecuteLastActiveStackTool = [EdMode, ToolStackIdentifier, UseToolsContext, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { const FString& Tool = ToolStack->GetLastActiveTool(); return EdMode->ShouldToolStartBeAllowed(Tool) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, Tool); } return false; };
73 Объявляет — auto IsLastStackToolActive = [ToolStackIdentifier, UseToolsContext, ToolStackContext]() { // Note: This is called per frame to check checkbox status if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { const FString& Tool = ToolStack->GetLastActiveTool(); return UseToolsContext->IsToolActive(EToolSide::Mouse, Tool); } return false; };
85 Объявляет — auto GetStackMenuContent = [ToolStackIdentifier, UseToolsContext, ToolStackContext](TSharedRef<FUICommandList> InCommandList) { TSharedRef<SWidget> StackMenu = SNullWidget::NullWidget; if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { const bool bShouldCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList); MenuBuilder.BeginSection(FName(ToolStackIdentifier), FText::FromString(ToolStackIdentifier)); for (const TPair<FString, TSharedPtr<FUICommandInfo>>& Tool : ToolStack->GetStack()) { const FString& ToolName = Tool.Key; const TSharedPtr<FUICommandInfo>& ToolCommand = Tool.Value; auto ExecuteStackTool = [ToolName, ToolStackIdentifier, UseToolsContext, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { if (!UseToolsContext->IsToolActive(EToolSide::Mouse, ToolName)) { ToolStack->NotifyToolActivated(ToolName); UseToolsContext->StartTool(ToolName); } } }; FMenuEntryParams MenuEntryParams; MenuEntryParams.LabelOverride = ToolCommand->GetLabel(); MenuEntryParams.ToolTipOverride = ToolCommand->GetDescription(); MenuEntryParams.IconOverride = ToolCommand->GetIcon(); MenuEntryParams.InputBindingOverride = ToolCommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary).GetInputText(); MenuEntryParams.DirectActions = { FExecuteAction::CreateWeakLambda(UseToolsContext, ExecuteStackTool) }; MenuBuilder.AddMenuEntry(MenuEntryParams); } return MenuBuilder.MakeWidget(); } return StackMenu; };
127 Объявляет — auto GetStackIcon = [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { return ToolStack->GetLastActiveToolIcon(); } return UICommand->GetIcon(); };
137 Объявляет — auto GetStackLabel = [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { return ToolStack->GetLastActiveToolLabel(); } return UICommand->GetLabel(); };
147 Объявляет — auto GetStackDescription = [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { return ToolStack->GetLastActiveToolDescription(); } return UICommand->GetDescription(); };
157 Объявляет — TSharedPtr<FModeToolkit> Toolkit = EdMode->GetToolkit().Pin();
158 Если (ensure(Toolkit))
160   Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
162   Объявляет — FUIAction StackAction( FExecuteAction::CreateWeakLambda(UseToolsContext, ExecuteLastActiveStackTool), FCanExecuteAction::CreateWeakLambda(UseToolsContext, CanExecuteLastActiveStackTool), FIsActionChecked::CreateWeakLambda(UseToolsContext, IsLastStackToolActive), EUIActionRepeatMode::RepeatDisabled );
169   Объявляет — FUIActionContext StackActionContext;
171   Объявляет — FUIContentContext StackContent;
172   Записывает в StackContent.OnGetContent значение FOnGetContent::CreateWeakLambda(UseToolsContext, GetStackMenuContent, CommandList)
173   Вызывает StackActionContext.AddContext(MakeShared<FUIContentContext>(StackContent))
175   Объявляет — FUIIdentifierContext StackIdentifier;
176   Записывает в StackIdentifier.OnGetContextIcon значение FOnGetContextIcon::CreateWeakLambda(UseToolsContext, GetStackIcon)
177   Записывает в StackIdentifier.OnGetContextabel значение FOnGetContextText::CreateWeakLambda(UseToolsContext, GetStackLabel)
178   Записывает в StackIdentifier.OnGetContextDescription значение FOnGetContextText::CreateWeakLambda(UseToolsContext, GetStackDescription)
179   Вызывает StackActionContext.AddContext(MakeShared<FUIIdentifierContext>(StackIdentifier))
181   Вызывает CommandList->MapAction(UICommand, StackAction, StackActionContext)
```

<a id="sym-1033985"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 50 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580102()
```

Лямбда AST · строки 50–60

```
49 Захват лямбды — [ToolStackIdentifier, UseToolsContext, ToolStackContext]
51 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
53   Объявляет — const FString& Tool = ToolStack->GetLastActiveTool();
54   Если (!UseToolsContext->IsToolActive(EToolSide::Mouse, Tool))
56     Вызывает ToolStack->NotifyToolActivated(Tool)
57     Вызывает UseToolsContext->StartTool(Tool)
```

<a id="sym-1033986"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 63 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580202()
```

Лямбда AST · строки 63–71

```
62 Захват лямбды — [EdMode, ToolStackIdentifier, UseToolsContext, ToolStackContext]
64 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
66   Объявляет — const FString& Tool = ToolStack->GetLastActiveTool();
67   Возвращает EdMode->ShouldToolStartBeAllowed(Tool) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, Tool)
70 Возвращает false
```

<a id="sym-1033987"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 74 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580302()
```

Лямбда AST · строки 74–83

```
73 Захват лямбды — [ToolStackIdentifier, UseToolsContext, ToolStackContext]
76 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
78   Объявляет — const FString& Tool = ToolStack->GetLastActiveTool();
79   Возвращает UseToolsContext->IsToolActive(EToolSide::Mouse, Tool)
82 Возвращает false
```

<a id="sym-1033988"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 86 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580402(TSharedRef<FUICommandList> InCommandList)
```

Лямбда AST · строки 86–125

```
85 Захват лямбды — [ToolStackIdentifier, UseToolsContext, ToolStackContext]
87 Объявляет — TSharedRef<SWidget> StackMenu = SNullWidget::NullWidget;
89 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
91   Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
92   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
93   Вызывает MenuBuilder.BeginSection(FName(ToolStackIdentifier), FText::FromString(ToolStackIdentifier))
95   Перебор — for (const TPair<FString, TSharedPtr<FUICommandInfo>>& Tool : ToolStack->GetStack())
97     Объявляет — const FString& ToolName = Tool.Key;
98     Объявляет — const TSharedPtr<FUICommandInfo>& ToolCommand = Tool.Value;
100     Объявляет — auto ExecuteStackTool = [ToolName, ToolStackIdentifier, UseToolsContext, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { if (!UseToolsContext->IsToolActive(EToolSide::Mouse, ToolName)) { ToolStack->NotifyToolActivated(ToolName); UseToolsContext->StartTool(ToolName); } } };
112     Объявляет — FMenuEntryParams MenuEntryParams;
113     Записывает в MenuEntryParams.LabelOverride значение ToolCommand->GetLabel()
114     Записывает в MenuEntryParams.ToolTipOverride значение ToolCommand->GetDescription()
115     Записывает в MenuEntryParams.IconOverride значение ToolCommand->GetIcon()
116     Записывает в MenuEntryParams.InputBindingOverride значение ToolCommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary).GetInputText()
117     Записывает в MenuEntryParams.DirectActions значение { FExecuteAction::CreateWeakLambda(UseToolsContext, ExecuteStackTool) }
118     Вызывает MenuBuilder.AddMenuEntry(MenuEntryParams)
121   Возвращает MenuBuilder.MakeWidget()
124 Возвращает StackMenu
```

<a id="sym-1033989"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580402::__anon141262580502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 101 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580402::__anon141262580502()
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [ToolName, ToolStackIdentifier, UseToolsContext, ToolStackContext]
102 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
104   Если (!UseToolsContext->IsToolActive(EToolSide::Mouse, ToolName))
106     Вызывает ToolStack->NotifyToolActivated(ToolName)
107     Вызывает UseToolsContext->StartTool(ToolName)
```

<a id="sym-1033990"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 128 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580602()
```

Лямбда AST · строки 128–135

```
127 Захват лямбды — [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]
129 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
131   Возвращает ToolStack->GetLastActiveToolIcon()
134 Возвращает UICommand->GetIcon()
```

<a id="sym-1033991"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 138 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580702()
```

Лямбда AST · строки 138–145

```
137 Захват лямбды — [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]
139 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
141   Возвращает ToolStack->GetLastActiveToolLabel()
144 Возвращает UICommand->GetLabel()
```

<a id="sym-1033992"></a>

## FInteractiveToolStack::RegisterToolStack::__anon141262580802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 148 · function

```
FInteractiveToolStack::RegisterToolStack::__anon141262580802()
```

Лямбда AST · строки 148–155

```
147 Захват лямбды — [ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]
149 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
151   Возвращает ToolStack->GetLastActiveToolDescription()
154 Возвращает UICommand->GetDescription()
```

<a id="sym-1033993"></a>

## FInteractiveToolStack::AddToolToStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 185 · function

```
void FInteractiveToolStack::AddToolToStack(UEdMode * EdMode,UEditorInteractiveToolsContext * UseToolsContext,TSharedPtr<FUICommandInfo> UICommand,FString ToolStackIdentifier,FString ToolIdentifier,UInteractiveToolBuilder * Builder)
```

AST · строки 185–247

```
188 Объявляет — UToolStackContext* ToolStackContext = nullptr;
189 Если (ensure(UseToolsContext && UseToolsContext->ContextObjectStore))
191   Записывает в ToolStackContext значение UseToolsContext->ContextObjectStore->FindContext<UToolStackContext>()
192   Если (!ensure(ToolStackContext))
194     Завершает вызов без значения
198 Если (ensure(UseToolsContext))
200   Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
202     Вызывает ToolStack->AddTool(ToolIdentifier, UICommand)
203     Вызывает UseToolsContext->ToolManager->RegisterToolType(ToolIdentifier, Builder)
205     Объявляет — auto ExecuteLastToolForAction = [EdMode, ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { const FInputChord& InputChord = UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary); const FString& Tool = ToolStack->GetLastActiveToolByChord(InputChord); if (!UseToolsContext->IsToolActive(EToolSide::Mouse, Tool)) { ToolStack->NotifyToolActivated(Tool); UseToolsContext->StartTool(Tool); } } };
220     Объявляет — auto CanExecuteLastToolForAction = [EdMode, ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]() { if (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier)) { // @TODO: This leaves us in a possible "deadlock" where the last active tool for a chord can't be used, // but other tools for a chord are valid. Seemingly unlikely scenario so address later if needed. const FInputChord& InputChord = UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary); const FString& Tool = ToolStack->GetLastActiveToolByChord(InputChord); return EdMode->ShouldToolStartBeAllowed(Tool) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, Tool); } return false; };
235     Объявляет — TSharedPtr<FModeToolkit> Toolkit = EdMode->GetToolkit().Pin();
236     Если (ensure(Toolkit))
238       Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
239       Вызывает CommandList->MapAction(UICommand, FExecuteAction::CreateWeakLambda(UseToolsContext, ExecuteLastToolForAction), FCanExecuteAction::CreateWeakLambda(UseToolsContext, CanExecuteLastToolForAction), FIsActionChecked(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-1033994"></a>

## FInteractiveToolStack::AddToolToStack::__anon141262580902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 206 · function

```
FInteractiveToolStack::AddToolToStack::__anon141262580902()
```

Лямбда AST · строки 206–218

```
205 Захват лямбды — [EdMode, ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]
207 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
209   Объявляет — const FInputChord& InputChord = UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary);
210   Объявляет — const FString& Tool = ToolStack->GetLastActiveToolByChord(InputChord);
212   Если (!UseToolsContext->IsToolActive(EToolSide::Mouse, Tool))
214     Вызывает ToolStack->NotifyToolActivated(Tool)
215     Вызывает UseToolsContext->StartTool(Tool)
```

<a id="sym-1033995"></a>

## FInteractiveToolStack::AddToolToStack::__anon141262580a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 221 · function

```
FInteractiveToolStack::AddToolToStack::__anon141262580a02()
```

Лямбда AST · строки 221–233

```
220 Захват лямбды — [EdMode, ToolStackIdentifier, UseToolsContext, UICommand, ToolStackContext]
222 Если (FInteractiveToolStack* ToolStack = ToolStackContext->AccessToolStack(ToolStackIdentifier))
227   Объявляет — const FInputChord& InputChord = UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary);
228   Объявляет — const FString& Tool = ToolStack->GetLastActiveToolByChord(InputChord);
229   Возвращает EdMode->ShouldToolStartBeAllowed(Tool) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, Tool)
232 Возвращает false
```

<a id="sym-1033996"></a>

## FInteractiveToolStack::AddTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 249 · function

```
int32 FInteractiveToolStack::AddTool(const FString & InToolName,const TSharedPtr<FUICommandInfo> & InUICommand)
```

AST · строки 249–257

```
252 Вызывает OriginalStack.Add(TPair<FString, TSharedPtr<FUICommandInfo>>{InToolName, InUICommand})
256 Возвращает SortedToolStack.Insert(TPair<FString, TSharedPtr<FUICommandInfo>>{InToolName, InUICommand}, 0)
```

<a id="sym-1033997"></a>

## FInteractiveToolStack::NotifyToolActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 259 · function

```
void FInteractiveToolStack::NotifyToolActivated(const FString & InToolName)
```

AST · строки 259–269

```
261 Объявляет — auto FindByToolName = [&](const TPair<FString, TSharedPtr<FUICommandInfo>>& Element) { return Element.Key == InToolName; };
266 Объявляет — TPair<FString, TSharedPtr<FUICommandInfo>> ActivatedTool = *SortedToolStack.FindByPredicate(FindByToolName);
267 Вызывает SortedToolStack.Remove(ActivatedTool)
268 Вызывает SortedToolStack.Add(ActivatedTool)
```

<a id="sym-1033998"></a>

## FInteractiveToolStack::NotifyToolActivated::__anon141262580b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 262 · function

```
FInteractiveToolStack::NotifyToolActivated::__anon141262580b02(const TPair<FString, TSharedPtr<FUICommandInfo>>& Element)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [&]
263 Возвращает Element.Key == InToolName
```

<a id="sym-1033999"></a>

## FInteractiveToolStack::GetLastActiveToolByChord

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 271 · function

```
const FString FInteractiveToolStack::GetLastActiveToolByChord(const FInputChord & InInputChord) const
```

AST · строки 271–294

```
276 Объявляет — auto StackIter = SortedToolStack.end();
277 Цикл с условием — while (StackIter != SortedToolStack.begin())
279   Операция — --StackIter
281   Объявляет — const TPair<FString, TSharedPtr<FUICommandInfo>>& Tool = *StackIter;
282   Объявляет — const FString& ToolName = Tool.Key;
283   Объявляет — const TSharedPtr<FUICommandInfo>& UICommand = Tool.Value;
286   Если (UICommand.IsValid() && UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary) == InInputChord)
288     Возвращает ToolName
292 Вызывает ensureMsgf(false, TEXT("Input chord has no corresponding tool: %s"), *InInputChord.GetInputText().ToString())
293 Возвращает GetLastActiveTool()
```

<a id="sym-1034000"></a>

## FInteractiveToolStack::GetLastActiveTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 296 · function

```
const FString FInteractiveToolStack::GetLastActiveTool() const
```

AST · строки 296–300

```
299 Возвращает SortedToolStack.Last().Key
```


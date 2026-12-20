# Записи 1014001–1015000

[По модулям](README.md) · [Предыдущий том](symbols-1014.md) · [Следующий том](symbols-1016.md)

<a id="sym-1014001"></a>

## FClothPainter::GetPainterSettings

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 380 · function

```
UMeshPaintSettings * FClothPainter::GetPainterSettings()
```

AST · строки 380–383

```
382 Возвращает PaintSettings
```

<a id="sym-1014002"></a>

## FClothPainter::GetWidget

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 385 · function

```
TSharedPtr<class SWidget> FClothPainter::GetWidget()
```

AST · строки 385–388

```
387 Возвращает Widget
```

<a id="sym-1014003"></a>

## FClothPainter::GetHitResult

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 390 · function

```
const FHitResult FClothPainter::GetHitResult(const FVector & Origin,const FVector & Direction)
```

AST · строки 390–402

```
392 Объявляет — FHitResult HitResult(1.0f);
393 Объявляет — const FVector TraceStart(Origin);
394 Объявляет — const FVector TraceEnd(Origin + Direction * HALF_WORLD_MAX);
396 Если (Adapter.IsValid())
398   Вызывает Adapter->LineTraceComponent(HitResult, TraceStart, TraceEnd, FCollisionQueryParams(SCENE_QUERY_STAT(FClothPainter_GetHitResult), true))
401 Возвращает HitResult
```

<a id="sym-1014004"></a>

## FClothPainter::Refresh

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 404 · function

```
void FClothPainter::Refresh()
```

AST · строки 404–411

```
406 Вызывает RefreshClothingAssets()
407 Если (Widget.IsValid())
409   Вызывает Widget->OnRefresh()
```

<a id="sym-1014005"></a>

## FClothPainter::Render

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 413 · function

```
void FClothPainter::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 413–509

```
415 Если (SelectedTool.IsValid() && SelectedTool->ShouldRenderInteractors() && !bShouldSimulate)
417   Вызывает RenderInteractors(View, Viewport, PDI, true, SDPG_Foreground)
420 Если (Adapter.IsValid() && SkeletalMeshComponent)
422   Объявляет — TSharedPtr<FClothMeshPaintAdapter> ClothAdapter = StaticCastSharedPtr<FClothMeshPaintAdapter>(Adapter);
424   Объявляет — TArray<MeshPaintHelpers::FPaintRay> PaintRays;
425   Вызывает MeshPaintHelpers::RetrieveViewportPaintRays(View, Viewport, PDI, PaintRays)
427   Объявляет — bool bFoundValue = false;
428   Объявляет — float Value = 0.0f;
430   Перебор — for(const MeshPaintHelpers::FPaintRay& PaintRay : PaintRays)
432     Объявляет — const FHitResult& HitResult = GetHitResult(PaintRay.RayStart, PaintRay.RayDirection);
434     Если (HitResult.Component == SkeletalMeshComponent.Get())
436       Объявляет — const FMatrix ComponentToWorldMatrix = SkeletalMeshComponent->GetComponentTransform().ToMatrixWithScale();
437       Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(PaintRay.CameraLocation));
438       Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
439       Объявляет — const float ComponentSpaceBrushRadius = ClothPaintConstants::HoverQueryRadius;
440       Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
442       Объявляет — TArray<TPair<int32, FVector>> VertexData;
443       Вызывает ClothAdapter->GetInfluencedVertexData(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles, VertexData)
445       Объявляет — FPointWeightMap* CurrentMask = ClothAdapter->GetCurrentMask();
447       Если (CurrentMask && VertexData.Num() > 0)
449         Объявляет — int32 ClosestIndex = INDEX_NONE;
450         Объявляет — float ClosestDistanceSq = MAX_flt;
451         Объявляет — int32 NumVertsFound = VertexData.Num();
452         Цикл — for(int32 CurrIndex = 0; CurrIndex < NumVertsFound; ++CurrIndex)
454           Объявляет — const float DistSq = (VertexData[CurrIndex].Value - ComponentSpaceBrushPosition).SizeSquared();
456           Если (DistSq < ClosestDistanceSq)
458             Записывает в ClosestDistanceSq значение DistSq
459             Записывает в ClosestIndex значение CurrIndex
463         Если (ClosestIndex != INDEX_NONE)
465           Объявляет — TPair<int32, FVector>& Nearest = VertexData[ClosestIndex];
466           Записывает в bFoundValue значение true
467           Записывает в Value значение CurrentMask->GetValue(Nearest.Key)
469           Выходит из ближайшего цикла или switch — break;
475   Если (PaintRays.Num() > 0)
477     Объявляет — FText BaseText = LOCTEXT("ClothPaintViewportValueText", "Cloth Value: {0}");
479     Если (bFoundValue)
481       Объявляет — FNumberFormattingOptions Options;
482       Записывает в Options.MinimumFractionalDigits значение 3
483       Записывает в Options.MaximumFractionalDigits значение 3
485       Записывает в CachedHoveredClothValueText значение FText::Format(BaseText, FText::AsNumber(Value, &Options))
487     Иначе
489       Записывает в CachedHoveredClothValueText значение FText::Format(BaseText, LOCTEXT("ClothPaintViewportNotApplicable", "N/A"))
494 Объявляет — const ESceneDepthPriorityGroup DepthPriority = bShowHiddenVerts ? SDPG_Foreground : SDPG_World;
496 Если (SkeletalMeshComponent)
498   Если (!bShouldSimulate)
500     Если (SelectedTool.IsValid())
502       Вызывает SelectedTool->Render(SkeletalMeshComponent, Adapter.Get(), View, Viewport, PDI)
507 Записывает в bShouldSimulate значение Viewport->KeyState(EKeys::H)
508 Записывает в bShowHiddenVerts значение Viewport->KeyState(EKeys::J)
```

<a id="sym-1014006"></a>

## FClothPainter::InputKey

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 511 · function

```
bool FClothPainter::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 511–529

```
513 Объявляет — bool bHandled = IMeshPainter::InputKey(InViewportClient, InViewport, InKey, InEvent);
515 Если (SelectedTool.IsValid())
517   Если (CommandList->ProcessCommandBindings(InKey, FSlateApplication::Get().GetModifierKeys(), InEvent == IE_Repeat))
519     Записывает в bHandled значение true
521   Иначе
524     Обновляет bHandled операцией |= с SelectedTool->InputKey(Adapter.Get(), InViewportClient, InViewport, InKey, InEvent)
528 Возвращает bHandled
```

<a id="sym-1014007"></a>

## FClothPainter::CreatePaintParameters

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 531 · function

```
FMeshPaintParameters FClothPainter::CreatePaintParameters(const FHitResult & HitResult,const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection,float PaintStrength)
```

AST · строки 531–561

```
533 Объявляет — const float BrushStrength = BrushSettings->BrushStrength * BrushSettings->BrushStrength * PaintStrength;
535 Объявляет — const float BrushRadius = BrushSettings->GetBrushRadius();
536 Объявляет — const float BrushDepth = BrushRadius * .5f;
538 Объявляет — FVector BrushXAxis, BrushYAxis;
539 Вызывает HitResult.Normal.FindBestAxisVectors(BrushXAxis, BrushYAxis)
541 Объявляет — const float VisualBiasDistance = 0.15f;
542 Объявляет — const FVector BrushVisualPosition = HitResult.Location + HitResult.Normal * VisualBiasDistance;
544 Объявляет — FMeshPaintParameters Params;
546 Записывает в Params.BrushPosition значение HitResult.Location
548 Записывает в Params.SquaredBrushRadius значение BrushRadius * BrushRadius
549 Записывает в Params.BrushRadialFalloffRange значение BrushSettings->BrushFalloffAmount * BrushRadius
550 Записывает в Params.InnerBrushRadius значение BrushRadius - Params.BrushRadialFalloffRange
551 Записывает в Params.BrushDepth значение BrushDepth
552 Записывает в Params.BrushDepthFalloffRange значение BrushSettings->BrushFalloffAmount * BrushDepth
553 Записывает в Params.InnerBrushDepth значение BrushDepth - Params.BrushDepthFalloffRange
554 Записывает в Params.BrushStrength значение BrushStrength
555 Записывает в Params.BrushNormal значение HitResult.Normal
556 Записывает в Params.BrushToWorldMatrix значение FMatrix(BrushXAxis, BrushYAxis, Params.BrushNormal, Params.BrushPosition)
557 Записывает в Params.InverseBrushToWorldMatrix значение Params.BrushToWorldMatrix.InverseFast()
560 Возвращает Params
```

<a id="sym-1014008"></a>

## FClothPainter::GetPropertyValue

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 563 · function

```
float FClothPainter::GetPropertyValue(int32 VertexIndex)
```

AST · строки 563–573

```
565 Объявляет — FClothMeshPaintAdapter* ClothAdapter = (FClothMeshPaintAdapter*)Adapter.Get();
567 Если (FPointWeightMap* Mask = ClothAdapter->GetCurrentMask())
569   Возвращает Mask->GetValue(VertexIndex)
572 Возвращает 0.0f
```

<a id="sym-1014009"></a>

## FClothPainter::SetPropertyValue

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 575 · function

```
void FClothPainter::SetPropertyValue(int32 VertexIndex,const float Value)
```

AST · строки 575–583

```
577 Объявляет — FClothMeshPaintAdapter* ClothAdapter = (FClothMeshPaintAdapter*)Adapter.Get();
579 Если (FPointWeightMap* Mask = ClothAdapter->GetCurrentMask())
581   Вызывает Mask->SetValue(VertexIndex, Value)
```

<a id="sym-1014010"></a>

## FClothPainter::OnAssetSelectionChanged

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 585 · function

```
void FClothPainter::OnAssetSelectionChanged(UClothingAssetCommon * InNewSelectedAsset,int32 InAssetLod,int32 InMaskIndex)
```

AST · строки 585–620

```
587 Объявляет — TSharedPtr<FClothMeshPaintAdapter> ClothAdapter = StaticCastSharedPtr<FClothMeshPaintAdapter>(Adapter);
588 Если (ClothAdapter.IsValid() && InNewSelectedAsset && InNewSelectedAsset->IsValidLod(InAssetLod))
592   Если (InNewSelectedAsset->LodData.IsValidIndex(InAssetLod) && InNewSelectedAsset->LodData[InAssetLod].PointWeightMaps.IsValidIndex(InMaskIndex))
595     Объявляет — const FGuid NewGuid = InNewSelectedAsset->GetAssetGuid();
596     Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(SkeletalMeshComponent->SelectedClothingGuidForPainting, true)
597     Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(NewGuid, false)
599     Записывает в SkeletalMeshComponent->bDisableClothSimulation значение true
600     Записывает в SkeletalMeshComponent->bShowClothData значение true
601     Записывает в SkeletalMeshComponent->SelectedClothingGuidForPainting значение NewGuid
602     Записывает в SkeletalMeshComponent->SelectedClothingLodForPainting значение InAssetLod
603     Записывает в SkeletalMeshComponent->SelectedClothingLodMaskForPainting значение InMaskIndex
604     Вызывает SkeletalMeshComponent->RefreshSelectedClothingSkinnedPositions()
606     Вызывает ClothAdapter->SetSelectedClothingAsset(NewGuid, InAssetLod, InMaskIndex)
608     Перебор — for(TSharedPtr<FClothPaintToolBase> Tool : Tools)
610       Вызывает Tool->OnMeshChanged()
612     Завершает вызов без значения
617 Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(SkeletalMeshComponent->SelectedClothingGuidForPainting, true)
618 Записывает в SkeletalMeshComponent->SelectedClothingGuidForPainting значение FGuid()
619 Записывает в SkeletalMeshComponent->bDisableClothSimulation значение false
```

<a id="sym-1014011"></a>

## FClothPainter::FClothPainter

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 43 · prototype

```
FClothPainter::FClothPainter()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013983)

<a id="sym-1014012"></a>

## FClothPainter::~FClothPainter

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 44 · prototype

```
FClothPainter::~FClothPainter()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013984)

<a id="sym-1014013"></a>

## FClothPainter::Init

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 46 · prototype

```
void FClothPainter::Init()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013985)

<a id="sym-1014014"></a>

## FClothPainter::PaintInternal

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 50 · prototype

```
bool FClothPainter::PaintInternal(const FVector & InCameraOrigin,const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintAction PaintAction,float PaintStrength)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013986)

<a id="sym-1014015"></a>

## FClothPainter::EnterPaintMode

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 55 · prototype

```
void FClothPainter::EnterPaintMode()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013992)

Комментарий исходника

```
Mode transition, called by the paint mode as painting is enabled and disabled
```

<a id="sym-1014016"></a>

## FClothPainter::ExitPaintMode

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 56 · prototype

```
void FClothPainter::ExitPaintMode()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013993)

<a id="sym-1014017"></a>

## FClothPainter::RecalculateAutoViewRange

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 59 · prototype

```
void FClothPainter::RecalculateAutoViewRange()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013994)

Комментарий исходника

```
Called to update the auto view min/max values
```

<a id="sym-1014018"></a>

## FClothPainter::Tick

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 62 · prototype

```
void FClothPainter::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013995)

Комментарий исходника

```
IMeshPainter interface
```

<a id="sym-1014019"></a>

## FClothPainter::FinishPainting

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 63 · prototype

```
void FClothPainter::FinishPainting()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013996)

<a id="sym-1014020"></a>

## FClothPainter::ActorSelected

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 64 · function

```
void FClothPainter::ActorSelected(AActor * Actor)
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1014021"></a>

## FClothPainter::ActorDeselected

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 65 · function

```
void FClothPainter::ActorDeselected(AActor * Actor)
```

Границы Ctags · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1014022"></a>

## FClothPainter::Reset

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 66 · prototype

```
void FClothPainter::Reset()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013997)

<a id="sym-1014023"></a>

## FClothPainter::GetMeshAdapterForComponent

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 67 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FClothPainter::GetMeshAdapterForComponent(const UMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013998)

<a id="sym-1014024"></a>

## FClothPainter::AddReferencedObjects

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 68 · prototype

```
void FClothPainter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013999)

<a id="sym-1014025"></a>

## FClothPainter::GetBrushSettings

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 69 · prototype

```
UPaintBrushSettings * FClothPainter::GetBrushSettings()
```

[Разбор связанной реализации](symbols-1014.md#sym-1014000)

<a id="sym-1014026"></a>

## FClothPainter::GetPainterSettings

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 70 · prototype

```
UMeshPaintSettings * FClothPainter::GetPainterSettings()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014001)

<a id="sym-1014027"></a>

## FClothPainter::GetWidget

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 71 · prototype

```
TSharedPtr<class SWidget> FClothPainter::GetWidget()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014002)

<a id="sym-1014028"></a>

## FClothPainter::GetHitResult

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 72 · prototype

```
const FHitResult FClothPainter::GetHitResult(const FVector & Origin,const FVector & Direction)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014003)

<a id="sym-1014029"></a>

## FClothPainter::Refresh

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 73 · prototype

```
void FClothPainter::Refresh()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014004)

<a id="sym-1014030"></a>

## FClothPainter::Render

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 74 · prototype

```
void FClothPainter::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014005)

<a id="sym-1014031"></a>

## FClothPainter::InputKey

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 75 · prototype

```
bool FClothPainter::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014006)

<a id="sym-1014032"></a>

## FClothPainter::SetSkeletalMeshComponent

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 79 · prototype

```
void FClothPainter::SetSkeletalMeshComponent(UDebugSkelMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013989)

Комментарий исходника

```
Sets the debug skeletal mesh to which we should currently paint
```

<a id="sym-1014033"></a>

## FClothPainter::GetSkeletalMesh

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 82 · prototype

```
USkeletalMesh * FClothPainter::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013990)

Комментарий исходника

```
Gets the skeletal mesh of the current skeletal mesh component
```

<a id="sym-1014034"></a>

## FClothPainter::CreatePaintParameters

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 85 · prototype

```
FMeshPaintParameters FClothPainter::CreatePaintParameters(const struct FHitResult & HitResult,const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection,float PaintStrength)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014007)

Комментарий исходника

```
Creates paint parameters for the current setup
```

<a id="sym-1014035"></a>

## FClothPainter::GetPropertyValue

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 88 · prototype

```
float FClothPainter::GetPropertyValue(int32 VertexIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014008)

Комментарий исходника

```
Retrieves the property value from the Cloth asset for the given EPaintableClothProperty
```

<a id="sym-1014036"></a>

## FClothPainter::SetPropertyValue

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 90 · prototype

```
void FClothPainter::SetPropertyValue(int32 VertexIndex,const float Value)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014009)

Комментарий исходника

```
Sets the EPaintableClothProperty property within the Clothing asset to Value
```

<a id="sym-1014037"></a>

## FClothPainter::SetIsPainting

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 93 · function

```
void FClothPainter::SetIsPainting(bool bInPainting)
```

Выполняет присваивание bArePainting из bInPainting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в bArePainting значение bInPainting
```

<a id="sym-1014038"></a>

## FClothPainter::GetSelectedTool

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 96 · function

```
const TSharedPtr<FClothPaintToolBase> FClothPainter::GetSelectedTool() const
```

AST · строки 96–96

```
96 Возвращает SelectedTool
```

<a id="sym-1014039"></a>

## FClothPainter::GetAdapter

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 99 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FClothPainter::GetAdapter() const
```

AST · строки 99–99

```
99 Возвращает Adapter
```

<a id="sym-1014040"></a>

## FClothPainter::OnAssetSelectionChanged

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 102 · prototype

```
void FClothPainter::OnAssetSelectionChanged(UClothingAssetCommon * InNewSelectedAsset,int32 InAssetLod,int32 MaskIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014010)

Комментарий исходника

```
When a different clothing asset is selected in the UI the painter should refresh the adapter
```

<a id="sym-1014041"></a>

## FClothPainter::OnAssetMaskSelectionChanged

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 103 · function

```
void FClothPainter::OnAssetMaskSelectionChanged()
```

Границы Ctags · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-1014042"></a>

## FClothPainter::GetViewportText

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 107 · function

```
FText FClothPainter::GetViewportText() const
```

AST · строки 107–107

```
107 Возвращает CachedHoveredClothValueText
```

<a id="sym-1014043"></a>

## FClothPainter::RefreshClothingAssets

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 112 · prototype

```
void FClothPainter::RefreshClothingAssets()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013991)

Комментарий исходника

```
Rebuild the list of editable clothing assets from the current mesh
```

<a id="sym-1014044"></a>

## FClothPainter::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 115 · prototype

```
FPerVertexPaintAction FClothPainter::GetPaintAction(const FMeshPaintParameters & InPaintParams)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013987)

Комментарий исходника

```
Get the action defined by the selected tool that we should run when we paint
```

<a id="sym-1014045"></a>

## FClothPainter::SetTool

Source/Editor/ClothPainter/Private/ClothPainter.h, строка 121 · prototype

```
void FClothPainter::SetTool(TSharedPtr<FClothPaintToolBase> InTool)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013988)

Комментарий исходника

```
Sets the currently selected paint tool
NOTE: InTool *must* have been registered by adding it to the Tools array
```

<a id="sym-1014046"></a>

## FClothPainterCommands::RegisterCommands

Source/Editor/ClothPainter/Private/ClothPainterCommands.cpp, строка 10 · function

```
void FClothPainterCommands::RegisterCommands()
```

AST · строки 10–13

```
12 Вызывает UI_COMMAND(TogglePaintMode, "Enable Cloth Paint", "Toggles between selection and clothing paint modes.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1014047"></a>

## FClothPainterCommands::Get

Source/Editor/ClothPainter/Private/ClothPainterCommands.cpp, строка 15 · function

```
const FClothPainterCommands & FClothPainterCommands::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает TCommands<FClothPainterCommands>::Get()
```

<a id="sym-1014048"></a>

## FClothPainterCommands::FClothPainterCommands

Source/Editor/ClothPainter/Private/ClothPainterCommands.h, строка 18 · function

```
FClothPainterCommands::FClothPainterCommands()
```

AST · строки 18–22

```
19 Инициализирует — : TCommands<FClothPainterCommands>(TEXT("ClothPainterTools"), NSLOCTEXT("Contexts", "ClothPainter", "Cloth Painter"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-1014049"></a>

## FClothPainterCommands::RegisterCommands

Source/Editor/ClothPainter/Private/ClothPainterCommands.h, строка 24 · prototype

```
void FClothPainterCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014046)

<a id="sym-1014050"></a>

## FClothPainterCommands::Get

Source/Editor/ClothPainter/Private/ClothPainterCommands.h, строка 25 · prototype

```
const FClothPainterCommands & FClothPainterCommands::Get()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014047)

<a id="sym-1014051"></a>

## IMPLEMENT_MODULE

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FClothPaintingModule,ClothPainter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1014052"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnToggleClothPaintMode,bool)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnToggleClothPaintMode,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1014053"></a>

## FClothPaintTabSummoner::FClothPaintTabSummoner

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 56 · function

```
FClothPaintTabSummoner::FClothPaintTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 56–61

```
57 Инициализирует — : FWorkflowTabFactory(TabName, InHostingApp)
59 Записывает в TabLabel значение LOCTEXT("ClothPaintTabLabel", "Clothing")
60 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SkeletalMesh")
```

<a id="sym-1014054"></a>

## FClothPaintTabSummoner::CreateTabBody

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 63 · function

```
TSharedRef<SWidget> FClothPaintTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 63–66

```
65 Возвращает SNew(SClothPaintTab).InHostingApp(HostingApp)
```

<a id="sym-1014055"></a>

## FClothPaintTabSummoner::GetTabToolTipText

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 68 · function

```
FText FClothPaintTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ClothPaintTabToolTip", "Tab for Painting Cloth properties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("ClothPaintTabToolTip", "Tab for Painting Cloth properties")
```

<a id="sym-1014056"></a>

## FClothPaintTabSummoner::CreateFactory

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 73 · function

```
TSharedPtr<FWorkflowTabFactory> FClothPaintTabSummoner::CreateFactory(TSharedPtr<FAssetEditorToolkit> InAssetEditor)
```

AST · строки 73–76

```
75 Возвращает MakeShareable(new FClothPaintTabSummoner(InAssetEditor))
```

<a id="sym-1014057"></a>

## FClothPaintingModule::StartupModule

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 83 · function

```
void FClothPaintingModule::StartupModule()
```

AST · строки 83–101

```
85 Вызывает SetupMode()
88 Вызывает ClothPaintToolCommands::RegisterClothPaintToolCommands()
89 Вызывает FClothPainterCommands::Register()
91 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FClothPaintingModule::RegisterMenus))
93 Если (!SkelMeshEditorExtenderHandle.IsValid())
95   Объявляет — ISkeletalMeshEditorModule& SkelMeshEditorModule = FModuleManager::Get().LoadModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
96   Объявляет — TArray<ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender>& Extenders = SkelMeshEditorModule.GetAllSkeletalMeshEditorToolbarExtenders();
98   Вызывает Extenders.Add(ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender::CreateRaw(this, &FClothPaintingModule::ExtendSkelMeshEditorToolbar))
99   Записывает в SkelMeshEditorExtenderHandle значение Extenders.Last().GetHandle()
```

<a id="sym-1014058"></a>

## FClothPaintingModule::SetupMode

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 103 · function

```
void FClothPaintingModule::SetupMode()
```

AST · строки 103–110

```
106 Записывает в Extender значение FWorkflowApplicationModeExtender::CreateRaw(this, &FClothPaintingModule::ExtendApplicationMode)
107 Вызывает FWorkflowCentricApplication::GetModeExtenderList().Add(Extender)
109 Вызывает FEditorModeRegistry::Get().RegisterMode<FClothingPaintEditMode>(PaintModeID, LOCTEXT("ClothPaintEditMode", "Cloth Painting"), FSlateIcon(), false)
```

<a id="sym-1014059"></a>

## FClothPaintingModule::ExtendApplicationMode

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 112 · function

```
TSharedRef<FApplicationMode> FClothPaintingModule::ExtendApplicationMode(const FName ModeName,TSharedRef<FApplicationMode> InMode)
```

AST · строки 112–122

```
115 Если (ModeName == TEXT("SkeletalMeshEditorMode"))
117   Вызывает InMode->AddTabFactory(FCreateWorkflowTabFactory::CreateStatic(&FClothPaintTabSummoner::CreateFactory))
118   Вызывает RegisteredApplicationModes.Add(InMode)
121 Возвращает InMode
```

<a id="sym-1014060"></a>

## FClothPaintingModule::ExtendSkelMeshEditorToolbar

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 124 · function

```
TSharedRef<FExtender> FClothPaintingModule::ExtendSkelMeshEditorToolbar(const TSharedRef<FUICommandList> InCommandList,TSharedRef<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

AST · строки 124–138

```
127 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
129 Объявляет — TWeakPtr<ISkeletalMeshEditor> Ptr(InSkeletalMeshEditor);
131 Вызывает InCommandList->MapAction(FClothPainterCommands::Get().TogglePaintMode, FExecuteAction::CreateRaw(this, &FClothPaintingModule::OnToggleMode, Ptr), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FClothPaintingModule::IsPaintModeActive, Ptr) )
137 Возвращает ToolbarExtender.ToSharedRef()
```

<a id="sym-1014061"></a>

## FClothPaintingModule::RegisterMenus

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 140 · function

```
void FClothPaintingModule::RegisterMenus()
```

AST · строки 140–161

```
142 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
144 Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->ExtendMenu("AssetEditor.SkeletalMeshEditor.ToolBar");
146 Объявляет — FToolMenuSection& Section = Toolbar->FindOrAddSection("SkeletalMesh");
147 Вызывает Section.AddDynamicEntry("TogglePaintMode", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>(); if (Context && Context->SkeletalMeshEditor.IsValid()) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FClothPainterCommands::Get().TogglePaintMode, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FClothPaintingModule::GetPaintToolsButtonText, Context->SkeletalMeshEditor)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FClothPaintingModule::GetPaintToolsButtonToolTip, Context->SkeletalMeshEditor)), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MeshPaint.Brush") )); } }))
```

<a id="sym-1014062"></a>

## FClothPaintingModule::RegisterMenus::__anoncf9d100c0102

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 148 · function

```
FClothPaintingModule::RegisterMenus::__anoncf9d100c0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 148–159

```
147 Захват лямбды — [this]
149 Объявляет — USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>();
150 Если (Context && Context->SkeletalMeshEditor.IsValid())
152   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FClothPainterCommands::Get().TogglePaintMode, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FClothPaintingModule::GetPaintToolsButtonText, Context->SkeletalMeshEditor)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FClothPaintingModule::GetPaintToolsButtonToolTip, Context->SkeletalMeshEditor)), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MeshPaint.Brush") ))
```

<a id="sym-1014063"></a>

## FClothPaintingModule::GetPaintToolsButtonText

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 163 · function

```
FText FClothPaintingModule::GetPaintToolsButtonText(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

AST · строки 163–171

```
165 Если (IsPaintModeActive(InSkeletalMeshEditor))
167   Возвращает LOCTEXT("ToggleButton_Deactivate", "Deactivate Cloth Paint")
170 Возвращает LOCTEXT("ToggleButton_Activate", "Activate Cloth Paint")
```

<a id="sym-1014064"></a>

## FClothPaintingModule::GetPaintToolsButtonToolTip

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 173 · function

```
FText FClothPaintingModule::GetPaintToolsButtonToolTip(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

AST · строки 173–181

```
175 Если (IsPaintModeActive(InSkeletalMeshEditor))
177   Возвращает LOCTEXT("ToggleButton_Deactivate_ToolTip", "Deactivate the cloth paint tool, and go back to the current selection mode.")
180 Возвращает LOCTEXT("ToggleButton_Activate_ToolTip", "Activate the cloth paint tool, and open the Clothing window to allow selection of the clothing assets and of their paint targets.")
```

<a id="sym-1014065"></a>

## FClothPaintingModule::IsPaintModeActive

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 183 · function

```
bool FClothPaintingModule::IsPaintModeActive(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

AST · строки 183–193

```
185 Если (!GetActiveClothTab(InSkeletalMeshEditor, false /* don't invoke tab*/).IsValid())
188   Возвращает false
191 Объявляет — TSharedPtr<ISkeletalMeshEditor> SkeletalMeshEditor = InSkeletalMeshEditor.Pin();
192 Возвращает SkeletalMeshEditor.IsValid() && SkeletalMeshEditor->GetEditorModeManager().IsModeActive(PaintModeID)
```

<a id="sym-1014066"></a>

## FClothPaintingModule::OnToggleMode

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 195 · function

```
void FClothPaintingModule::OnToggleMode(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

AST · строки 195–214

```
197 Объявляет — ISkeletalMeshEditor* SkeletalMeshEditor = InSkeletalMeshEditor.Pin().Get();
198 Объявляет — FEditorModeTools& ModeManager = SkeletalMeshEditor->GetEditorModeManager();
200 Если (!IsPaintModeActive(InSkeletalMeshEditor))
202   Вызывает ModeManager.ActivateMode(PaintModeID, true)
203   Объявляет — FClothingPaintEditMode* PaintMode = (FClothingPaintEditMode*)SkeletalMeshEditor->GetEditorModeManager().GetActiveMode(PaintModeID);
204   Если (PaintMode)
206     Вызывает PaintMode->SetPersonaToolKit(SkeletalMeshEditor->GetPersonaToolkit())
207     Вызывает PaintMode->SetupClothPaintTab(GetActiveClothTab(InSkeletalMeshEditor))
210 Иначе
212   Вызывает ModeManager.DeactivateMode(PaintModeID)
```

<a id="sym-1014067"></a>

## FClothPaintingModule::GetActiveClothTab

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 216 · function

```
TSharedPtr<SClothPaintTab> FClothPaintingModule::GetActiveClothTab(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor,bool bInvoke) const
```

AST · строки 216–240

```
218 Объявляет — TSharedPtr<FTabManager> TabManager = InSkeletalMeshEditor.Pin()->GetTabManager();
220 Если (bInvoke)
222   Вызывает TabManager->TryInvokeTab(FTabId(FClothPaintTabSummoner::TabName))
227 Если (TabManager->HasTabSpawner(FClothPaintTabSummoner::TabName))
229   Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(FTabId(FClothPaintTabSummoner::TabName));
231   Если (Tab.IsValid())
233     Объявляет — TSharedPtr<SWidget> TabContent = Tab->GetContent();
234     Объявляет — TSharedPtr<SClothPaintTab> ClothingTab = StaticCastSharedPtr<SClothPaintTab>(TabContent);
235     Возвращает ClothingTab
239 Возвращает nullptr
```

<a id="sym-1014068"></a>

## FClothPaintingModule::ShutdownModule

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 242 · function

```
void FClothPaintingModule::ShutdownModule()
```

AST · строки 242–257

```
244 Вызывает ShutdownMode()
246 Вызывает UToolMenus::UnRegisterStartupCallback(this)
247 Вызывает UToolMenus::UnregisterOwner(this)
250 Объявляет — ISkeletalMeshEditorModule* SkelMeshEditorModule = FModuleManager::GetModulePtr<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
251 Если (SkelMeshEditorModule)
253   Объявляет — TArray<ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender>& Extenders = SkelMeshEditorModule->GetAllSkeletalMeshEditorToolbarExtenders();
255   Вызывает Extenders.RemoveAll([this](const ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender& InDelegate) {return InDelegate.GetHandle() == SkelMeshEditorExtenderHandle; })
```

<a id="sym-1014069"></a>

## FClothPaintingModule::ShutdownModule::__anoncf9d100c0202

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 255 · function

```
FClothPaintingModule::ShutdownModule::__anoncf9d100c0202(const ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender& InDelegate)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Возвращает InDelegate.GetHandle() == SkelMeshEditorExtenderHandle
```

<a id="sym-1014070"></a>

## FClothPaintingModule::ShutdownMode

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 259 · function

```
void FClothPaintingModule::ShutdownMode()
```

AST · строки 259–280

```
262 Вызывает FWorkflowCentricApplication::GetModeExtenderList().RemoveAll([this](FWorkflowApplicationModeExtender& StoredExtender) { return StoredExtender.GetHandle() == Extender.GetHandle(); })
268 Перебор — for(TWeakPtr<FApplicationMode> WeakMode : RegisteredApplicationModes)
270   Если (WeakMode.IsValid())
272     Объявляет — TSharedPtr<FApplicationMode> Mode = WeakMode.Pin();
273     Вызывает Mode->RemoveTabFactory(FClothPaintTabSummoner::TabName)
277 Вызывает RegisteredApplicationModes.Empty()
279 Вызывает FEditorModeRegistry::Get().UnregisterMode(PaintModeID)
```

<a id="sym-1014071"></a>

## FClothPaintingModule::ShutdownMode::__anoncf9d100c0302

Source/Editor/ClothPainter/Private/ClothPaintingModule.cpp, строка 263 · function

```
FClothPaintingModule::ShutdownMode::__anoncf9d100c0302(FWorkflowApplicationModeExtender& StoredExtender)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [this]
264 Возвращает StoredExtender.GetHandle() == Extender.GetHandle()
```

<a id="sym-1014072"></a>

## ForEachClothingAssetExporter

Source/Editor/ClothPainter/Private/ClothingAssetExporter.cpp, строка 31 · function

```
void ForEachClothingAssetExporter(TFunctionRef<void (UClass *)> Function)
```

AST · строки 31–52

```
34 Объявляет — const TArray<IClothingAssetExporterClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingAssetExporterClassProvider>(IClothingAssetExporterClassProvider::FeatureName);
35 Перебор — for (const IClothingAssetExporterClassProvider* const ClassProvider : ClassProviders)
37   Если (!ClassProvider)
39     Переходит к следующей итерации — continue;
41   Если (const TSubclassOf<UClothingAssetExporter> ClothingAssetExporterClass = ClassProvider->GetClothingAssetExporterClass())
43     Объявляет — UClothingAssetExporter* const ClothingAssetExporter = ClothingAssetExporterClass->GetDefaultObject<UClothingAssetExporter>();
44     Если (ClothingAssetExporter)
46       Объявляет — UClass* const ExportedType = ClothingAssetExporter->GetExportedType();
48       Вызывает Function(ExportedType)
```

<a id="sym-1014073"></a>

## ExportClothingAsset

Source/Editor/ClothPainter/Private/ClothingAssetExporter.cpp, строка 54 · function

```
void ExportClothingAsset(const UClothingAssetBase * ClothingAsset,UClass * ExportedType)
```

AST · строки 54–146

```
56 Если (!ClothingAsset || !ExportedType)
58   Завершает вызов без значения
62 Объявляет — FSaveAssetDialogConfig ExportClothingAssetDialogConfig;
64 Объявляет — const FString PackageName = ClothingAsset->GetOutermost()->GetName();
65 Записывает в ExportClothingAssetDialogConfig.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
66 Записывает в ExportClothingAssetDialogConfig.DefaultAssetName значение ClothingAsset->GetName()
67 Вызывает ExportClothingAssetDialogConfig.AssetClassNames.Add(ExportedType->GetClassPathName())
68 Записывает в ExportClothingAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
69 Записывает в ExportClothingAssetDialogConfig.DialogTitleOverride значение LOCTEXT("ExportClothingAssetDialogTitle", "Export Clothing Asset As")
72 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
74 Объявляет — FString NewPackageName;
75 Объявляет — FText OutError;
76 Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
78   Объявляет — const FString ExportClothingAssetPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(ExportClothingAssetDialogConfig);
79   Если (ExportClothingAssetPath.IsEmpty())
81     Завершает вызов без значения
83   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(ExportClothingAssetPath)
87 Если (UPackage* const Package = LoadPackage(nullptr, *NewPackageName, LOAD_Quiet | LOAD_EditorOnly))
89   Если (USkinnedAsset* const SkinnedAsset = Cast<USkinnedAsset>(Package->FindAssetInPackage()))
92     Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkinnedAsset })
97 Объявляет — UClothingAssetExporter* ClothingAssetExporter = nullptr;
99 Объявляет — const TArray<IClothingAssetExporterClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingAssetExporterClassProvider>(IClothingAssetExporterClassProvider::FeatureName);
100 Перебор — for (IClothingAssetExporterClassProvider* const ClassProvider : ClassProviders)
102   Если (!ClassProvider)
104     Переходит к следующей итерации — continue;
106   Если (const TSubclassOf<UClothingAssetExporter> ClothingAssetExporterClass = ClassProvider->GetClothingAssetExporterClass())
108     Объявляет — UClothingAssetExporter* const ClothingAssetExporterCandidate = ClothingAssetExporterClass->GetDefaultObject<UClothingAssetExporter>();
110     Если (ClothingAssetExporterCandidate && ExportedType == ClothingAssetExporterCandidate->GetExportedType())
112       Записывает в ClothingAssetExporter значение ClothingAssetExporterCandidate
113       Выходит из ближайшего цикла или switch — break;
118 Если (!ClothingAssetExporter)
120   Объявляет — const FText TitleMessage = LOCTEXT("ClothingAssetExporterTitleMessage", "Error Exporting Clothing Asset");
121   Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("ClothingAssetExporterErrorMessage", "The Asset's exporter for type {0} cannot be found anymore. Check that the plugin hasn't been unloaded."), FText::FromName(ExportedType->GetFName()));
122   Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, ErrorMessage, TitleMessage)
123   Завершает вызов без значения
127 Объявляет — const FName NewAssetName(FPackageName::GetLongPackageAssetName(NewPackageName));
128 Объявляет — UPackage* const NewPackage = CreatePackage(*NewPackageName);
130 Объявляет — UObject* const NewAsset = NewObject<UObject>(NewPackage, ExportedType, NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
132 Вызывает NewAsset->MarkPackageDirty()
135 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
138 Вызывает ClothingAssetExporter->Export(ClothingAsset, NewAsset)
141 Объявляет — TArray<UPackage*> PackagesToSave;
142 Вызывает PackagesToSave.Add(NewAsset->GetOutermost())
143 Объявляет — constexpr bool bCheckDirty = false;
144 Объявляет — constexpr bool bPromptToSave = false;
145 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-1014074"></a>

## FClothingAssetListCommands::RegisterCommands

Source/Editor/ClothPainter/Private/ClothingAssetListCommands.cpp, строка 17 · function

```
void FClothingAssetListCommands::RegisterCommands()
```

AST · строки 17–57

```
19 Вызывает UI_COMMAND(DeleteAsset, "Delete Asset", "Delete a Clothing Data from the mesh.", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(DeleteAssetLastLod, "Delete Asset's Last LOD", "Delete the last clothing Data LOD.", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(RebuildAssetParams, "Rebuild Asset Parameter Masks", "Takes the parameter masks in LOD0 and creates masks in all lower LODs to match, casting those parameter masks to the new mesh.", EUserInterfaceActionType::Button, FInputChord())
24 Объявляет — const TArray<IClothingAssetExporterClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingAssetExporterClassProvider>(IClothingAssetExporterClassProvider::FeatureName);
25 Объявляет — const int32 NumClassProviders = ClassProviders.Num();
26 Вызывает ExportAssets.Reserve(NumClassProviders)
28 Перебор — for (const IClothingAssetExporterClassProvider* const ClassProvider : ClassProviders)
30   Если (ClassProvider)
32     Если (const TSubclassOf<UClothingAssetExporter> ClothingAssetExporterClass = ClassProvider->GetClothingAssetExporterClass())
34       Объявляет — UClothingAssetExporter* const ClothingAssetExporter = ClothingAssetExporterClass->GetDefaultObject<UClothingAssetExporter>();
35       Если (ClothingAssetExporter)
37         Объявляет — UClass* ExportedType = ClothingAssetExporter->GetExportedType();
38         Объявляет — const FName CommandName = ExportedType->GetFName();
39         Объявляет — const FText ShortName = FText::Format(LOCTEXT("ExportToClothAssetType", "Export To {0}"), FText::FromName(CommandName));
40         Объявляет — const FText Description = FText::Format(LOCTEXT("ExportToClothAssetTypeDescription", "Export the selected Clothing Data to the {0} asset type."), FText::FromName(CommandName));
42         Объявляет — TSharedPtr<FUICommandInfo>& CommandId = ExportAssets.Add(CommandName);
44         Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), CommandId, CommandName, ShortName, Description, FSlateIcon(), EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1014075"></a>

## FClothingAssetListCommands::FClothingAssetListCommands

Source/Editor/ClothPainter/Private/ClothingAssetListCommands.h, строка 19 · function

```
FClothingAssetListCommands::FClothingAssetListCommands()
```

AST · строки 19–25

```
20 Инициализирует — : TCommands<FClothingAssetListCommands>( TEXT("ClothAssetList"), NSLOCTEXT("Contexts", "ClothAssetList", "Clothing Asset List"), NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-1014076"></a>

## FClothingAssetListCommands::RegisterCommands

Source/Editor/ClothPainter/Private/ClothingAssetListCommands.h, строка 27 · prototype

```
void FClothingAssetListCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014074)

<a id="sym-1014077"></a>

## FClothingPaintEditMode::FClothingPaintEditMode

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 29 · function

```
FClothingPaintEditMode::FClothingPaintEditMode()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-1014078"></a>

## FClothingPaintEditMode::~FClothingPaintEditMode

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 34 · function

```
FClothingPaintEditMode::~FClothingPaintEditMode()
```

AST · строки 34–41

```
36 Если (ClothPainter.IsValid())
39   Записывает в ClothPainter значение nullptr
```

<a id="sym-1014079"></a>

## FClothingPaintEditMode::GetAnimPreviewScene

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 43 · function

```
class:IPersonaPreviewScene * FClothingPaintEditMode::GetAnimPreviewScene() const
```

AST · строки 43–46

```
45 Возвращает static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-1014080"></a>

## FClothingPaintEditMode::Initialize

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 48 · function

```
void FClothingPaintEditMode::Initialize()
```

AST · строки 48–54

```
50 Записывает в ClothPainter значение MakeShared<FClothPainter>()
51 Записывает в MeshPainter значение ClothPainter.Get()
53 Вызывает ClothPainter->Init()
```

<a id="sym-1014081"></a>

## FClothingPaintEditMode::GetToolkit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 56 · function

```
TSharedPtr<class FModeToolkit> FClothingPaintEditMode::GetToolkit()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–59

```
58 Возвращает nullptr
```

<a id="sym-1014082"></a>

## FClothingPaintEditMode::SetPersonaToolKit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 61 · function

```
void FClothingPaintEditMode::SetPersonaToolKit(class TSharedPtr<IPersonaToolkit> InToolkit)
```

Выполняет присваивание PersonaToolkit из InToolkit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в PersonaToolkit значение InToolkit
```

<a id="sym-1014083"></a>

## FClothingPaintEditMode::SetupClothPaintTab

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 66 · function

```
void FClothingPaintEditMode::SetupClothPaintTab(TSharedPtr<SClothPaintTab> InClothPaintTab)
```

AST · строки 66–70

```
68 Записывает в ClothPaintTab значение InClothPaintTab
69 Вызывает ClothPaintTab.Pin().Get()->EnterPaintMode()
```

<a id="sym-1014084"></a>

## FClothingPaintEditMode::Enter

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 72 · function

```
void FClothingPaintEditMode::Enter()
```

AST · строки 72–93

```
74 Вызывает IMeshPaintEdMode::Enter()
76 Перебор — for (FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
78   Если (!ViewportClient || ViewportClient->GetModeTools() != GetModeManager() )
80     Переходит к следующей итерации — continue;
83   Вызывает ViewportClient->EngineShowFlags.DisableAdvancedFeatures()
86 Объявляет — IPersonaPreviewScene* Scene = GetAnimPreviewScene();
87 Если (Scene)
89   Вызывает ClothPainter->SetSkeletalMeshComponent(Scene->GetPreviewMeshComponent())
92 Вызывает ClothPainter->EnterPaintMode()
```

<a id="sym-1014085"></a>

## FClothingPaintEditMode::Exit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.cpp, строка 95 · function

```
void FClothingPaintEditMode::Exit()
```

AST · строки 95–168

```
97 Объявляет — IPersonaPreviewScene* Scene = GetAnimPreviewScene();
98 Если (Scene)
100   Объявляет — UDebugSkelMeshComponent* MeshComponent = Scene->GetPreviewMeshComponent();
102   Если (MeshComponent)
104     Записывает в MeshComponent->bDisableClothSimulation значение false
106     Если (USkeletalMesh* SkelMesh = MeshComponent->GetSkeletalMeshAsset())
108       Перебор — for(UClothingAssetBase* AssetBase : SkelMesh->GetMeshClothingAssets())
110         Если (UClothingAssetCommon* const ConcreteAsset = Cast<UClothingAssetCommon>(AssetBase))
112           Объявляет — constexpr bool bUpdateFixedVertData = true;
113           Объявляет — constexpr bool bInvalidateDerivedDataCache = true;
114           Вызывает ConcreteAsset->ApplyParameterMasks(bUpdateFixedVertData, bInvalidateDerivedDataCache)
119     Вызывает MeshComponent->ResetMeshSectionVisibility()
120     Записывает в MeshComponent->SelectedClothingGuidForPainting значение FGuid()
121     Записывает в MeshComponent->SelectedClothingLodForPainting значение INDEX_NONE
122     Записывает в MeshComponent->SelectedClothingLodMaskForPainting значение INDEX_NONE
126 Если (PersonaToolkit.IsValid())
128   Если (USkeletalMesh* SkelMesh = PersonaToolkit.Pin()->GetPreviewMesh())
130     Цикл — for(TObjectIterator<USkeletalMeshComponent> It; It; ++It)
132       Объявляет — USkeletalMeshComponent* Component = *It;
133       Если (Component && !Component->IsTemplate() && Component->GetSkeletalMeshAsset() == SkelMesh)
135         Вызывает Component->ReregisterComponent()
141 Перебор — for (FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
143   Если (!ViewportClient || ViewportClient->GetModeTools() != GetModeManager() )
145     Переходит к следующей итерации — continue;
148   Объявляет — const bool bEnablePostProcessing = UAssetViewerSettings::Get()->Profiles[GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex].bPostProcessingEnabled;
150   Если ( bEnablePostProcessing )
152     Вызывает ViewportClient->EngineShowFlags.EnableAdvancedFeatures()
154   Иначе
156     Вызывает ViewportClient->EngineShowFlags.DisableAdvancedFeatures()
160 Вызывает ClothPainter->ExitPaintMode()
162 Если (ClothPaintTab.IsValid())
164   Вызывает ClothPaintTab.Pin().Get()->ExitPaintMode()
167 Вызывает IMeshPaintEdMode::Exit()
```

<a id="sym-1014086"></a>

## FClothingPaintEditMode::FClothingPaintEditMode

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 15 · prototype

```
FClothingPaintEditMode::FClothingPaintEditMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014077)

<a id="sym-1014087"></a>

## FClothingPaintEditMode::~FClothingPaintEditMode

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 16 · prototype

```
FClothingPaintEditMode::~FClothingPaintEditMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014078)

<a id="sym-1014088"></a>

## FClothingPaintEditMode::Initialize

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 18 · prototype

```
void FClothingPaintEditMode::Initialize()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014080)

<a id="sym-1014089"></a>

## FClothingPaintEditMode::UsesToolkits

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 19 · function

```
bool FClothingPaintEditMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1014090"></a>

## FClothingPaintEditMode::GetToolkit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 20 · prototype

```
TSharedPtr<class FModeToolkit> FClothingPaintEditMode::GetToolkit()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014081)

<a id="sym-1014091"></a>

## FClothingPaintEditMode::SetPersonaToolKit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 22 · prototype

```
void FClothingPaintEditMode::SetPersonaToolKit(class TSharedPtr<IPersonaToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014082)

<a id="sym-1014092"></a>

## FClothingPaintEditMode::SetupClothPaintTab

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 23 · prototype

```
void FClothingPaintEditMode::SetupClothPaintTab(TSharedPtr<SClothPaintTab> InClothPaintTab)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014083)

<a id="sym-1014093"></a>

## FClothingPaintEditMode::Enter

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 25 · prototype

```
void FClothingPaintEditMode::Enter()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014084)

<a id="sym-1014094"></a>

## FClothingPaintEditMode::Exit

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 26 · prototype

```
void FClothingPaintEditMode::Exit()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014085)

<a id="sym-1014095"></a>

## FClothingPaintEditMode::GetAnimPreviewScene

Source/Editor/ClothPainter/Private/ClothingPaintEditMode.h, строка 32 · prototype

```
class:IPersonaPreviewScene * FClothingPaintEditMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014079)

<a id="sym-1014096"></a>

## FClothingMaskListItem::GetMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 93 · function

```
FPointWeightMap * FClothingMaskListItem::GetMask()
```

AST · строки 93–108

```
95 Если (UClothingAssetCommon* Asset = ClothingAsset.Get())
97   Если (Asset->IsValidLod(LodIndex))
99     Объявляет — FClothLODDataCommon& LodData = Asset->LodData[LodIndex];
100     Если (LodData.PointWeightMaps.IsValidIndex(MaskIndex))
102       Возвращает &LodData.PointWeightMaps[MaskIndex]
107 Возвращает nullptr
```

<a id="sym-1014097"></a>

## FClothingMaskListItem::GetMeshData

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 110 · function

```
FClothPhysicalMeshData * FClothingMaskListItem::GetMeshData()
```

AST · строки 110–114

```
112 Объявляет — UClothingAssetCommon* Asset = ClothingAsset.Get();
113 Возвращает Asset && Asset->IsValidLod(LodIndex) ? &Asset->LodData[LodIndex].PhysicalMeshData : nullptr
```

<a id="sym-1014098"></a>

## FClothingMaskListItem::GetOwningMesh

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 116 · function

```
USkeletalMesh * FClothingMaskListItem::GetOwningMesh()
```

AST · строки 116–120

```
118 Объявляет — UClothingAssetCommon* Asset = ClothingAsset.Get();
119 Возвращает Asset ? Cast<USkeletalMesh>(Asset->GetOuter()) : nullptr
```

<a id="sym-1014099"></a>

## SAssetListRow::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 126 · function

```
SAssetListRow::SLATE_BEGIN_ARGS(SAssetListRow)
```

AST · строки 126–127

```
127 Пустое тело функции.
```

<a id="sym-1014100"></a>

## SAssetListRow::SLATE_EVENT

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 128 · function

```
SAssetListRow::SLATE_EVENT(FSimpleDelegate,OnInvalidateList)
```

Границы Ctags · строки 128–153

```
133 Записывает в Item значение InItem
134 Записывает в OnInvalidateList значение InArgs._OnInvalidateList
136 Вызывает BindCommands()
138 Вызывает STableRow<TSharedPtr<FClothingAssetListItem>>::Construct( STableRow<TSharedPtr<FClothingAssetListItem>>::FArguments() .Content() [ SNew(SBox) .Padding(2.0f) [ SAssignNew(EditableText, SInlineEditableTextBlock) .Text(this, &SAssetListRow::GetAssetName) .OnTextCommitted(this, &SAssetListRow::OnCommitAssetName) .IsSelected(this, &SAssetListRow::IsSelected) ] ], InOwnerTable )
```

<a id="sym-1014101"></a>

## SAssetListRow::GetAssetName

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 155 · function

```
FText SAssetListRow::GetAssetName() const
```

AST · строки 155–163

```
157 Если (Item.IsValid())
159   Возвращает FText::FromString(Item->ClothingAsset->GetName())
162 Возвращает FText::GetEmpty()
```

<a id="sym-1014102"></a>

## SAssetListRow::OnCommitAssetName

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 165 · function

```
void SAssetListRow::OnCommitAssetName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 165–189

```
167 Если (Item.IsValid())
169   Если (UClothingAssetBase* const Asset = Item->ClothingAsset.Get())
171     Если (const FText TrimText = FText::TrimPrecedingAndTrailing(InText); !TrimText.IsEmpty())
173       Объявляет — const FString SanitizedName = ObjectTools::SanitizeObjectName(TrimText.ToString());
175       Если (Asset->GetName() != SanitizedName)
178         Объявляет — const FString NewName = StaticFindObject(UClothingAssetBase::StaticClass(), Asset->GetOuter(), *SanitizedName) ? MakeUniqueObjectName(Asset->GetOuter(), UClothingAssetBase::StaticClass(), FName(SanitizedName)).ToString() : SanitizedName;
182         Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("RenameClothingAsset_Transaction", "Rename Clothing Data."));
183         Вызывает Asset->Modify()
184         Вызывает Asset->Rename(*NewName, Asset->GetOuter())
```

<a id="sym-1014103"></a>

## SAssetListRow::BindCommands

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 191 · function

```
void SAssetListRow::BindCommands()
```

AST · строки 191–231

```
193 Вызывает check(!UICommandList.IsValid())
195 Записывает в UICommandList значение MakeShareable(new FUICommandList)
197 Объявляет — const FClothingAssetListCommands& Commands = FClothingAssetListCommands::Get();
199 Вызывает UICommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SAssetListRow::RenameAsset) )
204 Вызывает UICommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SAssetListRow::DeleteAsset) )
209 Вызывает UICommandList->MapAction( Commands.DeleteAssetLastLod, FExecuteAction::CreateSP(this, &SAssetListRow::DeleteAssetLastLod), FCanExecuteAction::CreateSP(this, &SAssetListRow::CanDeleteAssetLastLod) )
215 Вызывает UICommandList->MapAction( Commands.RebuildAssetParams, FExecuteAction::CreateSP(this, &SAssetListRow::RebuildLODParameters), FCanExecuteAction::CreateSP(this, &SAssetListRow::CanRebuildLODParameters) )
222 Вызывает ForEachClothingAssetExporter([this, &Commands](UClass* ExportedType) { if (const TSharedPtr<FUICommandInfo>* const CommandId = Commands.ExportAssets.Find(ExportedType->GetFName())) { UICommandList->MapAction( *CommandId, FExecuteAction::CreateSP(this, &SAssetListRow::ExportAsset, ExportedType)); } })
```

<a id="sym-1014104"></a>

## SAssetListRow::BindCommands::__anon6c0822a00102

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 223 · function

```
SAssetListRow::BindCommands::__anon6c0822a00102(UClass* ExportedType)
```

Лямбда AST · строки 223–230

```
222 Захват лямбды — [this, &Commands]
224 Если (const TSharedPtr<FUICommandInfo>* const CommandId = Commands.ExportAssets.Find(ExportedType->GetFName()))
226   Вызывает UICommandList->MapAction( *CommandId, FExecuteAction::CreateSP(this, &SAssetListRow::ExportAsset, ExportedType))
```

<a id="sym-1014105"></a>

## SAssetListRow::OnMouseButtonUp

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 233 · function

```
FReply SAssetListRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 233–270

```
235 Если (Item.IsValid() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
237   Объявляет — const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(Item->ClothingAsset.Get());
238   Объявляет — const int32 LastLodIndex = Asset ? Asset->GetNumLods() - 1 : INDEX_NONE;
240   Объявляет — const FClothingAssetListCommands& Commands = FClothingAssetListCommands::Get();
241   Объявляет — FMenuBuilder Builder(true, UICommandList);
243   Вызывает Builder.BeginSection(NAME_None, LOCTEXT("AssetActions_SectionName", "Actions"))
245   Вызывает Builder.AddMenuEntry(FGenericCommands::Get().Rename)
246   Вызывает Builder.AddSeparator()
247   Вызывает Builder.AddMenuEntry(FGenericCommands::Get().Delete)
248   Если (LastLodIndex > 0)
250     Вызывает Builder.AddMenuEntry(Commands.DeleteAssetLastLod, NAME_None, FText::Format(LOCTEXT("DeleteAssetLastLod", "Delete LOD{0}"), LastLodIndex))
253   Вызывает Builder.AddMenuEntry(Commands.RebuildAssetParams)
255   Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& CommandId : Commands.ExportAssets)
257     Вызывает Builder.AddMenuEntry(CommandId.Value)
260   Вызывает Builder.EndSection()
262   Объявляет — FWidgetPath Path = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
264   Вызывает FSlateApplication::Get().PushMenu(AsShared(), Path, Builder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
266   Возвращает FReply::Handled()
269 Возвращает STableRow<TSharedPtr<FClothingAssetListItem>>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1014106"></a>

## SAssetListRow::RenameAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 274 · function

```
void SAssetListRow::RenameAsset()
```

AST · строки 274–280

```
276 Если (EditableText)
278   Вызывает EditableText->EnterEditingMode()
```

<a id="sym-1014107"></a>

## SAssetListRow::DeleteAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 283 · function

```
void SAssetListRow::DeleteAsset()
```

AST · строки 283–340

```
286 Объявляет — auto SetSkelMeshSourceSectionUserData = [](FSkeletalMeshLODModel& LODModel, const int32 SectionIndex, const int32 OriginalSectionIndex) { FSkelMeshSourceSectionUserData& SourceSectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex); SourceSectionUserData.bDisabled = LODModel.Sections[SectionIndex].bDisabled; SourceSectionUserData.bCastShadow = LODModel.Sections[SectionIndex].bCastShadow; SourceSectionUserData.bVisibleInRayTracing = LODModel.Sections[SectionIndex].bVisibleInRayTracing; SourceSectionUserData.bRecomputeTangent = LODModel.Sections[SectionIndex].bRecomputeTangent; SourceSectionUserData.GenerateUpToLodIndex = LODModel.Sections[SectionIndex].GenerateUpToLodIndex; SourceSectionUserData.CorrespondClothAssetIndex = LODModel.Sections[SectionIndex].CorrespondClothAssetIndex; SourceSectionUserData.ClothingData = LODModel.Sections[SectionIndex].ClothingData; };
298 Если (UClothingAssetBase* Asset = Item->ClothingAsset.Get())
300   Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Asset->GetOuter()))
302     Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
303     Объявляет — int32 AssetIndex;
304     Если (SkelMesh->GetMeshClothingAssets().Find(Asset, AssetIndex))
306       Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("DeleteClothingAsset_Transaction", "Delete Clothing Data."));
307       Вызывает SkelMesh->Modify()
308       Вызывает Asset->Modify()
311       Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
312       Вызывает SkelMesh->PreEditChange(nullptr)
314       Вызывает Asset->UnbindFromSkeletalMesh(SkelMesh, INDEX_NONE, INDEX_NONE)
315       Вызывает SkelMesh->GetMeshClothingAssets().RemoveAt(AssetIndex)
316       Вызывает Asset->Rename(nullptr, GetTransientPackage())
317       Записывает в Asset значение nullptr
320       Если (FSkeletalMeshModel* Model = SkelMesh->GetImportedModel())
322         Перебор — for(FSkeletalMeshLODModel& LodModel : Model->LODModels)
324           Цикл — for (int32 SectionIndex = 0; SectionIndex < LodModel.Sections.Num(); ++SectionIndex)
326             Объявляет — FSkelMeshSection& Section = LodModel.Sections[SectionIndex];
327             Если (Section.CorrespondClothAssetIndex > AssetIndex)
329               Операция — --Section.CorrespondClothAssetIndex
331               Вызывает SetSkelMeshSourceSectionUserData(LodModel, SectionIndex, Section.OriginalDataSectionIndex)
336       Вызывает OnInvalidateList.ExecuteIfBound()
```

<a id="sym-1014108"></a>

## SAssetListRow::DeleteAsset::__anon6c0822a00202

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 287 · function

```
SAssetListRow::DeleteAsset::__anon6c0822a00202(FSkeletalMeshLODModel& LODModel, const int32 SectionIndex, const int32 OriginalSectionIndex)
```

Лямбда AST · строки 287–296

```
286 Захват лямбды — []
288 Объявляет — FSkelMeshSourceSectionUserData& SourceSectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
289 Записывает в SourceSectionUserData.bDisabled значение LODModel.Sections[SectionIndex].bDisabled
290 Записывает в SourceSectionUserData.bCastShadow значение LODModel.Sections[SectionIndex].bCastShadow
291 Записывает в SourceSectionUserData.bVisibleInRayTracing значение LODModel.Sections[SectionIndex].bVisibleInRayTracing
292 Записывает в SourceSectionUserData.bRecomputeTangent значение LODModel.Sections[SectionIndex].bRecomputeTangent
293 Записывает в SourceSectionUserData.GenerateUpToLodIndex значение LODModel.Sections[SectionIndex].GenerateUpToLodIndex
294 Записывает в SourceSectionUserData.CorrespondClothAssetIndex значение LODModel.Sections[SectionIndex].CorrespondClothAssetIndex
295 Записывает в SourceSectionUserData.ClothingData значение LODModel.Sections[SectionIndex].ClothingData
```

<a id="sym-1014109"></a>

## SAssetListRow::CanDeleteAssetLastLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 342 · function

```
bool SAssetListRow::CanDeleteAssetLastLod()
```

AST · строки 342–352

```
344 Если (Item.IsValid())
346   Если (UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(Item->ClothingAsset.Get()))
348     Возвращает Asset->GetNumLods() > 1
351 Возвращает false
```

<a id="sym-1014110"></a>

## SAssetListRow::DeleteAssetLastLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 354 · function

```
void SAssetListRow::DeleteAssetLastLod()
```

AST · строки 354–376

```
356 Если (Item.IsValid())
358   Если (UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(Item->ClothingAsset.Get()))
360     Если (ensure(Asset->GetNumLods() > 1))
362       Если (USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(Asset->GetOuter()))
364         Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkeletalMesh);
365         Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
366         Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("DeleteLastLod_Transaction", "Delete the last Clothing Data LOD."));
367         Вызывает SkeletalMesh->Modify()
368         Вызывает Asset->Modify()
369         Вызывает SkeletalMesh->PreEditChange(nullptr)
370         Вызывает Asset->RemoveLastLod()
371         Вызывает OnInvalidateList.ExecuteIfBound()
```

<a id="sym-1014111"></a>

## SAssetListRow::RebuildLODParameters

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 379 · function

```
void SAssetListRow::RebuildLODParameters()
```

AST · строки 379–418

```
381 Если (!Item.IsValid())
383   Завершает вызов без значения
386 Если (UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(Item->ClothingAsset.Get()))
388   Объявляет — const int32 NumLods = Asset->GetNumLods();
390   Цикл — for(int32 CurrIndex = 0; CurrIndex < NumLods - 1; ++CurrIndex)
392     Объявляет — FClothLODDataCommon& SourceLod = Asset->LodData[CurrIndex];
393     Объявляет — FClothLODDataCommon& DestLod = Asset->LodData[CurrIndex + 1];
395     Вызывает DestLod.PointWeightMaps.Reset()
397     Перебор — for(FPointWeightMap& SourceMask : SourceLod.PointWeightMaps)
399       Вызывает DestLod.PointWeightMaps.AddDefaulted()
400       Объявляет — FPointWeightMap& DestMask = DestLod.PointWeightMaps.Last();
402       Записывает в DestMask.Name значение SourceMask.Name
403       Записывает в DestMask.bEnabled значение SourceMask.bEnabled
404       Записывает в DestMask.CurrentTarget значение SourceMask.CurrentTarget
406       Объявляет — ClothingMeshUtils::FVertexParameterMapper ParameterMapper( DestLod.PhysicalMeshData.Vertices, DestLod.PhysicalMeshData.Normals, SourceLod.PhysicalMeshData.Vertices, SourceLod.PhysicalMeshData.Normals, SourceLod.PhysicalMeshData.Indices );
414       Вызывает ParameterMapper.Map(SourceMask.Values, DestMask.Values)
```

<a id="sym-1014112"></a>

## SAssetListRow::ExportAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 420 · function

```
void SAssetListRow::ExportAsset(UClass * ExportedType)
```

AST · строки 420–431

```
422 Если (!Item.IsValid() || !ExportedType)
424   Завершает вызов без значения
427 Если (const UClothingAssetBase* const ClothingAsset = Item->ClothingAsset.Get())
429   Вызывает ExportClothingAsset(ClothingAsset, ExportedType)
```

<a id="sym-1014113"></a>

## SAssetListRow::CanRebuildLODParameters

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 433 · function

```
bool SAssetListRow::CanRebuildLODParameters() const
```

AST · строки 433–449

```
435 Если (!Item.IsValid())
437   Возвращает false
440 Если (const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(Item->ClothingAsset.Get()))
442   Если (Asset->GetNumLods() > 1)
444     Возвращает true
448 Возвращает false
```

<a id="sym-1014114"></a>

## SMaskListRow::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 461 · function

```
SMaskListRow::SLATE_BEGIN_ARGS(SMaskListRow)
```

AST · строки 461–462

```
462 Пустое тело функции.
```

<a id="sym-1014115"></a>

## SMaskListRow::SLATE_EVENT

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 464 · function

```
SMaskListRow::SLATE_EVENT(FSimpleDelegate,OnInvalidateList)
```

Границы Ctags · строки 464–477

```
470 Записывает в OnInvalidateList значение InArgs._OnInvalidateList
471 Записывает в Item значение InItem
472 Записывает в AssetSelectorPtr значение InAssetSelector
474 Вызывает BindCommands()
476 Вызывает SMultiColumnTableRow<TSharedPtr<FClothingMaskListItem>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-1014116"></a>

## SMaskListRow::GenerateWidgetForColumn

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 483 · function

```
TSharedRef<SWidget> SMaskListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 483–527

```
485 Если (InColumnName == Column_Enabled)
487   Возвращает SNew(SBox) .Padding(2.f) [ SNew(SCheckBox) .IsEnabled(this, &SMaskListRow::IsMaskCheckboxEnabled, Item) .IsChecked(this, &SMaskListRow::IsMaskEnabledChecked, Item) .OnCheckStateChanged(this, &SMaskListRow::OnMaskEnabledCheckboxChanged, Item) .ToolTipText(LOCTEXT("MaskEnableCheckBox_ToolTip", "Sets whether this mask is enabled and can affect final parameters for its target parameter.")) ]
498 Если (InColumnName == Column_MaskName)
500   Возвращает SAssignNew(InlineText, SInlineEditableTextBlock) .Text(this, &SMaskListRow::GetMaskName) .OnTextCommitted(this, &SMaskListRow::OnCommitMaskName) .IsSelected(this, &SMultiColumnTableRow<TSharedPtr<FClothingMaskListItem>>::IsSelectedExclusively)
506 Если (InColumnName == Column_CurrentTarget)
509   Если (const TSharedPtr<const SClothAssetSelector> AssetSelector = AssetSelectorPtr.Pin())
511     Если (const TStrongObjectPtr<const UClothingAssetBase> ClothingAsset = AssetSelector->GetSelectedAsset().Pin())
513       Если (const UClothingSimulationFactory* const ClothingSimulationFactory = UClothingSimulationFactory::GetClothingSimulationFactory(ClothingAsset.Get()))
515         Объявляет — const UEnum* const Enum = ClothingSimulationFactory->GetWeightMapTargetEnum();
516         Объявляет — const FPointWeightMap* const Mask = Item->GetMask();
517         Если (Enum && Mask)
519           Возвращает SNew(STextBlock).Text(Enum->GetDisplayNameTextByValue((int64)Mask->CurrentTarget))
526 Возвращает SNullWidget::NullWidget
```

<a id="sym-1014117"></a>

## SMaskListRow::GetMaskName

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 529 · function

```
FText SMaskListRow::GetMaskName() const
```

AST · строки 529–540

```
531 Если (Item.IsValid())
533   Если (FPointWeightMap* Mask = Item->GetMask())
535     Возвращает FText::FromName(Mask->Name)
539 Возвращает LOCTEXT("MaskName_Invalid", "Invalid Mask")
```

<a id="sym-1014118"></a>

## SMaskListRow::OnCommitMaskName

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 542 · function

```
void SMaskListRow::OnCommitMaskName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 542–552

```
544 Если (Item.IsValid())
546   Если (FPointWeightMap* Mask = Item->GetMask())
548     Объявляет — FText TrimText = FText::TrimPrecedingAndTrailing(InText);
549     Записывает в Mask->Name значение FName(*TrimText.ToString())
```

<a id="sym-1014119"></a>

## SMaskListRow::OnMouseButtonUp

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 554 · function

```
FReply SMaskListRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 554–583

```
557 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && Item.IsValid())
559   Если (FPointWeightMap* Mask = Item->GetMask())
561     Объявляет — FMenuBuilder Builder(true, UICommandList);
563     Объявляет — FUIAction DeleteAction(FExecuteAction::CreateSP(this, &SMaskListRow::OnDeleteMask));
565     Вызывает Builder.BeginSection(NAME_None, LOCTEXT("MaskActions_SectionName", "Actions"))
567     Вызывает Builder.AddSubMenu(LOCTEXT("MaskActions_SetTarget", "Set Target"), LOCTEXT("MaskActions_SetTarget_Tooltip", "Choose the target for this mask"), FNewMenuDelegate::CreateSP(this, &SMaskListRow::BuildTargetSubmenu))
568     Вызывает Builder.AddMenuEntry(FGenericCommands::Get().Delete)
569     Вызывает Builder.AddSubMenu(LOCTEXT("MaskActions_CopyFromMask", "Copy From Mask"), LOCTEXT("MaskActions_CopyFromMask_Tooltip", "Replace this mask with values from another mask on this cloth"), FNewMenuDelegate::CreateSP(this, &SMaskListRow::BuildCopyMaskSubmenu))
570     Вызывает Builder.AddSubMenu(LOCTEXT("MaskActions_CopyFromVertexColor", "Copy From Vertex Color"), LOCTEXT("MaskActions_CopyFromVertexColor_Tooltip", "Replace this mask with values from vertex color channel on sim mesh"), FNewMenuDelegate::CreateSP(this, &SMaskListRow::BuildCopyVertexColorSubmenu))
572     Вызывает Builder.EndSection()
574     Объявляет — FWidgetPath Path = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
576     Вызывает FSlateApplication::Get().PushMenu(AsShared(), Path, Builder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
578     Возвращает FReply::Handled()
582 Возвращает SMultiColumnTableRow<TSharedPtr<FClothingMaskListItem>>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1014120"></a>

## SMaskListRow::EditName

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 585 · function

```
void SMaskListRow::EditName()
```

AST · строки 585–591

```
587 Если (InlineText.IsValid())
589   Вызывает InlineText->EnterEditingMode()
```

<a id="sym-1014121"></a>

## SMaskListRow::BindCommands

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 595 · function

```
void SMaskListRow::BindCommands()
```

AST · строки 595–605

```
597 Вызывает check(!UICommandList.IsValid())
599 Записывает в UICommandList значение MakeShareable(new FUICommandList)
601 Вызывает UICommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMaskListRow::OnDeleteMask) )
```

<a id="sym-1014122"></a>

## SMaskListRow::GetCurrentLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 607 · function

```
FClothLODDataCommon * SMaskListRow::GetCurrentLod() const
```

AST · строки 607–621

```
609 Если (Item.IsValid())
611   Если (UClothingAssetCommon* Asset = Item->ClothingAsset.Get())
613     Если (Asset->LodData.IsValidIndex(Item->LodIndex))
615       Возвращает &Asset->LodData[Item->LodIndex]
620 Возвращает nullptr
```

<a id="sym-1014123"></a>

## SMaskListRow::OnDeleteMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 623 · function

```
void SMaskListRow::OnDeleteMask()
```

AST · строки 623–651

```
625 Объявляет — USkeletalMesh* CurrentMesh = Item->GetOwningMesh();
627 Если (CurrentMesh)
629   Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("DeleteMask_Transaction", "Delete clothing parameter mask."));
630   Вызывает Item->ClothingAsset->Modify()
632   Если (FClothLODDataCommon* LodData = GetCurrentLod())
634     Если (LodData->PointWeightMaps.IsValidIndex(Item->MaskIndex))
636       Вызывает LodData->PointWeightMaps.RemoveAt(Item->MaskIndex)
639       Если (Item.IsValid())
641         Если (UClothingAssetCommon* Asset = Item->ClothingAsset.Get())
643           Вызывает Asset->ApplyParameterMasks()
647       Вызывает OnInvalidateList.ExecuteIfBound()
```

<a id="sym-1014124"></a>

## SMaskListRow::OnSetTarget

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 653 · function

```
void SMaskListRow::OnSetTarget(int32 InTargetEntryIndex)
```

AST · строки 653–674

```
655 Объявляет — USkeletalMesh* CurrentMesh = Item->GetOwningMesh();
657 Если (Item.IsValid() && CurrentMesh)
659   Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("SetMaskTarget_Transaction", "Set clothing parameter mask target."));
660   Вызывает Item->ClothingAsset->Modify()
662   Если (FPointWeightMap* Mask = Item->GetMask())
664     Записывает в Mask->CurrentTarget значение (uint8)InTargetEntryIndex
665     Если (Mask->CurrentTarget == (uint8)EWeightMapTargetCommon::None)
668       Записывает в Mask->bEnabled значение false
671     Вызывает OnInvalidateList.ExecuteIfBound()
```

<a id="sym-1014125"></a>

## SMaskListRow::OnCopyMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 676 · function

```
void SMaskListRow::OnCopyMask(int32 InMaskIndex)
```

AST · строки 676–706

```
678 Если (AssetSelectorPtr.IsValid() && Item.IsValid())
680   Если (USkeletalMesh* CurrentMesh = Item->GetOwningMesh())
682     Если (FPointWeightMap* Mask = Item->GetMask())
684       Если (UClothingAssetCommon* const ClothingAsset = Cast<UClothingAssetCommon>(AssetSelectorPtr.Pin()->GetSelectedAsset().Get()))
686         Объявляет — const int32 LOD = AssetSelectorPtr.Pin()->GetSelectedLod();
687         Если (ClothingAsset->LodData.IsValidIndex(LOD))
689           Объявляет — const FClothLODDataCommon& LodData = ClothingAsset->LodData[LOD];
690           Если (LodData.PointWeightMaps.IsValidIndex(InMaskIndex))
693             Объявляет — FScopedTransaction CurrTransaction(LOCTEXT("CopyMask_Transaction", "Copy Mask."));
694             Вызывает Item->ClothingAsset->Modify()
695             Записывает в Mask->Values значение LodData.PointWeightMaps[InMaskIndex].Values
698             Объявляет — const bool bUpdateFixedVertData = (Mask->CurrentTarget == (uint8)EWeightMapTargetCommon::MaxDistance);
699             Вызывает ClothingAsset->ApplyParameterMasks(bUpdateFixedVertData)
```

<a id="sym-1014126"></a>

## SMaskListRow::BuildTargetSubmenu

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 708 · function

```
void SMaskListRow::BuildTargetSubmenu(FMenuBuilder & Builder)
```

AST · строки 708–738

```
710 Вызывает Builder.BeginSection(NAME_None, LOCTEXT("MaskTargets_SectionName", "Targets"))
713 Если (const TSharedPtr<const SClothAssetSelector> AssetSelector = AssetSelectorPtr.Pin())
715   Если (const TStrongObjectPtr<const UClothingAssetBase> ClothingAsset = AssetSelector->GetSelectedAsset().Pin())
717     Если (const UClothingSimulationFactory* const ClothingSimulationFactory = UClothingSimulationFactory::GetClothingSimulationFactory(ClothingAsset.Get()))
719       Если (const UEnum* const Enum = ClothingSimulationFactory->GetWeightMapTargetEnum())
721         Объявляет — const int32 NumEntries = Enum->NumEnums();
724         Цикл — for (int32 Index = 0; Index < NumEntries - 1; ++Index)
726           Объявляет — FUIAction EntryAction(FExecuteAction::CreateSP(this, &SMaskListRow::OnSetTarget, (int32)Enum->GetValueByIndex(Index)));
728           Объявляет — FText EntryText = Enum->GetDisplayNameTextByIndex(Index);
730           Вызывает Builder.AddMenuEntry(EntryText, FText::GetEmpty(), FSlateIcon(), EntryAction)
737 Вызывает Builder.EndSection()
```

<a id="sym-1014127"></a>

## SMaskListRow::BuildCopyMaskSubmenu

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 741 · function

```
void SMaskListRow::BuildCopyMaskSubmenu(FMenuBuilder & Builder)
```

AST · строки 741–767

```
743 Если (AssetSelectorPtr.IsValid() && Item.IsValid())
745   Если (const UClothingAssetCommon* const ClothingAsset = Cast<const UClothingAssetCommon>(AssetSelectorPtr.Pin()->GetSelectedAsset().Get()))
747     Объявляет — const int32 LOD = AssetSelectorPtr.Pin()->GetSelectedLod();
748     Если (ClothingAsset->LodData.IsValidIndex(LOD))
750       Объявляет — const FClothLODDataCommon& LodData = ClothingAsset->LodData[LOD];
751       Вызывает Builder.BeginSection(NAME_None, LOCTEXT("Masks_SectionName", "Masks"))
752       Цикл — for (int32 MaskIndex = 0; MaskIndex < LodData.PointWeightMaps.Num(); ++MaskIndex)
754         Если (MaskIndex == Item->MaskIndex)
756           Переходит к следующей итерации — continue;
758         Объявляет — FUIAction EntryAction(FExecuteAction::CreateSP(this, &SMaskListRow::OnCopyMask, MaskIndex));
760         Вызывает Builder.AddMenuEntry(FText::FromName(LodData.PointWeightMaps[MaskIndex].Name), FText::GetEmpty(), FSlateIcon(), EntryAction)
763       Вызывает Builder.EndSection()
```

<a id="sym-1014128"></a>

## SMaskListRow::BuildCopyVertexColorSubmenu

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 770 · function

```
void SMaskListRow::BuildCopyVertexColorSubmenu(FMenuBuilder & Builder)
```

AST · строки 770–784

```
772 Если (AssetSelectorPtr.IsValid())
774   Если (UClothingAssetCommon* const ClothingAsset = Cast<UClothingAssetCommon>(AssetSelectorPtr.Pin()->GetSelectedAsset().Get()))
776     Объявляет — const int32 LOD = AssetSelectorPtr.Pin()->GetSelectedLod();
777     Объявляет — FPointWeightMap* const Mask = Item->GetMask();
779     Объявляет — const TSharedRef<SWidget> Widget = SNew(SCopyVertexColorSettingsPanel, ClothingAsset, LOD, Mask);
781     Вызывает Builder.AddWidget(Widget, FText::GetEmpty(), true, false)
```

<a id="sym-1014129"></a>

## SMaskListRow::IsMaskEnabledChecked

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 787 · function

```
ECheckBoxState SMaskListRow::IsMaskEnabledChecked(TSharedPtr<FClothingMaskListItem> InItem) const
```

AST · строки 787–798

```
789 Если (InItem.IsValid())
791   Если (FPointWeightMap* Mask = InItem->GetMask())
793     Возвращает Mask->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
797 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1014130"></a>

## SMaskListRow::IsMaskCheckboxEnabled

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 800 · function

```
bool SMaskListRow::IsMaskCheckboxEnabled(TSharedPtr<FClothingMaskListItem> InItem) const
```

AST · строки 800–811

```
802 Если (InItem.IsValid())
804   Если (FPointWeightMap* Mask = InItem->GetMask())
806     Возвращает Mask->CurrentTarget != (uint8)EWeightMapTargetCommon::None
810 Возвращает false
```

<a id="sym-1014131"></a>

## SMaskListRow::OnMaskEnabledCheckboxChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 813 · function

```
void SMaskListRow::OnMaskEnabledCheckboxChanged(ECheckBoxState InState,TSharedPtr<FClothingMaskListItem> InItem)
```

AST · строки 813–857

```
815 Если (InItem.IsValid())
817   Если (FPointWeightMap* Mask = InItem->GetMask())
819     Объявляет — const bool bNewEnableState = (InState == ECheckBoxState::Checked);
821     Если (Mask->bEnabled != bNewEnableState)
823       Если (bNewEnableState)
826         Если (UClothingAssetCommon* Asset = InItem->ClothingAsset.Get())
828           Если (Asset->LodData.IsValidIndex(InItem->LodIndex))
830             Объявляет — FClothLODDataCommon& LodData = Asset->LodData[InItem->LodIndex];
832             Объявляет — TArray<FPointWeightMap*> AllTargetMasks;
833             Вызывает LodData.GetParameterMasksForTarget(Mask->CurrentTarget, AllTargetMasks)
835             Перебор — for(FPointWeightMap* TargetMask : AllTargetMasks)
837               Если (TargetMask && TargetMask != Mask)
839                 Записывает в TargetMask->bEnabled значение false
847       Записывает в Mask->bEnabled значение bNewEnableState
849       Если (UClothingAssetCommon* Asset = InItem->ClothingAsset.Get())
851         Объявляет — const bool bUpdateFixedVertData = (Mask->CurrentTarget == (uint8)EWeightMapTargetCommon::MaxDistance);
852         Вызывает Asset->ApplyParameterMasks(bUpdateFixedVertData)
```

<a id="sym-1014132"></a>

## SClothAssetSelector::~SClothAssetSelector

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 870 · function

```
SClothAssetSelector::~SClothAssetSelector()
```

AST · строки 870–881

```
872 Если (Mesh)
874   Вызывает Mesh->UnregisterOnClothingChange(MeshClothingChangedHandle)
877 Если (GEditor)
879   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1014133"></a>

## SClothAssetSelector::Construct

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 883 · function

```
void SClothAssetSelector::Construct(const FArguments & InArgs,USkeletalMesh * InMesh)
```

AST · строки 883–1147

```
885 Вызывает FClothingAssetListCommands::Register()
887 Записывает в Mesh значение InMesh
888 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
891 Если (Mesh)
893   Записывает в MeshClothingChangedHandle значение Mesh->RegisterOnClothingChange(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SClothAssetSelector::OnRefresh))
896 Если (GEditor)
898   Вызывает GEditor->RegisterForUndo(this)
901 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) .AutoHeight() [ SNew(SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .HeaderContent() [ SAssignNew(AssetHeaderBox, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AssetExpander_Title", "Clothing Data")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SPositiveActionButton) .Text(LOCTEXT("CopyClothingFromMeshText_TEXT", "Add Clothing")) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .ToolTipText(LOCTEXT("CopyClothingFromMeshText_TOOLTIP", "Create clothing data from another asset.")) .OnGetMenuContent(this, &SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SComboButton) .Visibility_Lambda([this]() -> EVisibility { return CanSelectLod() ? EVisibility::Visible : EVisibility::Collapsed; }) .ForegroundColor(FSlateColor::UseStyle()) .OnGetMenuContent(this, &SClothAssetSelector::OnGetLodMenu) .HasDownArrow(true) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SClothAssetSelector::GetLodButtonText) ] ] ] .BodyContent() [ SNew(SBox) .Padding(FMargin(0.f, 2.0f)) .MinDesiredHeight(100.0f) [ SAssignNew(AssetList, SAssetList) .ListItemsSource(&AssetListItems) .OnGenerateRow(this, &SClothAssetSelector::OnGenerateWidgetForClothingAssetItem) .OnSelectionChanged(this, &SClothAssetSelector::OnAssetListSelectionChanged) .ClearSelectionOnClick(false) .SelectionMode(ESelectionMode::Single) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) .AutoHeight() [ SNew(SExpandableArea) .Visibility_Lambda([this]() -> EVisibility { return CanAddNewMask() ? EVisibility::Visible : EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(0.f, 2.0f)) .HeaderContent() [ SAssignNew(MaskHeaderBox, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaskExpander_Title", "Masks")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(NewMaskButton, SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SClothAssetSelector::AddNewMask) .IsEnabled(this, &SClothAssetSelector::CanAddNewMask) .ToolTipText(LOCTEXT("AddMask_Tooltip", "Add a Mask")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] ] ] .BodyContent() [ SNew(SBox) .MinDesiredHeight(100.0f) [ SAssignNew(MaskList, SMaskList) .ListItemsSource(&MaskListItems) .OnGenerateRow(this, &SClothAssetSelector::OnGenerateWidgetForMaskItem) .OnSelectionChanged(this, &SClothAssetSelector::OnMaskSelectionChanged) .ClearSelectionOnClick(false) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SMaskListRow::Column_Enabled) .FixedWidth(40) .HAlignCell(HAlign_Right) .DefaultLabel(FText::GetEmpty()) + SHeaderRow::Column(SMaskListRow::Column_MaskName) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("MaskListHeader_Name", "Name")) + SHeaderRow::Column(SMaskListRow::Column_CurrentTarget) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("MaskListHeader_Target", "Target")) ) ] ] ] + SVerticalBox::Slot() // Mesh to mesh skinning .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) [ SNew(SExpandableArea) .Visibility_Lambda([this]() -> EVisibility { return CanEditDeformer() ? EVisibility::Visible : EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .Padding(FMargin(0.f, 2.0f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MeshProxyDeformer", "Mesh Proxy Deformer")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) ] ] .BodyContent() [ // TODO: Replace this with a table view or something more suitable. UETOOL-2341 SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) .PhysicalSplitterHandleSize(1.0) + SSplitter::Slot() .Value(.3f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(16.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("MultipleInfluences", "Use Multiple Influences")) .ToolTipText(LOCTEXT("MultipleInfluencesToolTip", "When enabled, use multiple triangles from the simulation mesh to deform the render section, instead of a single one.")) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(16.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("SearchRadius", "Search Radius")) .ToolTipText(LOCTEXT("SearchRadiusToolTip", "The search radius around the render section vertices to look for all the influencing simulation triangles.")) ] + SVerticalBox::Slot() .Padding(16.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("SmoothTransition", "Smooth Transition")) .ToolTipText(LOCTEXT("SmoothTransitionToolTip", "Whether to enable smooth transitions between kinematic and dynamic simulation triangles deforming the render section.")) ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(12.0f, 4.0f, 0.0f, 4.0f) [ SNew(SCheckBox) .IsChecked(this, &SClothAssetSelector::GetCurrentUseMultipleInfluences) .OnCheckStateChanged(this, &SClothAssetSelector::OnCurrentUseMultipleInfluencesChanged) .IsEnabled(this, &SClothAssetSelector::IsValidClothLodSelected) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(12.0f, 4.0f, 0.0f, 4.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinSliderValue(0) .MinValue(0) .MaxSliderValue(TOptional<float>(1000.0f)) .IsEnabled(this, &SClothAssetSelector::CurrentKernelRadiusIsEnabled) .UndeterminedString(FText::FromString("????")) .Value(this, &SClothAssetSelector::GetCurrentKernelRadius) .OnValueCommitted(this, &SClothAssetSelector::OnCurrentKernelRadiusCommitted) .OnValueChanged(this, &SClothAssetSelector::OnCurrentKernelRadiusChanged) .LabelPadding(0) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(12.0f, 4.0f, 0.0f, 4.0f) [ SNew(SCheckBox) .IsChecked(this, &SClothAssetSelector::GetCurrentSmoothTransition) .OnCheckStateChanged(this, &SClothAssetSelector::OnCurrentSmoothTransitionChanged) .IsEnabled(this, &SClothAssetSelector::IsValidClothLodSelected) ] ] ] ] ]
1145 Вызывает RefreshAssetList()
1146 Вызывает RefreshMaskList()
```

<a id="sym-1014134"></a>

## SClothAssetSelector::Construct::__anon6c0822a00302

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 941 · function

```
EVisibility SClothAssetSelector::Construct::__anon6c0822a00302()
```

Лямбда AST · строки 941–941

```
941 Захват лямбды — [this]
941 Возвращает CanSelectLod() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1014135"></a>

## SClothAssetSelector::Construct::__anon6c0822a00402

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 974 · function

```
EVisibility SClothAssetSelector::Construct::__anon6c0822a00402()
```

Лямбда AST · строки 974–974

```
974 Захват лямбды — [this]
974 Возвращает CanAddNewMask() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1014136"></a>

## SClothAssetSelector::Construct::__anon6c0822a00502

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1042 · function

```
EVisibility SClothAssetSelector::Construct::__anon6c0822a00502()
```

Лямбда AST · строки 1042–1042

```
1042 Захват лямбды — [this]
1042 Возвращает CanEditDeformer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1014137"></a>

## SClothAssetSelector::GetCurrentKernelRadius

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1149 · function

```
TOptional<float> SClothAssetSelector::GetCurrentKernelRadius() const
```

AST · строки 1149–1158

```
1151 Объявляет — const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1152 Если (Asset && Asset->IsValidLod(SelectedLod))
1154   Объявляет — const FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1155   Возвращает LodData.SkinningKernelRadius
1157 Возвращает TOptional<float>()
```

<a id="sym-1014138"></a>

## SClothAssetSelector::OnCurrentKernelRadiusChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1160 · function

```
void SClothAssetSelector::OnCurrentKernelRadiusChanged(float InValue)
```

AST · строки 1160–1168

```
1162 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1163 Если (Asset && Asset->IsValidLod(SelectedLod))
1165   Объявляет — FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1166   Записывает в LodData.SkinningKernelRadius значение InValue
```

<a id="sym-1014139"></a>

## SClothAssetSelector::OnCurrentKernelRadiusCommitted

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1170 · function

```
void SClothAssetSelector::OnCurrentKernelRadiusCommitted(float InValue,ETextCommit::Type CommitType)
```

AST · строки 1170–1185

```
1172 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1173 Если (Asset && Asset->IsValidLod(SelectedLod))
1175   Объявляет — FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1176   Записывает в LodData.SkinningKernelRadius значение InValue
1179   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset->GetOuter()))
1181     Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
1182     Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
```

<a id="sym-1014140"></a>

## SClothAssetSelector::CurrentKernelRadiusIsEnabled

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1187 · function

```
bool SClothAssetSelector::CurrentKernelRadiusIsEnabled() const
```

AST · строки 1187–1190

```
1189 Возвращает (this->GetCurrentUseMultipleInfluences() == ECheckBoxState::Checked)
```

<a id="sym-1014141"></a>

## SClothAssetSelector::GetCurrentUseMultipleInfluences

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1192 · function

```
ECheckBoxState SClothAssetSelector::GetCurrentUseMultipleInfluences() const
```

AST · строки 1192–1202

```
1194 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1195 Если (Asset && Asset->IsValidLod(SelectedLod))
1197   Объявляет — const FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1198   Возвращает LodData.bUseMultipleInfluences ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1201 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1014142"></a>

## SClothAssetSelector::OnCurrentUseMultipleInfluencesChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1204 · function

```
void SClothAssetSelector::OnCurrentUseMultipleInfluencesChanged(ECheckBoxState InValue)
```

AST · строки 1204–1224

```
1206 Если (InValue == ECheckBoxState::Undetermined)
1208   Завершает вызов без значения
1211 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1212 Если (Asset && Asset->IsValidLod(SelectedLod))
1214   Объявляет — FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1215   Записывает в LodData.bUseMultipleInfluences значение (InValue == ECheckBoxState::Checked)
1218   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset->GetOuter()))
1220     Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
1221     Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
```

<a id="sym-1014143"></a>

## SClothAssetSelector::GetCurrentSmoothTransition

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1227 · function

```
ECheckBoxState SClothAssetSelector::GetCurrentSmoothTransition() const
```

AST · строки 1227–1237

```
1229 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1230 Если (Asset && Asset->IsValidLod(SelectedLod))
1232   Объявляет — const FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1233   Возвращает LodData.bSmoothTransition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1236 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1014144"></a>

## SClothAssetSelector::OnCurrentSmoothTransitionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1240 · function

```
void SClothAssetSelector::OnCurrentSmoothTransitionChanged(ECheckBoxState InValue)
```

AST · строки 1240–1260

```
1242 Если (InValue == ECheckBoxState::Undetermined)
1244   Завершает вызов без значения
1247 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1248 Если (Asset &&Asset->IsValidLod(SelectedLod))
1250   Объявляет — FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1251   Записывает в LodData.bSmoothTransition значение (InValue == ECheckBoxState::Checked)
1254   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset->GetOuter()))
1256     Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
1257     Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
```

<a id="sym-1014145"></a>

## SClothAssetSelector::IsValidClothLodSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1262 · function

```
bool SClothAssetSelector::IsValidClothLodSelected() const
```

AST · строки 1262–1266

```
1264 Объявляет — const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1265 Возвращает (Asset && Asset->IsValidLod(SelectedLod))
```

<a id="sym-1014146"></a>

## SClothAssetSelector::GetSelectedAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1268 · function

```
TWeakObjectPtr<UClothingAssetBase> SClothAssetSelector::GetSelectedAsset() const
```

AST · строки 1268–1272

```
1270 Возвращает SelectedAsset
```

<a id="sym-1014147"></a>

## SClothAssetSelector::GetSelectedLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1274 · function

```
int32 SClothAssetSelector::GetSelectedLod() const
```

AST · строки 1274–1277

```
1276 Возвращает SelectedLod
```

<a id="sym-1014148"></a>

## SClothAssetSelector::GetSelectedMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1279 · function

```
int32 SClothAssetSelector::GetSelectedMask() const
```

AST · строки 1279–1282

```
1281 Возвращает SelectedMask
```

<a id="sym-1014149"></a>

## SClothAssetSelector::PostUndo

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1284 · function

```
void SClothAssetSelector::PostUndo(bool bSuccess)
```

Передаёт управление OnRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1284–1287

```
1286 Вызывает OnRefresh()
```

<a id="sym-1014150"></a>

## SClothAssetSelector::PostRedo

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1289 · function

```
void SClothAssetSelector::PostRedo(bool bSuccess)
```

Передаёт управление OnRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1289–1292

```
1291 Вызывает OnRefresh()
```

<a id="sym-1014151"></a>

## SClothAssetSelector::OnCopyClothingAssetSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1294 · function

```
void SClothAssetSelector::OnCopyClothingAssetSelected(const FAssetData & AssetData)
```

AST · строки 1294–1326

```
1296 Если (const UObject* const SourceAsset = AssetData.GetAsset())
1298   Если (Mesh && Mesh != Cast<USkeletalMesh>(SourceAsset))
1300     Объявляет — TOptional<FScopedTransaction> Transaction;
1302     Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>("ClothingSystemEditorInterface");
1303     Перебор — for (const UClothingAssetFactoryBase* const ClothingAssetFactory : ClothingEditorModule.GetClothingAssetFactories())
1305       Если (SourceAsset->GetClass()->IsChildOf(ClothingAssetFactory->GetSupportedSourceAssetType()))
1307         Если (!Transaction.IsSet())
1309           Вызывает Transaction.Emplace(LOCTEXT("CreatingClothingAsset", "Creating clothing asset from another asset."))
1310           Вызывает Mesh->Modify()
1313         Перебор — for (UClothingAssetBase* const NewAsset : ClothingAssetFactory->CreateFromSourceAsset(Mesh, SourceAsset))
1315           Вызывает Mesh->AddClothingAsset(NewAsset)
1319     Если (Transaction.IsSet())
1321       Вызывает OnRefresh()
1325 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1014152"></a>

## SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1328 · function

```
TSharedRef<SWidget> SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy()
```

AST · строки 1328–1380

```
1330 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1331 Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>("ClothingSystemEditorInterface");
1333 Объявляет — FAssetPickerConfig AssetPickerConfig;
1334 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SClothAssetSelector::OnCopyClothingAssetSelected)
1335 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda( [this, &ClothingEditorModule](const FAssetData& AssetData) { const FSoftClassPath SoftClassPath(AssetData.AssetClassPath.ToString()); if (UClass* const ResolvedClass = SoftClassPath.ResolveClass()) { for (const UClothingAssetFactoryBase* const ClothingAssetFactory : ClothingEditorModule.GetClothingAssetFactories()) { if (ResolvedClass->IsChildOf(ClothingAssetFactory->GetSupportedSourceAssetType())) { return false; } } } return true; })
1351 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1352 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1353 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
1354 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
1355 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
1356 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
1357 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("ClothAssetSelectorAssetPicker")
1358 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
1359 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
1360 Записывает в AssetPickerConfig.OnExtendAddFilterMenu значение FOnExtendAddFilterMenu::CreateLambda([](UToolMenu* ToolMenu) { ToolMenu->RemoveSection("FilterBarFilterBasicAsset"); // Remove common filters section })
1364 Записывает в AssetPickerConfig.bAddFilterUI значение true
1365 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1366 Перебор — for (const UClothingAssetFactoryBase* const ClothingAssetFactory : ClothingEditorModule.GetClothingAssetFactories())
1368   Если (const UClass* const SupportedSourceAssetType = ClothingAssetFactory->GetSupportedSourceAssetType())
1370     Вызывает AssetPickerConfig.Filter.ClassPaths.Emplace(SupportedSourceAssetType->GetClassPathName())
1374 Возвращает SNew(SBox) .WidthOverride(300) .HeightOverride(400) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-1014153"></a>

## SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy::__anon6c0822a00602

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1337 · function

```
SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy::__anon6c0822a00602(const FAssetData& AssetData)
```

Лямбда AST · строки 1337–1350

```
1336 Захват лямбды — [this, &ClothingEditorModule]
1338 Объявляет — const FSoftClassPath SoftClassPath(AssetData.AssetClassPath.ToString());
1339 Если (UClass* const ResolvedClass = SoftClassPath.ResolveClass())
1341   Перебор — for (const UClothingAssetFactoryBase* const ClothingAssetFactory : ClothingEditorModule.GetClothingAssetFactories())
1343     Если (ResolvedClass->IsChildOf(ClothingAssetFactory->GetSupportedSourceAssetType()))
1345       Возвращает false
1349 Возвращает true
```

<a id="sym-1014154"></a>

## SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy::__anon6c0822a00702

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1361 · function

```
SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy::__anon6c0822a00702(UToolMenu* ToolMenu)
```

Лямбда AST · строки 1361–1363

```
1360 Захват лямбды — []
1362 Вызывает ToolMenu->RemoveSection("FilterBarFilterBasicAsset")
```

<a id="sym-1014155"></a>

## SClothAssetSelector::GetAssetHeaderButtonTextVisibility

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1382 · function

```
EVisibility SClothAssetSelector::GetAssetHeaderButtonTextVisibility() const
```

AST · строки 1382–1387

```
1384 Объявляет — bool bShow = AssetHeaderBox.IsValid() && AssetHeaderBox->IsHovered();
1386 Возвращает bShow ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1014156"></a>

## SClothAssetSelector::GetMaskHeaderButtonTextVisibility

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1389 · function

```
EVisibility SClothAssetSelector::GetMaskHeaderButtonTextVisibility() const
```

AST · строки 1389–1394

```
1391 Объявляет — bool bShow = MaskHeaderBox.IsValid() && MaskHeaderBox->IsHovered();
1393 Возвращает bShow ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1014157"></a>

## SClothAssetSelector::CanSelectLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1396 · function

```
bool SClothAssetSelector::CanSelectLod() const
```

AST · строки 1396–1399

```
1398 Возвращает Cast<const UClothingAssetCommon>(SelectedAsset.Get()) != nullptr
```

<a id="sym-1014158"></a>

## SClothAssetSelector::CanEditDeformer

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1401 · function

```
bool SClothAssetSelector::CanEditDeformer() const
```

AST · строки 1401–1404

```
1403 Возвращает Cast<const UClothingAssetCommon>(SelectedAsset.Get()) != nullptr
```

<a id="sym-1014159"></a>

## SClothAssetSelector::OnGetLodMenu

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1406 · function

```
TSharedRef<SWidget> SClothAssetSelector::OnGetLodMenu()
```

AST · строки 1406–1436

```
1408 Объявляет — FMenuBuilder Builder(true, nullptr);
1410 Объявляет — int32 NumLods = 0;
1412 Если (const UClothingAssetCommon* const CurrAsset = Cast<UClothingAssetCommon>(SelectedAsset.Get()))
1414   Записывает в NumLods значение CurrAsset->GetNumLods()
1417 Если (NumLods == 0)
1419   Вызывает Builder.AddMenuEntry(LOCTEXT("LodMenu_NoLods", "Select an asset..."), FText::GetEmpty(), FSlateIcon(), FUIAction())
1421 Иначе
1423   Цикл — for(int32 LodIdx = 0; LodIdx < NumLods; ++LodIdx)
1425     Объявляет — FText ItemText = FText::Format(LOCTEXT("LodMenuItem", "LOD{0}"), FText::AsNumber(LodIdx));
1426     Объявляет — FText ToolTipText = FText::Format(LOCTEXT("LodMenuItemToolTip", "Select LOD{0}"), FText::AsNumber(LodIdx));
1428     Объявляет — FUIAction Action;
1429     Вызывает Action.ExecuteAction.BindSP(this, &SClothAssetSelector::OnClothingLodSelected, LodIdx)
1431     Вызывает Builder.AddMenuEntry(ItemText, ToolTipText, FSlateIcon(), Action)
1435 Возвращает Builder.MakeWidget()
```

<a id="sym-1014160"></a>

## SClothAssetSelector::GetLodButtonText

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1438 · function

```
FText SClothAssetSelector::GetLodButtonText() const
```

AST · строки 1438–1446

```
1440 Если (SelectedLod == INDEX_NONE)
1442   Возвращает LOCTEXT("LodButtonGenTextEmpty", "LOD")
1445 Возвращает FText::Format(LOCTEXT("LodButtonGenText", "LOD{0}"), FText::AsNumber(SelectedLod))
```

<a id="sym-1014161"></a>

## SClothAssetSelector::OnGenerateWidgetForClothingAssetItem

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1448 · function

```
TSharedRef<ITableRow> SClothAssetSelector::OnGenerateWidgetForClothingAssetItem(TSharedPtr<FClothingAssetListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1448–1461

```
1450 Если (InItem.IsValid() && InItem->ClothingAsset.Get())
1452   Возвращает SNew(SAssetListRow, OwnerTable, InItem) .OnInvalidateList(this, &SClothAssetSelector::OnRefresh)
1456 Возвращает SNew(STableRow<TSharedPtr<FClothingAssetListItem>>, OwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString(TEXT("No Assets Available"))) ]
```

<a id="sym-1014162"></a>

## SClothAssetSelector::OnAssetListSelectionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1463 · function

```
void SClothAssetSelector::OnAssetListSelectionChanged(TSharedPtr<FClothingAssetListItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1463–1473

```
1465 Если (InSelectedItem.IsValid())
1467   Вызывает SetSelectedAsset(InSelectedItem->ClothingAsset)
1469 Иначе
1471   Вызывает SetSelectedAsset(nullptr)
```

<a id="sym-1014163"></a>

## SClothAssetSelector::OnGenerateWidgetForMaskItem

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1475 · function

```
TSharedRef<ITableRow> SClothAssetSelector::OnGenerateWidgetForMaskItem(TSharedPtr<FClothingMaskListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1475–1487

```
1477 Если (FPointWeightMap* Mask = InItem->GetMask())
1479   Возвращает SNew(SMaskListRow, OwnerTable, InItem, SharedThis(this)) .OnInvalidateList(this, &SClothAssetSelector::OnRefresh)
1483 Возвращает SNew(STableRow<TSharedPtr<FClothingMaskListItem>>, OwnerTable) [ SNew(STextBlock).Text(LOCTEXT("MaskList_NoMasks", "No masks available")) ]
```

<a id="sym-1014164"></a>

## SClothAssetSelector::OnMaskSelectionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1489 · function

```
void SClothAssetSelector::OnMaskSelectionChanged(TSharedPtr<FClothingMaskListItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1489–1500

```
1491 Если (InSelectedItem.IsValid() && InSelectedItem->ClothingAsset.IsValid() && InSelectedItem->LodIndex != INDEX_NONE && InSelectedItem->MaskIndex != INDEX_NONE && InSelectedItem->MaskIndex != SelectedMask && InSelectInfo != ESelectInfo::Direct)
1498   Вызывает SetSelectedMask(InSelectedItem->MaskIndex)
```

<a id="sym-1014165"></a>

## SClothAssetSelector::AddNewMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1502 · function

```
FReply SClothAssetSelector::AddNewMask()
```

AST · строки 1502–1524

```
1504 Если (UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get()))
1506   Если (Asset->LodData.IsValidIndex(SelectedLod))
1508     Объявляет — FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1509     Объявляет — const int32 NumRequiredValues = LodData.PhysicalMeshData.Vertices.Num();
1511     Вызывает LodData.PointWeightMaps.AddDefaulted()
1513     Объявляет — FPointWeightMap& NewMask = LodData.PointWeightMaps.Last();
1515     Записывает в NewMask.Name значение TEXT("New Mask")
1516     Записывает в NewMask.CurrentTarget значение (uint8)EWeightMapTargetCommon::None
1517     Вызывает NewMask.Values.AddZeroed(NumRequiredValues)
1519     Вызывает OnRefresh()
1523 Возвращает FReply::Handled()
```

<a id="sym-1014166"></a>

## SClothAssetSelector::CanAddNewMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1526 · function

```
bool SClothAssetSelector::CanAddNewMask() const
```

AST · строки 1526–1529

```
1528 Возвращает Cast<const UClothingAssetCommon>(SelectedAsset.Get()) != nullptr
```

<a id="sym-1014167"></a>

## SClothAssetSelector::OnRefresh

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1531 · function

```
void SClothAssetSelector::OnRefresh()
```

AST · строки 1531–1535

```
1533 Вызывает RefreshAssetList()
1534 Вызывает RefreshMaskList()
```

<a id="sym-1014168"></a>

## SClothAssetSelector::RefreshAssetList

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1537 · function

```
void SClothAssetSelector::RefreshAssetList()
```

AST · строки 1537–1599

```
1539 Объявляет — UClothingAssetBase* CurrSelectedAsset = nullptr;
1540 Объявляет — int32 SelectedItem = INDEX_NONE;
1542 Если (AssetList.IsValid())
1544   Объявляет — TArray<TSharedPtr<FClothingAssetListItem>> SelectedItems;
1545   Вызывает AssetList->GetSelectedItems(SelectedItems)
1547   Если (SelectedItems.Num() > 0)
1549     Записывает в CurrSelectedAsset значение SelectedItems[0]->ClothingAsset.Get()
1553 Вызывает AssetListItems.Empty()
1555 Перебор — for(UClothingAssetBase* Asset : Mesh->GetMeshClothingAssets())
1557   Объявляет — TSharedPtr<FClothingAssetListItem> Entry = MakeShareable(new FClothingAssetListItem);
1559   Записывает в Entry->ClothingAsset значение Asset
1561   Вызывает AssetListItems.Add(Entry)
1563   Если (Asset == CurrSelectedAsset)
1565     Записывает в SelectedItem значение AssetListItems.Num() - 1
1569 Если (AssetListItems.Num() == 0)
1572   Вызывает AssetListItems.Add(MakeShareable(new FClothingAssetListItem))
1575 Если (AssetList.IsValid())
1577   Вызывает AssetList->RequestListRefresh()
1579   Если (SelectedItem != INDEX_NONE)
1581     Вызывает AssetList->SetSelection(AssetListItems[SelectedItem])
1583   Иначе
1585     Вызывает AssetList->ClearSelection()
1590 Объявляет — constexpr bool bRefreshMasks = false;
1591 Если (const UClothingAssetCommon* const ClothingAssetCommon = Cast<UClothingAssetCommon>(CurrSelectedAsset))
1593   Вызывает SetSelectedLod(FMath::Min(SelectedLod, ClothingAssetCommon->GetNumLods() - 1), bRefreshMasks)
1595 Иначе
1597   Вызывает SetSelectedLod(INDEX_NONE, bRefreshMasks)
```

<a id="sym-1014169"></a>

## SClothAssetSelector::RefreshMaskList

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1601 · function

```
void SClothAssetSelector::RefreshMaskList()
```

AST · строки 1601–1660

```
1603 Объявляет — int32 CurrSelectedLod = INDEX_NONE;
1604 Объявляет — int32 CurrSelectedMask = INDEX_NONE;
1605 Объявляет — int32 SelectedItem = INDEX_NONE;
1607 Если (MaskList.IsValid())
1609   Объявляет — TArray<TSharedPtr<FClothingMaskListItem>> SelectedItems;
1611   Вызывает MaskList->GetSelectedItems(SelectedItems)
1613   Если (SelectedItems.Num() > 0)
1615     Записывает в CurrSelectedLod значение SelectedItems[0]->LodIndex
1616     Записывает в CurrSelectedMask значение SelectedItems[0]->MaskIndex
1620 Вызывает MaskListItems.Empty()
1622 Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get());
1623 Если (Asset && Asset->IsValidLod(SelectedLod))
1625   Объявляет — const FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1626   Объявляет — const int32 NumMasks = LodData.PointWeightMaps.Num();
1628   Цикл — for(int32 Index = 0; Index < NumMasks; ++Index)
1630     Объявляет — TSharedPtr<FClothingMaskListItem> NewItem = MakeShareable(new FClothingMaskListItem);
1631     Записывает в NewItem->ClothingAsset значение Asset
1632     Записывает в NewItem->LodIndex значение SelectedLod
1633     Записывает в NewItem->MaskIndex значение Index
1634     Вызывает MaskListItems.Add(NewItem)
1636     Если (NewItem->LodIndex == CurrSelectedLod && NewItem->MaskIndex == CurrSelectedMask)
1639       Записывает в SelectedItem значение MaskListItems.Num() - 1
1644 Если (MaskListItems.Num() == 0)
1647   Объявляет — TSharedPtr<FClothingMaskListItem> NewItem = MakeShareable(new FClothingMaskListItem);
1648   Вызывает MaskListItems.Add(NewItem)
1651 Если (MaskList.IsValid())
1653   Вызывает MaskList->RequestListRefresh()
1655   Если (SelectedItem != INDEX_NONE)
1657     Вызывает MaskList->SetSelection(MaskListItems[SelectedItem])
```

<a id="sym-1014170"></a>

## SClothAssetSelector::OnClothingLodSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1662 · function

```
void SClothAssetSelector::OnClothingLodSelected(int32 InNewLod)
```

AST · строки 1662–1687

```
1664 Если (InNewLod == INDEX_NONE)
1666   Вызывает SetSelectedLod(InNewLod)
1670 Если (const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectedAsset.Get()))
1672   Вызывает SetSelectedLod(InNewLod)
1674   Объявляет — int32 NewMaskSelection = INDEX_NONE;
1675   Если (Asset->LodData.IsValidIndex(SelectedLod))
1677     Объявляет — const FClothLODDataCommon& LodData = Asset->LodData[SelectedLod];
1679     Если (LodData.PointWeightMaps.Num() > 0)
1681       Записывает в NewMaskSelection значение 0
1685   Вызывает SetSelectedMask(NewMaskSelection)
```

<a id="sym-1014171"></a>

## SClothAssetSelector::SetSelectedAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1689 · function

```
void SClothAssetSelector::SetSelectedAsset(TWeakObjectPtr<UClothingAssetBase> InSelectedAsset)
```

AST · строки 1689–1717

```
1691 Записывает в SelectedAsset значение InSelectedAsset
1693 Вызывает RefreshMaskList()
1695 Объявляет — const UClothingAssetCommon* const NewAsset = Cast<const UClothingAssetCommon>(SelectedAsset.Get());
1696 Если (NewAsset && NewAsset->GetNumLods() > 0)
1698   Вызывает SetSelectedLod(0)
1700   Объявляет — const FClothLODDataCommon& LodData = NewAsset->LodData[SelectedLod];
1701   Если (LodData.PointWeightMaps.Num() > 0)
1703     Вызывает SetSelectedMask(0)
1705   Иначе
1707     Вызывает SetSelectedMask(INDEX_NONE)
1710 Иначе
1712   Вызывает SetSelectedLod(INDEX_NONE)
1713   Вызывает SetSelectedMask(INDEX_NONE)
1716 Вызывает OnSelectionChanged.ExecuteIfBound(SelectedAsset, SelectedLod, SelectedMask)
```

<a id="sym-1014172"></a>

## SClothAssetSelector::SetSelectedLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1719 · function

```
void SClothAssetSelector::SetSelectedLod(int32 InLodIndex,bool bRefreshMasks)
```

AST · строки 1719–1733

```
1721 Если (InLodIndex != SelectedLod)
1723   Записывает в SelectedLod значение InLodIndex
1725   Если (MaskList.IsValid() && bRefreshMasks)
1728     Вызывает RefreshMaskList()
1731   Вызывает OnSelectionChanged.ExecuteIfBound(SelectedAsset, SelectedLod, SelectedMask)
```

<a id="sym-1014173"></a>

## SClothAssetSelector::SetSelectedMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1735 · function

```
void SClothAssetSelector::SetSelectedMask(int32 InMaskIndex)
```

AST · строки 1735–1762

```
1737 Записывает в SelectedMask значение InMaskIndex
1739 Если (MaskList.IsValid())
1741   Объявляет — TSharedPtr<FClothingMaskListItem>* FoundItem = nullptr;
1742   Если (InMaskIndex != INDEX_NONE)
1745     Записывает в FoundItem значение MaskListItems.FindByPredicate([&](const TSharedPtr<FClothingMaskListItem>& InItem) { return InItem->MaskIndex == InMaskIndex; })
1751   Если (FoundItem)
1753     Вызывает MaskList->SetSelection(*FoundItem)
1755   Иначе
1757     Вызывает MaskList->ClearSelection()
1761 Вызывает OnSelectionChanged.ExecuteIfBound(SelectedAsset, SelectedLod, SelectedMask)
```

<a id="sym-1014174"></a>

## SClothAssetSelector::SetSelectedMask::__anon6c0822a00802

Source/Editor/ClothPainter/Private/SClothAssetSelector.cpp, строка 1746 · function

```
SClothAssetSelector::SetSelectedMask::__anon6c0822a00802(const TSharedPtr<FClothingMaskListItem>& InItem)
```

Лямбда AST · строки 1746–1748

```
1745 Захват лямбды — [&]
1747 Возвращает InItem->MaskIndex == InMaskIndex
```

<a id="sym-1014175"></a>

## FClothingMaskListItem::FClothingMaskListItem

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 47 · function

```
FClothingMaskListItem::FClothingMaskListItem()
```

AST · строки 47–50

```
48 Инициализирует — : LodIndex(INDEX_NONE) , MaskIndex(INDEX_NONE)
50 Пустое тело функции.
```

<a id="sym-1014176"></a>

## FClothingMaskListItem::GetMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 52 · prototype

```
FPointWeightMap * FClothingMaskListItem::GetMask()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014096)

<a id="sym-1014177"></a>

## FClothingMaskListItem::GetMeshData

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 53 · prototype

```
FClothPhysicalMeshData * FClothingMaskListItem::GetMeshData()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014097)

<a id="sym-1014178"></a>

## FClothingMaskListItem::GetOwningMesh

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 54 · prototype

```
USkeletalMesh * FClothingMaskListItem::GetOwningMesh()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014098)

<a id="sym-1014179"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 64 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnClothAssetSelectionChanged,TWeakObjectPtr<UClothingAssetBase>,int32,int32)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClothAssetSelectionChanged,TWeakObjectPtr<UClothingAssetBase>,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1014180"></a>

## SClothAssetSelector::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 70 · function

```
SClothAssetSelector::SLATE_BEGIN_ARGS(SClothAssetSelector)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1014181"></a>

## SClothAssetSelector::SLATE_EVENT

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 71 · prototype

```
SClothAssetSelector::SLATE_EVENT(FOnClothAssetSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1014182"></a>

## SClothAssetSelector::Construct

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 76 · prototype

```
void SClothAssetSelector::Construct(const FArguments & InArgs,USkeletalMesh * InMesh)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014133)

<a id="sym-1014183"></a>

## SClothAssetSelector::GetSelectedAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 78 · prototype

```
TWeakObjectPtr<UClothingAssetBase> SClothAssetSelector::GetSelectedAsset() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014146)

<a id="sym-1014184"></a>

## SClothAssetSelector::GetSelectedLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 79 · prototype

```
int32 SClothAssetSelector::GetSelectedLod() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014147)

<a id="sym-1014185"></a>

## SClothAssetSelector::GetSelectedMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 80 · prototype

```
int32 SClothAssetSelector::GetSelectedMask() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014148)

<a id="sym-1014186"></a>

## SClothAssetSelector::PostUndo

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 83 · prototype

```
void SClothAssetSelector::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014149)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1014187"></a>

## SClothAssetSelector::PostRedo

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 84 · prototype

```
void SClothAssetSelector::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014150)

<a id="sym-1014188"></a>

## SClothAssetSelector::OnCopyClothingAssetSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 90 · prototype

```
void SClothAssetSelector::OnCopyClothingAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014151)

Комментарий исходника

```
Copies clothing setup from source SkelMesh
```

<a id="sym-1014189"></a>

## SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 93 · prototype

```
TSharedRef<SWidget> SClothAssetSelector::OnGenerateSkeletalMeshPickerForClothCopy()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014152)

Комментарий исходника

```
Generate a drop-down for choosing the source skeletal mesh for copying cloth assets
```

<a id="sym-1014190"></a>

## SClothAssetSelector::GetAssetHeaderButtonTextVisibility

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 95 · prototype

```
EVisibility SClothAssetSelector::GetAssetHeaderButtonTextVisibility() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014155)

<a id="sym-1014191"></a>

## SClothAssetSelector::GetMaskHeaderButtonTextVisibility

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 96 · prototype

```
EVisibility SClothAssetSelector::GetMaskHeaderButtonTextVisibility() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014156)

<a id="sym-1014192"></a>

## SClothAssetSelector::OnGetLodMenu

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 98 · prototype

```
TSharedRef<SWidget> SClothAssetSelector::OnGetLodMenu()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014159)

<a id="sym-1014193"></a>

## SClothAssetSelector::GetLodButtonText

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 99 · prototype

```
FText SClothAssetSelector::GetLodButtonText() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014160)

<a id="sym-1014194"></a>

## SClothAssetSelector::OnGenerateWidgetForClothingAssetItem

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 101 · prototype

```
TSharedRef<ITableRow> SClothAssetSelector::OnGenerateWidgetForClothingAssetItem(TSharedPtr<FClothingAssetListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014161)

<a id="sym-1014195"></a>

## SClothAssetSelector::OnAssetListSelectionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 102 · prototype

```
void SClothAssetSelector::OnAssetListSelectionChanged(TSharedPtr<FClothingAssetListItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014162)

<a id="sym-1014196"></a>

## SClothAssetSelector::OnGenerateWidgetForMaskItem

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 104 · prototype

```
TSharedRef<ITableRow> SClothAssetSelector::OnGenerateWidgetForMaskItem(TSharedPtr<FClothingMaskListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014163)

<a id="sym-1014197"></a>

## SClothAssetSelector::OnMaskSelectionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 105 · prototype

```
void SClothAssetSelector::OnMaskSelectionChanged(TSharedPtr<FClothingMaskListItem> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014164)

<a id="sym-1014198"></a>

## SClothAssetSelector::AddNewMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 108 · prototype

```
FReply SClothAssetSelector::AddNewMask()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014165)

Комментарий исходника

```
Mask manipulation
```

<a id="sym-1014199"></a>

## SClothAssetSelector::CanAddNewMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 109 · prototype

```
bool SClothAssetSelector::CanAddNewMask() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014166)

<a id="sym-1014200"></a>

## SClothAssetSelector::OnRefresh

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 111 · prototype

```
void SClothAssetSelector::OnRefresh()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014167)

<a id="sym-1014201"></a>

## SClothAssetSelector::RefreshAssetList

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 113 · prototype

```
void SClothAssetSelector::RefreshAssetList()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014168)

<a id="sym-1014202"></a>

## SClothAssetSelector::RefreshMaskList

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 114 · prototype

```
void SClothAssetSelector::RefreshMaskList()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014169)

<a id="sym-1014203"></a>

## SClothAssetSelector::GetCurrentKernelRadius

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 116 · prototype

```
TOptional<float> SClothAssetSelector::GetCurrentKernelRadius() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014137)

<a id="sym-1014204"></a>

## SClothAssetSelector::OnCurrentKernelRadiusChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 117 · prototype

```
void SClothAssetSelector::OnCurrentKernelRadiusChanged(float InValue)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014138)

<a id="sym-1014205"></a>

## SClothAssetSelector::OnCurrentKernelRadiusCommitted

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 118 · prototype

```
void SClothAssetSelector::OnCurrentKernelRadiusCommitted(float InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014139)

<a id="sym-1014206"></a>

## SClothAssetSelector::CurrentKernelRadiusIsEnabled

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 119 · prototype

```
bool SClothAssetSelector::CurrentKernelRadiusIsEnabled() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014140)

<a id="sym-1014207"></a>

## SClothAssetSelector::GetCurrentUseMultipleInfluences

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 121 · prototype

```
ECheckBoxState SClothAssetSelector::GetCurrentUseMultipleInfluences() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014141)

<a id="sym-1014208"></a>

## SClothAssetSelector::OnCurrentUseMultipleInfluencesChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 122 · prototype

```
void SClothAssetSelector::OnCurrentUseMultipleInfluencesChanged(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014142)

<a id="sym-1014209"></a>

## SClothAssetSelector::GetCurrentSmoothTransition

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 124 · prototype

```
ECheckBoxState SClothAssetSelector::GetCurrentSmoothTransition() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014143)

<a id="sym-1014210"></a>

## SClothAssetSelector::OnCurrentSmoothTransitionChanged

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 125 · prototype

```
void SClothAssetSelector::OnCurrentSmoothTransitionChanged(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014144)

<a id="sym-1014211"></a>

## SClothAssetSelector::IsValidClothLodSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 127 · prototype

```
bool SClothAssetSelector::IsValidClothLodSelected() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014145)

<a id="sym-1014212"></a>

## SClothAssetSelector::OnClothingLodSelected

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 129 · prototype

```
void SClothAssetSelector::OnClothingLodSelected(int32 InNewLod)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014170)

<a id="sym-1014213"></a>

## SClothAssetSelector::SetSelectedAsset

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 132 · prototype

```
void SClothAssetSelector::SetSelectedAsset(TWeakObjectPtr<UClothingAssetBase> InSelectedAsset)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014171)

Комментарий исходника

```
Setters for the list selections so we can handle list selections changing properly
```

<a id="sym-1014214"></a>

## SClothAssetSelector::SetSelectedLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 133 · prototype

```
void SClothAssetSelector::SetSelectedLod(int32 InLodIndex,bool bRefreshMasks=true)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014172)

<a id="sym-1014215"></a>

## SClothAssetSelector::SetSelectedMask

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 134 · prototype

```
void SClothAssetSelector::SetSelectedMask(int32 InMaskIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014173)

<a id="sym-1014216"></a>

## SClothAssetSelector::CanSelectLod

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 159 · prototype

```
bool SClothAssetSelector::CanSelectLod() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014157)

<a id="sym-1014217"></a>

## SClothAssetSelector::CanEditDeformer

Source/Editor/ClothPainter/Private/SClothAssetSelector.h, строка 160 · prototype

```
bool SClothAssetSelector::CanEditDeformer() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014158)

<a id="sym-1014218"></a>

## SClothPaintTab::SClothPaintTab

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 37 · function

```
SClothPaintTab::SClothPaintTab()
```

AST · строки 37–39

```
37 Инициализирует — : bModeApplied(false)
38 Пустое тело функции.
```

<a id="sym-1014219"></a>

## SClothPaintTab::~SClothPaintTab

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 41 · function

```
SClothPaintTab::~SClothPaintTab()
```

AST · строки 41–47

```
43 Если (const ISkeletalMeshEditor* Editor = static_cast<ISkeletalMeshEditor*>(HostingApp.Pin().Get()))
45   Вызывает Editor->GetEditorModeManager().ActivateDefaultMode()
```

<a id="sym-1014220"></a>

## SClothPaintTab::Construct

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 49 · function

```
void SClothPaintTab::Construct(const FArguments & InArgs)
```

AST · строки 49–105

```
52 Объявляет — const IConsoleVariable* const EnableCardLayoutVarriable = IConsoleManager::Get().FindConsoleVariable(TEXT("DetailsPanel.Style.EnableCardLayout"));
53 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Объявляет — FDetailsViewArgs DetailsViewArgs;
56 Записывает в DetailsViewArgs.bAllowSearch значение false
57 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
58 Записывает в DetailsViewArgs.bHideSelectionTip значение true
59 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
60 Записывает в DetailsViewArgs.bShowOptions значение false
61 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
62 Записывает в DetailsViewArgs.StyleKey значение EnableCardLayoutVarriable && EnableCardLayoutVarriable->GetBool() ? MakeShared<FDetailsViewStyleKey>(FDetailsViewStyleKeys::Card()) : MakeShared<FDetailsViewStyleKey>(FDetailsViewStyleKeys::Classic())
66 Записывает в DetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
70 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SClothPaintTab::IsAssetDetailsPanelEnabled))
73 Объявляет — TArray<UObject*> Objects;
74 Вызывает Objects.Add(UClothingAssetCommon::StaticClass()->GetDefaultObject())
75 Вызывает DetailsView->SetObjects(Objects, true)
77 Записывает в HostingApp значение InArgs._InHostingApp
79 Записывает в ModeWidget значение nullptr
81 Объявляет — FSlateIcon TexturePaintIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.MeshPaintMode.TexturePaint");
83 Операция — this->ChildSlot .Padding(4.f) [ SAssignNew(ContentBox, SScrollBox) ]
90 Если (ISkeletalMeshEditor* SkeletalMeshEditor = GetSkeletalMeshEditor())
92   Объявляет — IPersonaToolkit& Persona = SkeletalMeshEditor->GetPersonaToolkit().Get();
94   Операция — ContentBox->AddSlot() [ SAssignNew(SelectorWidget, SClothAssetSelector, Persona.GetMesh()) .OnSelectionChanged(this, &SClothPaintTab::OnAssetSelectionChanged) ]
100   Операция — ContentBox->AddSlot() [ DetailsView->AsShared() ]
```

<a id="sym-1014221"></a>

## SClothPaintTab::Tick

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 107 · function

```
void SClothPaintTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1014222"></a>

## SClothPaintTab::EnterPaintMode

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 112 · function

```
void SClothPaintTab::EnterPaintMode()
```

AST · строки 112–141

```
114 Объявляет — const ISkeletalMeshEditor* SkeletalMeshEditor = GetSkeletalMeshEditor();
115 Если (!SkeletalMeshEditor)
117   Завершает вызов без значения
119 Объявляет — FClothingPaintEditMode* PaintMode = (FClothingPaintEditMode*)SkeletalMeshEditor->GetEditorModeManager().GetActiveMode(PaintModeID);
120 Если (!PaintMode)
122   Завершает вызов без значения
125 Объявляет — FClothPainter* ClothPainter = static_cast<FClothPainter*>(PaintMode->GetMeshPainter());
126 Вызывает check(ClothPainter)
128 Вызывает ClothPainter->Reset()
129 Записывает в ModeWidget значение StaticCastSharedPtr<SClothPaintWidget>(ClothPainter->GetWidget())
131 Операция — ContentBox->AddSlot() [ ModeWidget->AsShared() ]
136 Если (SelectorWidget.IsValid())
138   Объявляет — UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(SelectorWidget->GetSelectedAsset().Get());
139   Вызывает ClothPainter->OnAssetSelectionChanged(Asset, SelectorWidget->GetSelectedLod(), SelectorWidget->GetSelectedMask())
```

<a id="sym-1014223"></a>

## SClothPaintTab::ExitPaintMode

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 143 · function

```
void SClothPaintTab::ExitPaintMode()
```

AST · строки 143–147

```
145 Вызывает ContentBox->RemoveSlot(ModeWidget->AsShared())
146 Записывает в ModeWidget значение nullptr
```

<a id="sym-1014224"></a>

## SClothPaintTab::OnAssetSelectionChanged

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 149 · function

```
void SClothPaintTab::OnAssetSelectionChanged(TWeakObjectPtr<UClothingAssetBase> InAssetPtr,int32 InLodIndex,int32 InMaskIndex)
```

AST · строки 149–176

```
151 Объявляет — const ISkeletalMeshEditor* SkeletalMeshEditor = GetSkeletalMeshEditor();
152 Если (!SkeletalMeshEditor)
154   Завершает вызов без значения
157 Объявляет — FClothingPaintEditMode* PaintMode = (FClothingPaintEditMode*)SkeletalMeshEditor->GetEditorModeManager().GetActiveMode(PaintModeID);
158 Если (PaintMode)
160   Если (FClothPainter* const ClothPainter = static_cast<FClothPainter*>(PaintMode->GetMeshPainter()))
162     Вызывает ClothPainter->OnAssetSelectionChanged(Cast<UClothingAssetCommon>(InAssetPtr.Get()), InLodIndex, InMaskIndex)
166 Объявляет — TArray<UObject*> Objects;
167 Если (UClothingAssetBase* const Asset = InAssetPtr.Get())
169   Вызывает Objects.Add(Asset)
171 Иначе
173   Вызывает Objects.Add(UClothingAssetCommon::StaticClass()->GetDefaultObject())
175 Вызывает DetailsView->SetObjects(Objects, true)
```

<a id="sym-1014225"></a>

## SClothPaintTab::IsAssetDetailsPanelEnabled

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 178 · function

```
bool SClothPaintTab::IsAssetDetailsPanelEnabled()
```

AST · строки 178–192

```
181 Если (DetailsView.IsValid())
183   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailsView->GetSelectedObjects();
185   Если (SelectedObjects.Num() > 0)
187     Возвращает SelectedObjects[0].Get() != UClothingAssetCommon::StaticClass()->GetDefaultObject()
191 Возвращает false
```

<a id="sym-1014226"></a>

## SClothPaintTab::GetPersonaToolkit

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 194 · function

```
TSharedRef<IPersonaToolkit> SClothPaintTab::GetPersonaToolkit() const
```

AST · строки 194–197

```
196 Возвращает GetSkeletalMeshEditor()->GetPersonaToolkit()
```

<a id="sym-1014227"></a>

## SClothPaintTab::GetSkeletalMeshEditor

Source/Editor/ClothPainter/Private/SClothPaintTab.cpp, строка 199 · function

```
ISkeletalMeshEditor * SClothPaintTab::GetSkeletalMeshEditor() const
```

AST · строки 199–205

```
201 Объявляет — ISkeletalMeshEditor* Editor = static_cast<ISkeletalMeshEditor*>(HostingApp.Pin().Get());
202 Вызывает check(Editor)
204 Возвращает Editor
```

<a id="sym-1014228"></a>

## SClothPaintTab::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 25 · function

```
SClothPaintTab::SLATE_BEGIN_ARGS(SClothPaintTab)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1014229"></a>

## SClothPaintTab::SLATE_ARGUMENT

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 27 · prototype

```
SClothPaintTab::SLATE_ARGUMENT(TWeakPtr<class FAssetEditorToolkit>,InHostingApp)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1014230"></a>

## SClothPaintTab::~SClothPaintTab

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 31 · prototype

```
UE_API SClothPaintTab::~SClothPaintTab()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014219)

<a id="sym-1014231"></a>

## SClothPaintTab::Construct

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 34 · prototype

```
UE_API void SClothPaintTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014220)

Комментарий исходника

```
SWidget functions
```

<a id="sym-1014232"></a>

## SClothPaintTab::Tick

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 35 · prototype

```
UE_API void SClothPaintTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014221)

<a id="sym-1014233"></a>

## SClothPaintTab::EnterPaintMode

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 38 · prototype

```
UE_API void SClothPaintTab::EnterPaintMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014222)

Комментарий исходника

```
Setup and teardown the cloth paint UI
```

<a id="sym-1014234"></a>

## SClothPaintTab::ExitPaintMode

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 39 · prototype

```
UE_API void SClothPaintTab::ExitPaintMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014223)

<a id="sym-1014235"></a>

## SClothPaintTab::OnAssetSelectionChanged

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 44 · prototype

```
UE_API void SClothPaintTab::OnAssetSelectionChanged(TWeakObjectPtr<UClothingAssetBase> InAssetPtr,int32 InLodIndex,int32 InMaskIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014224)

Комментарий исходника

```
Called from the selector when the asset selection changes (Asset, LOD, Mask)
```

<a id="sym-1014236"></a>

## SClothPaintTab::IsAssetDetailsPanelEnabled

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 47 · prototype

```
UE_API bool SClothPaintTab::IsAssetDetailsPanelEnabled()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014225)

Комментарий исходника

```
Whether or not the asset config section is enabled for editing
```

<a id="sym-1014237"></a>

## SClothPaintTab::GetSkeletalMeshEditor

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 50 · prototype

```
UE_API ISkeletalMeshEditor * SClothPaintTab::GetSkeletalMeshEditor() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014227)

Комментарий исходника

```
Helpers for getting editor objects
```

<a id="sym-1014238"></a>

## SClothPaintTab::GetPersonaToolkit

Source/Editor/ClothPainter/Private/SClothPaintTab.h, строка 51 · prototype

```
UE_API TSharedRef<IPersonaToolkit> SClothPaintTab::GetPersonaToolkit() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014226)

<a id="sym-1014239"></a>

## SClothPaintWidget::Construct

Source/Editor/ClothPainter/Private/SClothPaintWidget.cpp, строка 33 · function

```
void SClothPaintWidget::Construct(const FArguments & InArgs,FClothPainter * InPainter)
```

AST · строки 33–73

```
35 Записывает в Painter значение InPainter
37 Если (Painter)
39   Вызывает Objects.Add(Painter->GetBrushSettings())
40   Вызывает Objects.Add(Painter->GetPainterSettings())
42   Объявляет — UObject* ToolSettings = Painter->GetSelectedTool()->GetSettingsObject();
43   Если (ToolSettings)
45     Вызывает Objects.Add(ToolSettings)
46     Вызывает Painter->GetSelectedTool()->RegisterSettingsObjectCustomizations(DetailsView.Get())
49   Записывает в ClothPainterSettings значение Cast<UClothPainterSettings>(InPainter->GetPainterSettings())
50   Вызывает CreateDetailsView(InPainter)
53 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(FMargin(0.0f, 3.0f, 0.0f, 0.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ DetailsView->AsShared() ] ] ] ]
```

<a id="sym-1014240"></a>

## SClothPaintWidget::CreateDetailsView

Source/Editor/ClothPainter/Private/SClothPaintWidget.cpp, строка 75 · function

```
void SClothPaintWidget::CreateDetailsView(FClothPainter * InPainter)
```

AST · строки 75–92

```
77 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
79 Объявляет — FDetailsViewArgs DetailsViewArgs;
80 Записывает в DetailsViewArgs.bAllowSearch значение false
81 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
82 Записывает в DetailsViewArgs.bHideSelectionTip значение true
83 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
84 Записывает в DetailsViewArgs.bShowOptions значение false
85 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
87 Записывает в DetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
88 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UClothPainterSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FClothPaintSettingsCustomization::MakeInstance, InPainter))
89 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UPaintBrushSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FClothPaintBrushSettingsCustomization::MakeInstance))
91 Вызывает DetailsView->SetObjects(Objects, true)
```

<a id="sym-1014241"></a>

## SClothPaintWidget::OnRefresh

Source/Editor/ClothPainter/Private/SClothPaintWidget.cpp, строка 94 · function

```
void SClothPaintWidget::OnRefresh()
```

AST · строки 94–113

```
96 Если (DetailsView.IsValid())
98   Вызывает Objects.Reset()
100   Вызывает Objects.Add(Painter->GetPainterSettings())
102   Объявляет — UObject* ToolSettings = Painter->GetSelectedTool()->GetSettingsObject();
103   Если (ToolSettings)
105     Вызывает Objects.Add(ToolSettings)
106     Вызывает Painter->GetSelectedTool()->RegisterSettingsObjectCustomizations(DetailsView.Get())
109   Вызывает Objects.Add(Painter->GetBrushSettings())
111   Вызывает DetailsView->SetObjects(Objects, true)
```

<a id="sym-1014242"></a>

## SClothPaintWidget::Reset

Source/Editor/ClothPainter/Private/SClothPaintWidget.cpp, строка 115 · function

```
void SClothPaintWidget::Reset()
```

Передаёт управление OnRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает OnRefresh()
```

<a id="sym-1014243"></a>

## SClothPaintWidget::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SClothPaintWidget.h, строка 18 · function

```
SClothPaintWidget::SLATE_BEGIN_ARGS(SClothPaintWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1014244"></a>

## SClothPaintWidget::SLATE_END_ARGS

Source/Editor/ClothPainter/Private/SClothPaintWidget.h, строка 19 · prototype

```
SClothPaintWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1014245"></a>

## SClothPaintWidget::CreateDetailsView

Source/Editor/ClothPainter/Private/SClothPaintWidget.h, строка 22 · prototype

```
void SClothPaintWidget::CreateDetailsView(FClothPainter * InPainter)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014240)

<a id="sym-1014246"></a>

## SClothPaintWidget::OnRefresh

Source/Editor/ClothPainter/Private/SClothPaintWidget.h, строка 25 · prototype

```
void SClothPaintWidget::OnRefresh()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014241)

Комментарий исходника

```
Refresh the widget such as when entering the paint mode
```

<a id="sym-1014247"></a>

## SClothPaintWidget::Reset

Source/Editor/ClothPainter/Private/SClothPaintWidget.h, строка 28 · prototype

```
void SClothPaintWidget::Reset()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014242)

Комментарий исходника

```
Resets the selections and puts the widget back to starting state
```

<a id="sym-1014248"></a>

## SCopyVertexColorSettingsPanel::Construct

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.cpp, строка 35 · function

```
void SCopyVertexColorSettingsPanel::Construct(const FArguments & InArgs,UClothingAssetCommon * InAsset,int32 InLOD,FPointWeightMap * InMask)
```

AST · строки 35–103

```
37 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView;
41 Записывает в SelectedAssetPtr значение InAsset
42 Записывает в SelectedLOD значение InLOD
43 Записывает в SelectedMask значение InMask
45 Объявляет — FDetailsViewArgs DetailsViewArgs;
47 Записывает в DetailsViewArgs.bAllowSearch значение false
48 Записывает в DetailsViewArgs.bHideSelectionTip значение true
49 Записывает в DetailsViewArgs.bLockable значение false
50 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
51 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
52 Записывает в DetailsViewArgs.NotifyHook значение nullptr
53 Записывает в DetailsViewArgs.bShowOptions значение true
54 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
55 Записывает в DetailsViewArgs.bShowScrollBar значение false
58 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
60 Записывает в StructureViewArgs.bShowObjects значение true
61 Записывает в StructureViewArgs.bShowAssets значение true
62 Записывает в StructureViewArgs.bShowClasses значение true
63 Записывает в StructureViewArgs.bShowInterfaces значение true
66 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
68 Объявляет — FStructOnScope* Struct = new FStructOnScope(FCopyVertexColorToClothParams::StaticStruct(), (uint8*)&CopyParams);
69 Вызывает StructureDetailsView->SetStructureData(MakeShareable(Struct))
71 Операция — this->ChildSlot [ SNew(SBox) .MinDesiredWidth(300.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(500.0f) .Padding(2) [ StructureDetailsView->GetWidget()->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .Text(LOCTEXT("Label_Copy", "Copy")) .OnClicked(this, &SCopyVertexColorSettingsPanel::OnCopyClicked) .ToolTipText(LOCTEXT("Label_Copy_Tooltip", "Copy vertex colors from selected channel to this mask.")) ] ] ] ]
```

<a id="sym-1014249"></a>

## GetColorChannelAsFloat

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.cpp, строка 106 · function

```
float GetColorChannelAsFloat(const FColor & Color,ESourceColorChannel Channel,float ScalingFactor)
```

AST · строки 106–126

```
108 Объявляет — uint8 Value = 0;
109 Выбор ветви — switch (Channel)
111   Ветка ESourceColorChannel::Red
112     Записывает в Value значение Color.R
113     Выходит из ближайшего цикла или switch — break;
114   Ветка ESourceColorChannel::Green
115     Записывает в Value значение Color.G
116     Выходит из ближайшего цикла или switch — break;
117   Ветка ESourceColorChannel::Blue
118     Записывает в Value значение Color.B
119     Выходит из ближайшего цикла или switch — break;
120   Ветка ESourceColorChannel::Alpha
121     Записывает в Value значение Color.A
122     Выходит из ближайшего цикла или switch — break;
125 Возвращает (Value / 255.f) * ScalingFactor
```

<a id="sym-1014250"></a>

## SCopyVertexColorSettingsPanel::OnCopyClicked

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.cpp, строка 129 · function

```
FReply SCopyVertexColorSettingsPanel::OnCopyClicked()
```

AST · строки 129–151

```
131 Объявляет — UClothingAssetCommon* Asset = SelectedAssetPtr.Get();
132 Если (Asset && SelectedMask)
134   Объявляет — const FClothLODDataCommon& ClothLODData = Asset->LodData[SelectedLOD];
136   Вызывает check(ClothLODData.PhysicalMeshData.Vertices.Num() == ClothLODData.PhysicalMeshData.VertexColors.Num())
137   Объявляет — int32 NumVerts = ClothLODData.PhysicalMeshData.Vertices.Num();
138   Вызывает check(SelectedMask->Values.Num() == NumVerts)
140   Цикл — for (int32 VertIdx = 0; VertIdx < NumVerts; VertIdx++)
142     Объявляет — const FColor VertColor = ClothLODData.PhysicalMeshData.VertexColors[VertIdx];
143     Записывает в SelectedMask->Values[VertIdx] значение GetColorChannelAsFloat(VertColor, CopyParams.ColorChannel, CopyParams.ScalingFactor)
148 Вызывает FSlateApplication::Get().DismissAllMenus()
150 Возвращает FReply::Handled()
```

<a id="sym-1014251"></a>

## SCopyVertexColorSettingsPanel::SLATE_BEGIN_ARGS

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.h, строка 20 · function

```
SCopyVertexColorSettingsPanel::SLATE_BEGIN_ARGS(SCopyVertexColorSettingsPanel)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1014252"></a>

## SCopyVertexColorSettingsPanel::SLATE_END_ARGS

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.h, строка 22 · prototype

```
SCopyVertexColorSettingsPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1014253"></a>

## SCopyVertexColorSettingsPanel::OnCopyClicked

Source/Editor/ClothPainter/Private/SCopyVertexColorSettingsPanel.h, строка 32 · prototype

```
FReply SCopyVertexColorSettingsPanel::OnCopyClicked()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014250)

Комментарий исходника

```
Handle 'Copy' button being clicked
```

<a id="sym-1014254"></a>

## FClothPaintingModule::StartupModule

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 25 · prototype

```
void FClothPaintingModule::StartupModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014057)

<a id="sym-1014255"></a>

## FClothPaintingModule::ShutdownModule

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 26 · prototype

```
void FClothPaintingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014068)

<a id="sym-1014256"></a>

## FClothPaintingModule::SetupMode

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 29 · prototype

```
void FClothPaintingModule::SetupMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014058)

Комментарий исходника

```
Setup and register our editmode
```

<a id="sym-1014257"></a>

## FClothPaintingModule::ShutdownMode

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 32 · prototype

```
void FClothPaintingModule::ShutdownMode()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014070)

Комментарий исходника

```
Unregister and shut down our edit mode
```

<a id="sym-1014258"></a>

## FClothPaintingModule::ExtendApplicationMode

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 37 · prototype

```
TSharedRef<FApplicationMode> FClothPaintingModule::ExtendApplicationMode(const FName ModeName,TSharedRef<FApplicationMode> InMode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014059)

Комментарий исходника

```
Extends the skeletal mesh editor mode
```

<a id="sym-1014259"></a>

## FClothPaintingModule::RegisterMenus

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 46 · prototype

```
void FClothPaintingModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014061)

Комментарий исходника

```
Extend toolbars and menus
```

<a id="sym-1014260"></a>

## FClothPaintingModule::ExtendSkelMeshEditorToolbar

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 49 · prototype

```
TSharedRef<FExtender> FClothPaintingModule::ExtendSkelMeshEditorToolbar(const TSharedRef<FUICommandList> InCommandList,TSharedRef<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014060)

Комментарий исходника

```
Extends a skeletal mesh editor instance toolbar
```

<a id="sym-1014261"></a>

## FClothPaintingModule::GetPaintToolsButtonText

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 55 · prototype

```
FText FClothPaintingModule::GetPaintToolsButtonText(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014063)

Комментарий исходника

```
Gets text for the enable paint tools button
```

<a id="sym-1014262"></a>

## FClothPaintingModule::GetPaintToolsButtonToolTip

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 58 · prototype

```
FText FClothPaintingModule::GetPaintToolsButtonToolTip(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014064)

Комментарий исходника

```
Gets tool tip for the enable paint tools button
```

<a id="sym-1014263"></a>

## FClothPaintingModule::OnToggleMode

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 61 · prototype

```
void FClothPaintingModule::OnToggleMode(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014066)

Комментарий исходника

```
Toggles paint mode on the clothing tab
```

<a id="sym-1014264"></a>

## FClothPaintingModule::IsPaintModeActive

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 64 · prototype

```
bool FClothPaintingModule::IsPaintModeActive(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014065)

Комментарий исходника

```
Return true if currently in paint mode
```

<a id="sym-1014265"></a>

## FClothPaintingModule::GetActiveClothTab

Source/Editor/ClothPainter/Public/ClothPaintingModule.h, строка 67 · prototype

```
TSharedPtr<SClothPaintTab> FClothPaintingModule::GetActiveClothTab(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor,bool bInvoke=true) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014067)

Комментарий исходника

```
Gets the current active clothing tab, will invoke (spawn or draw attention to) if bInvoke == true
```

<a id="sym-1014266"></a>

## IClothingAssetExporterClassProvider::GetClothingAssetExporterClass

Source/Editor/ClothPainter/Public/ClothingAssetExporter.h, строка 27 · prototype

```
TSubclassOf<UClothingAssetExporter> IClothingAssetExporterClassProvider::GetClothingAssetExporterClass() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1014267"></a>

## UClothingAssetExporter::GetExportedType

Source/Editor/ClothPainter/Public/ClothingAssetExporter.h, строка 38 · prototype

```
UClass * UClothingAssetExporter::GetExportedType() const
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014268"></a>

## UClothingAssetExporter::Export

Source/Editor/ClothPainter/Public/ClothingAssetExporter.h, строка 46 · prototype

```
void UClothingAssetExporter::Export(const UClothingAssetBase * ClothingAsset,UObject * ExportedAsset)
```

Явное объявление · строки 46–46

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014269"></a>

## ForEachClothingAssetExporter

Source/Editor/ClothPainter/Public/ClothingAssetExporter.h, строка 54 · prototype

```
void ForEachClothingAssetExporter(TFunctionRef<void (UClass *)> Function)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014072)

Комментарий исходника

```
Call the specified function for each asset exporter plugin currently loaded, passing the target exported type as a parameter.
\param Function the function to call for each asset exporter found.
```

<a id="sym-1014270"></a>

## ExportClothingAsset

Source/Editor/ClothPainter/Public/ClothingAssetExporter.h, строка 61 · prototype

```
void ExportClothingAsset(const UClothingAssetBase * ClothingAsset,UClass * ExportedType)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014073)

Комментарий исходника

```
Open a dialog and create a new asset of the specified type, then call the associated export function on it.
\param ClothingAsset the asset to export.
\param ExportedType the exported type.
```

<a id="sym-1014271"></a>

## FCopyVertexColorToClothParams::FCopyVertexColorToClothParams

Source/Editor/ClothPainter/Public/CopyVertexColorToClothParams.h, строка 25 · function

```
FCopyVertexColorToClothParams::FCopyVertexColorToClothParams()
```

AST · строки 25–28

```
26 Инициализирует — : ColorChannel(ESourceColorChannel::Red) , ScalingFactor(1.f)
28 Пустое тело функции.
```

<a id="sym-1014272"></a>

## LogAndToastWarning

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 90 · function

```
void LogAndToastWarning(const FText & Error)
```

AST · строки 90–97

```
92 Объявляет — FNotificationInfo Info(Error);
93 Записывает в Info.ExpireDuration значение 5.0f
94 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
96 Вызывает UE_LOGF(LogClothingAssetFactory, Warning, "%ls", *Error.ToString())
```

<a id="sym-1014273"></a>

## UClothingAssetFactory::UClothingAssetFactory

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 99 · function

```
UClothingAssetFactory::UClothingAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 99–102

```
100 Инициализирует — : Super(ObjectInitializer)
101 Пустое тело функции.
```

<a id="sym-1014274"></a>

## UClothingAssetFactory::GetSupportedSourceAssetType

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 104 · function

```
const UClass * UClothingAssetFactory::GetSupportedSourceAssetType() const
```

Возвращает результат USkeletalMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает USkeletalMesh::StaticClass()
```

<a id="sym-1014275"></a>

## UClothingAssetFactory::CreateFromSourceAsset

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 109 · function

```
TArray<UClothingAssetBase * > UClothingAssetFactory::CreateFromSourceAsset(USkeletalMesh * TargetMesh,const UObject * SourceAsset) const
```

AST с фрагментами · строки 109–129

```
111 Объявляет — TArray<UClothingAssetBase*> ClothingAssets;
112 Если (const USkeletalMesh* const SourceSkeletalMesh = Cast<USkeletalMesh>(SourceAsset))
114   Перебор — for (const UClothingAssetBase* const ClothingAsset : SourceSkeletalMesh->GetMeshClothingAssets())
116     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, ""): CreateFromExistingCloth will be moved out of UClothingAssetFactoryBase to this class
125     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
128 Возвращает ClothingAssets
```

<a id="sym-1014276"></a>

## UClothingAssetFactory::CreateFromSkeletalMesh

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 131 · function

```
UClothingAssetBase * UClothingAssetFactory::CreateFromSkeletalMesh(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

AST · строки 131–207

```
134 Если (!TargetMesh)
136   Возвращает nullptr
139 Объявляет — FSkeletalMeshModel* Mesh = TargetMesh->GetImportedModel();
142 Если (!Mesh)
144   Возвращает nullptr
148 Если (!Mesh->LODModels.IsValidIndex(Params.LodIndex))
150   Возвращает nullptr
153 Объявляет — FSkeletalMeshLODModel& LodModel = Mesh->LODModels[Params.LodIndex];
156 Если (!LodModel.Sections.IsValidIndex(Params.SourceSection))
158   Возвращает nullptr
162 Объявляет — FSkelMeshSection& SourceSection = LodModel.Sections[Params.SourceSection];
165 Если (SourceSection.HasClothingData())
167   Возвращает nullptr
170 Объявляет — const FString SanitizedName = ObjectTools::SanitizeObjectName(Params.AssetName);
171 Объявляет — const FName ObjectName = StaticFindObject(UClothingAssetBase::StaticClass(), TargetMesh, *SanitizedName) ? MakeUniqueObjectName(TargetMesh, UClothingAssetBase::StaticClass(), FName(SanitizedName)) : FName(SanitizedName);
175 Объявляет — UClothingAssetCommon* NewAsset = NewObject<UClothingAssetCommon>(TargetMesh, ObjectName);
176 Вызывает NewAsset->SetFlags(RF_Transactional)
179 Вызывает NewAsset->AddNewLod()
180 Объявляет — FClothLODDataCommon& LodData = NewAsset->LodData.Last();
182 Если (ImportToLodInternal(TargetMesh, Params.LodIndex, Params.SourceSection, NewAsset, LodData, Params.LodIndex))
184   Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(TargetMesh);
185   Если (Params.bRemoveFromMesh)
188     Вызывает TargetMesh->RemoveMeshSection(Params.LodIndex, Params.SourceSection)
192   Записывает в NewAsset->AssetGuid значение FGuid::NewGuid()
195   Записывает в NewAsset->PhysicsAsset значение Params.PhysicsAsset.LoadSynchronous()
198   Вызывает NewAsset->RefreshBoneMapping(TargetMesh)
201   Вызывает NewAsset->InvalidateAllCachedData()
203   Возвращает NewAsset
206 Возвращает nullptr
```

<a id="sym-1014277"></a>

## UClothingAssetFactory::CreateFromExistingCloth

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 209 · function

```
UClothingAssetBase * UClothingAssetFactory::CreateFromExistingCloth(USkeletalMesh * TargetMesh,const USkeletalMesh *,const UClothingAssetBase * SourceAsset) const
```

AST · строки 209–232

```
211 Объявляет — const UClothingAssetCommon* const SourceClothingAsset = Cast<const UClothingAssetCommon>(SourceAsset);
213 Если (!SourceClothingAsset)
215   Возвращает nullptr
219 Объявляет — const FName NewAssetName = StaticFindObject(UClothingAssetBase::StaticClass(), TargetMesh, *SourceClothingAsset->GetName()) ? MakeUniqueObjectName(TargetMesh, UClothingAssetBase::StaticClass(), SourceClothingAsset->GetFName()) : SourceClothingAsset->GetFName();
223 Объявляет — UClothingAssetCommon* const NewAsset = DuplicateObject<UClothingAssetCommon>(SourceClothingAsset, TargetMesh, NewAssetName);
225 Записывает в NewAsset->AssetGuid значение FGuid::NewGuid()
227 Вызывает NewAsset->LodMap.Empty()
228 Вызывает NewAsset->RefreshBoneMapping(TargetMesh)
229 Вызывает NewAsset->InvalidateAllCachedData()
231 Возвращает NewAsset
```

<a id="sym-1014278"></a>

## UClothingAssetFactory::ImportLodToClothing

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 234 · function

```
UClothingAssetBase * UClothingAssetFactory::ImportLodToClothing(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

AST · строки 234–316

```
236 Если (!TargetMesh)
239   Вызывает LogAndToastWarning(LOCTEXT("Warning_InvalidLodMesh", "Failed to import clothing LOD, invalid target mesh specified"))
240   Возвращает nullptr
243 Если (!Params.TargetAsset.IsValid())
246   Вызывает LogAndToastWarning(LOCTEXT("Warning_InvalidClothTarget", "Failed to import clothing LOD, invalid target clothing object"))
247   Возвращает nullptr
250 Объявляет — FSkeletalMeshModel* MeshResource = TargetMesh->GetImportedModel();
251 Вызывает check(MeshResource)
253 Объявляет — const int32 NumMeshLods = MeshResource->LODModels.Num();
255 Если (UClothingAssetBase* TargetClothing = Params.TargetAsset.Get())
258   Объявляет — int32 MeshAssetIndex = INDEX_NONE;
259   Если (TargetMesh->GetMeshClothingAssets().Find(TargetClothing, MeshAssetIndex))
262     Если (UClothingAssetCommon* const ConcreteTarget = Cast<UClothingAssetCommon>(TargetClothing))
264       Объявляет — const FClothLODDataCommon* RemapSource = nullptr;
266       Если (Params.bRemapParameters)
268         Если (Params.TargetLod == ConcreteTarget->GetNumLods())
271           Записывает в RemapSource значение &ConcreteTarget->LodData.Last()
273         Иначе
276           Вызывает check(ConcreteTarget->LodData.IsValidIndex(Params.TargetLod))
277           Записывает в RemapSource значение &ConcreteTarget->LodData[Params.TargetLod]
281       Если (Params.TargetLod == ConcreteTarget->GetNumLods())
283         Вызывает ConcreteTarget->AddNewLod()
285       Иначе
285         Если (!ConcreteTarget->LodData.IsValidIndex(Params.TargetLod))
287           Вызывает LogAndToastWarning(LOCTEXT("Warning_InvalidLodTarget", "Failed to import clothing LOD, invalid target LOD."))
288           Возвращает nullptr
291       Объявляет — FClothLODDataCommon& NewLod = ConcreteTarget->LodData[Params.TargetLod];
293       Если (Params.TargetLod > 0 && Params.bRemapParameters)
295         Записывает в RemapSource значение &ConcreteTarget->LodData[Params.TargetLod - 1]
298       Если (ImportToLodInternal(TargetMesh, Params.LodIndex, Params.SourceSection, ConcreteTarget, NewLod, Params.TargetLod, RemapSource))
301         Вызывает ConcreteTarget->RefreshBoneMapping(TargetMesh)
304         Вызывает ConcreteTarget->BuildLodTransitionData()
307         Вызывает ConcreteTarget->InvalidateAllCachedData()
309         Возвращает ConcreteTarget
315 Возвращает nullptr
```

<a id="sym-1014279"></a>

## UClothingAssetFactory::ImportToLodInternal

Source/Editor/ClothingSystemEditor/Private/ClothingAssetFactory.cpp, строка 318 · function

```
bool UClothingAssetFactory::ImportToLodInternal(USkeletalMesh * SourceMesh,int32 SourceLodIndex,int32 SourceSectionIndex,UClothingAssetCommon * DestAsset,FClothLODDataCommon & DestLod,int32 DestLodIndex,const FClothLODDataCommon * InParameterRemapSource)
```

AST · строки 318–528

```
327 Если (!SourceMesh || !SourceMesh->GetImportedModel())
330   Возвращает false
333 Объявляет — FSkeletalMeshModel* SkeletalResource = SourceMesh->GetImportedModel();
335 Если (!SkeletalResource->LODModels.IsValidIndex(SourceLodIndex))
338   Возвращает false
341 Объявляет — FSkeletalMeshLODModel& SourceLod = SkeletalResource->LODModels[SourceLodIndex];
343 Если (!SourceLod.Sections.IsValidIndex(SourceSectionIndex))
346   Возвращает false
349 Объявляет — FSkelMeshSection& SourceSection = SourceLod.Sections[SourceSectionIndex];
351 Объявляет — const int32 NumVerts = SourceSection.SoftVertices.Num();
352 Объявляет — const int32 NumIndices = SourceSection.NumTriangles * 3;
353 Объявляет — const int32 BaseIndex = SourceSection.BaseIndex;
354 Объявляет — const int32 BaseVertexIndex = SourceSection.BaseVertexIndex;
357 Объявляет — TArray<FVector> UniqueVerts;
358 Объявляет — TArray<uint32> OriginalIndexes;
360 Объявляет — TArray<uint32> IndexRemap;
361 Вызывает IndexRemap.AddDefaulted(NumVerts)
363 Объявляет — static const float ThreshSq = SMALL_NUMBER * SMALL_NUMBER;
364 Цикл — for(int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
366   Объявляет — const FSoftSkinVertex& SourceVert = SourceSection.SoftVertices[VertIndex];
368   Объявляет — bool bUnique = true;
369   Объявляет — int32 RemapIndex = INDEX_NONE;
371   Объявляет — const int32 NumUniqueVerts = UniqueVerts.Num();
372   Цикл — for(int32 UniqueVertIndex = 0; UniqueVertIndex < NumUniqueVerts; ++UniqueVertIndex)
374     Объявляет — FVector& UniqueVert = UniqueVerts[UniqueVertIndex];
376     Если ((UniqueVert - (FVector)SourceVert.Position).SizeSquared() <= ThreshSq)
379       Записывает в bUnique значение false
380       Записывает в RemapIndex значение UniqueVertIndex
382       Выходит из ближайшего цикла или switch — break;
386   Если (bUnique)
389     Вызывает UniqueVerts.Add((FVector)SourceVert.Position)
390     Вызывает OriginalIndexes.Add(VertIndex)
391     Записывает в IndexRemap[VertIndex] значение UniqueVerts.Num() - 1
393   Иначе
395     Записывает в IndexRemap[VertIndex] значение RemapIndex
400 Объявляет — const int32 NumUniqueVerts = UniqueVerts.Num();
405 Объявляет — TArray<FVector3f> CachedPositions;
406 Объявляет — TArray<FVector3f> CachedNormals;
407 Объявляет — TArray<uint32> CachedIndices;
408 Объявляет — int32 NumSourceMasks = 0;
409 Объявляет — TArray<FPointWeightMap> SourceMaskCopy;
411 Объявляет — bool bPerformParamterRemap = false;
413 Если (InParameterRemapSource)
415   Объявляет — const FClothPhysicalMeshData& RemapPhysMesh = InParameterRemapSource->PhysicalMeshData;
416   Записывает в CachedPositions значение RemapPhysMesh.Vertices
417   Записывает в CachedNormals значение RemapPhysMesh.Normals
418   Записывает в CachedIndices значение RemapPhysMesh.Indices
419   Записывает в SourceMaskCopy значение InParameterRemapSource->PointWeightMaps
420   Записывает в NumSourceMasks значение SourceMaskCopy.Num()
422   Записывает в bPerformParamterRemap значение true
425 Объявляет — FClothPhysicalMeshData& PhysMesh = DestLod.PhysicalMeshData;
426 Вызывает PhysMesh.Reset(NumUniqueVerts, NumIndices)
428 Объявляет — const FSkeletalMeshLODModel* const DestLodModel = SkeletalResource->LODModels.IsValidIndex(DestLodIndex) ? // The dest section LOD level might not exist yet, that shouldn't prevent a cloth asset LOD creation &SkeletalResource->LODModels[DestLodIndex] : nullptr;
432 Цикл — for(int32 VertexIndex = 0; VertexIndex < NumUniqueVerts; ++VertexIndex)
434   Объявляет — const FSoftSkinVertex& SourceVert = SourceSection.SoftVertices[OriginalIndexes[VertexIndex]];
436   Записывает в PhysMesh.Vertices[VertexIndex] значение SourceVert.Position
437   Записывает в PhysMesh.Normals[VertexIndex] значение SourceVert.TangentZ
438   Записывает в PhysMesh.VertexColors[VertexIndex] значение SourceVert.Color
440   Объявляет — FClothVertBoneData& BoneData = PhysMesh.BoneData[VertexIndex];
441   Цикл — for(int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
443     Объявляет — uint16 SourceIndex = SourceSection.BoneMap[SourceVert.InfluenceBones[InfluenceIndex]];
446     Цикл с условием — while (DestLodModel && !DestLodModel->ActiveBoneIndices.Contains(SourceIndex))
448       Записывает в SourceIndex значение SourceMesh->GetRefSkeleton().GetParentIndex(SourceIndex)
451     Если (SourceIndex != INDEX_NONE)
453       Объявляет — FName BoneName = SourceMesh->GetRefSkeleton().GetBoneName(SourceIndex);
454       Записывает в BoneData.BoneIndices[InfluenceIndex] значение DestAsset->UsedBoneNames.AddUnique(BoneName)
455       Записывает в BoneData.BoneWeights[InfluenceIndex] значение (float)SourceVert.InfluenceWeights[InfluenceIndex] / UE::AnimationCore::MaxRawBoneWeightFloat
461 Объявляет — FPointWeightMap& PhysMeshMaxDistances = PhysMesh.AddWeightMap(EWeightMapTargetCommon::MaxDistance);
462 Вызывает PhysMeshMaxDistances.Initialize(PhysMesh.Vertices.Num())
465 Вызывает DestLod.PointWeightMaps.AddDefaulted()
466 Объявляет — FPointWeightMap& LodMaxDistances = DestLod.PointWeightMaps.Last();
467 Вызывает LodMaxDistances.Initialize(PhysMeshMaxDistances, EWeightMapTargetCommon::MaxDistance)
469 Записывает в PhysMesh.MaxBoneWeights значение SourceSection.MaxBoneInfluences
471 Цикл — for(int32 IndexIndex = 0; IndexIndex < NumIndices; ++IndexIndex)
473   Записывает в PhysMesh.Indices[IndexIndex] значение SourceLod.IndexBuffer[BaseIndex + IndexIndex] - BaseVertexIndex
474   Записывает в PhysMesh.Indices[IndexIndex] значение IndexRemap[PhysMesh.Indices[IndexIndex]]
478 Объявляет — const int32 NumTriangles = PhysMesh.Indices.Num() / 3;
479 Цикл — for(int32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
481   Объявляет — FVector A = (FVector)PhysMesh.Vertices[PhysMesh.Indices[TriIndex * 3 + 0]];
482   Объявляет — FVector B = (FVector)PhysMesh.Vertices[PhysMesh.Indices[TriIndex * 3 + 1]];
483   Объявляет — FVector C = (FVector)PhysMesh.Vertices[PhysMesh.Indices[TriIndex * 3 + 2]];
485   Объявляет — FVector TriNormal = (B - A) ^ (C - A);
486   Если (TriNormal.SizeSquared() <= SMALL_NUMBER)
489     Вызывает LogAndToastWarning(FText::Format(LOCTEXT("Colinear_Error", "Failed to generate clothing sim mesh due to degenerate triangle, found conincident vertices in triangle A={0} B={1} C={2}"), FText::FromString(A.ToString()), FText::FromString(B.ToString()), FText::FromString(C.ToString())))
491     Возвращает false
495 Если (bPerformParamterRemap)
497   Объявляет — ClothingMeshUtils::FVertexParameterMapper ParameterRemapper(PhysMesh.Vertices, PhysMesh.Normals, CachedPositions, CachedNormals, CachedIndices);
499   Вызывает DestLod.PointWeightMaps.Reset(NumSourceMasks)
501   Цикл — for(int32 MaskIndex = 0; MaskIndex < NumSourceMasks; ++MaskIndex)
503     Объявляет — const FPointWeightMap& SourceMask = SourceMaskCopy[MaskIndex];
505     Вызывает DestLod.PointWeightMaps.AddDefaulted()
506     Объявляет — FPointWeightMap& DestMask = DestLod.PointWeightMaps.Last();
508     Вызывает DestMask.Initialize(PhysMesh.Vertices.Num())
509     Записывает в DestMask.CurrentTarget значение SourceMask.CurrentTarget
510     Записывает в DestMask.bEnabled значение SourceMask.bEnabled
512     Вызывает ParameterRemapper.Map(SourceMask.Values, DestMask.Values)
515   Вызывает DestAsset->ApplyParameterMasks()
518 Объявляет — int32 LODVertexBudget;
519 Если (GConfig->GetInt(TEXT("ClothSettings"), TEXT("LODVertexBudget"), LODVertexBudget, GEditorIni) && LODVertexBudget > 0 && NumUniqueVerts > LODVertexBudget)
521   Вызывает LogAndToastWarning(FText::Format(LOCTEXT("LODVertexBudgetWarning", "This cloth LOD has {0} more vertices than what is budgeted on this project (current={1}, budget={2})"), NumUniqueVerts - LODVertexBudget, NumUniqueVerts, LODVertexBudget))
527 Возвращает true
```

<a id="sym-1014280"></a>

## IMPLEMENT_MODULE

Source/Editor/ClothingSystemEditor/Private/ClothingSystemEditorModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FClothingSystemEditorModule,ClothingSystemEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1014281"></a>

## FClothingSystemEditorModule::FClothingSystemEditorModule

Source/Editor/ClothingSystemEditor/Private/ClothingSystemEditorModule.cpp, строка 12 · function

```
FClothingSystemEditorModule::FClothingSystemEditorModule()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-1014282"></a>

## FClothingSystemEditorModule::StartupModule

Source/Editor/ClothingSystemEditor/Private/ClothingSystemEditorModule.cpp, строка 17 · function

```
void FClothingSystemEditorModule::StartupModule()
```

AST · строки 17–20

```
19 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothingAssetFactoryProvider::FeatureName, this)
```

<a id="sym-1014283"></a>

## FClothingSystemEditorModule::ShutdownModule

Source/Editor/ClothingSystemEditor/Private/ClothingSystemEditorModule.cpp, строка 22 · function

```
void FClothingSystemEditorModule::ShutdownModule()
```

AST · строки 22–25

```
24 Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothingAssetFactoryProvider::FeatureName, this)
```

<a id="sym-1014284"></a>

## FClothingSystemEditorModule::GetFactory

Source/Editor/ClothingSystemEditor/Private/ClothingSystemEditorModule.cpp, строка 27 · function

```
UClothingAssetFactoryBase * FClothingSystemEditorModule::GetFactory()
```

AST · строки 27–30

```
29 Возвращает UClothingAssetFactory::StaticClass()->GetDefaultObject<UClothingAssetFactoryBase>()
```

<a id="sym-1014285"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogClothingAssetFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1014286"></a>

## UClothingAssetFactory::UClothingAssetFactory

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 52 · prototype

```
UE_API UClothingAssetFactory::UClothingAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014273)

<a id="sym-1014287"></a>

## UClothingAssetFactory::GetSupportedSourceAssetType

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 54 · prototype

```
UE_API const UClass * UClothingAssetFactory::GetSupportedSourceAssetType() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014274)

<a id="sym-1014288"></a>

## UClothingAssetFactory::CreateFromSourceAsset

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 56 · prototype

```
UE_API TArray<UClothingAssetBase * > UClothingAssetFactory::CreateFromSourceAsset(USkeletalMesh * TargetMesh,const UObject * SourceAsset) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014275)

<a id="sym-1014289"></a>

## UClothingAssetFactory::CreateFromSkeletalMesh

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 58 · prototype

```
UE_API UClothingAssetBase * UClothingAssetFactory::CreateFromSkeletalMesh(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014276)

<a id="sym-1014290"></a>

## UClothingAssetFactory::ImportLodToClothing

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 60 · prototype

```
UE_API UClothingAssetBase * UClothingAssetFactory::ImportLodToClothing(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014278)

<a id="sym-1014291"></a>

## UClothingAssetFactory::CreateFromExistingCloth

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 64 · function

```
UClothingAssetBase * UClothingAssetFactory::CreateFromExistingCloth(USkeletalMesh * TargetMesh,USkeletalMesh * SourceMesh,UClothingAssetBase * SourceAsset)
```

AST · строки 64–67

```
66 Возвращает static_cast<const UClothingAssetFactory*>(this)->CreateFromExistingCloth(TargetMesh, SourceMesh, SourceAsset)
```

<a id="sym-1014292"></a>

## UClothingAssetFactory::CreateFromExistingCloth

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 80 · prototype

```
UClothingAssetBase * UClothingAssetFactory::CreateFromExistingCloth(USkeletalMesh * TargetMesh,const USkeletalMesh * SourceMesh,const UClothingAssetBase * SourceAsset) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014277)

Комментарий исходника

```
Given a target mesh and a source clothing asset bound to source mesh, clone the clothing asset for
use on the target mesh
@param TargetMesh - The mesh to target
@param SourceMesh - The mesh to copy the clothing asset from
@param SourceAsset - The clothing asset to copy
```

<a id="sym-1014293"></a>

## UClothingAssetFactory::ImportToLodInternal

Source/Editor/ClothingSystemEditor/Public/ClothingAssetFactory.h, строка 83 · prototype

```
bool UClothingAssetFactory::ImportToLodInternal(USkeletalMesh * SourceMesh,int32 SourceLodIndex,int32 SourceSectionIndex,UClothingAssetCommon * DestAsset,FClothLODDataCommon & DestLod,int32 DestLodIndex,const FClothLODDataCommon * InParameterRemapSource=nullptr)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014279)

Комментарий исходника

```
Handles internal import of LODs
```

<a id="sym-1014294"></a>

## FClothingSystemEditorModule::FClothingSystemEditorModule

Source/Editor/ClothingSystemEditor/Public/ClothingSystemEditorModule.h, строка 16 · prototype

```
FClothingSystemEditorModule::FClothingSystemEditorModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014281)

<a id="sym-1014295"></a>

## FClothingSystemEditorModule::StartupModule

Source/Editor/ClothingSystemEditor/Public/ClothingSystemEditorModule.h, строка 18 · prototype

```
void FClothingSystemEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014282)

<a id="sym-1014296"></a>

## FClothingSystemEditorModule::ShutdownModule

Source/Editor/ClothingSystemEditor/Public/ClothingSystemEditorModule.h, строка 19 · prototype

```
void FClothingSystemEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014283)

<a id="sym-1014297"></a>

## FClothingSystemEditorModule::GetFactory

Source/Editor/ClothingSystemEditor/Public/ClothingSystemEditorModule.h, строка 21 · prototype

```
UClothingAssetFactoryBase * FClothingSystemEditorModule::GetFactory()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014284)

<a id="sym-1014298"></a>

## IMPLEMENT_MODULE

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FClothingSystemEditorInterfaceModule,ClothingSystemEditorInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1014299"></a>

## FClothingSystemEditorInterfaceModule::FClothingSystemEditorInterfaceModule

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 31 · function

```
FClothingSystemEditorInterfaceModule::FClothingSystemEditorInterfaceModule()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-1014300"></a>

## FClothingSystemEditorInterfaceModule::StartupModule

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 36 · function

```
void FClothingSystemEditorInterfaceModule::StartupModule()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-1014301"></a>

## FClothingSystemEditorInterfaceModule::ShutdownModule

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 41 · function

```
void FClothingSystemEditorInterfaceModule::ShutdownModule()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1014302"></a>

## FClothingSystemEditorInterfaceModule::GetClothingAssetFactory

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 46 · function

```
UClothingAssetFactoryBase * FClothingSystemEditorInterfaceModule::GetClothingAssetFactory()
```

AST · строки 46–65

```
48 Объявляет — TArray<IClothingAssetFactoryProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IClothingAssetFactoryProvider>(IClothingAssetFactoryProvider::FeatureName);
50 Объявляет — UClothingAssetFactoryBase* ClothingAssetFactory = nullptr;
51 Перебор — for (IClothingAssetFactoryProvider* const Provider : Providers)
53   Если (Provider)
55     Если (UClothingAssetFactoryBase* const Factory = Provider->GetFactory())
57       Если (Factory->GetClass()->GetName() == UE::Private::CVarDefaultClothingAssetFactoryClass.GetValueOnAnyThread())
59         Записывает в ClothingAssetFactory значение Factory
64 Возвращает ClothingAssetFactory
```

<a id="sym-1014303"></a>

## FClothingSystemEditorInterfaceModule::GetClothingAssetFactories

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 67 · function

```
TArray<UClothingAssetFactoryBase * > FClothingSystemEditorInterfaceModule::GetClothingAssetFactories()
```

AST · строки 67–83

```
69 Объявляет — const TArray<IClothingAssetFactoryProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IClothingAssetFactoryProvider>(IClothingAssetFactoryProvider::FeatureName);
71 Объявляет — TArray<UClothingAssetFactoryBase*> ClothingAssetFactories;
72 Перебор — for (IClothingAssetFactoryProvider* const Provider : Providers)
74   Если (Provider)
76     Если (UClothingAssetFactoryBase* const Factory = Provider->GetFactory())
78       Вызывает ClothingAssetFactories.Emplace(Factory)
82 Возвращает ClothingAssetFactories
```

<a id="sym-1014304"></a>

## FClothingSystemEditorInterfaceModule::GetSimulationEditorExtender

Source/Editor/ClothingSystemEditorInterface/Private/ClothingSystemEditorInterfaceModule.cpp, строка 85 · function

```
ISimulationEditorExtender * FClothingSystemEditorInterfaceModule::GetSimulationEditorExtender(FName InSimulationClassName)
```

AST · строки 85–100

```
87 Объявляет — TArray<ISimulationEditorExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISimulationEditorExtender>(ExtenderFeatureName);
89 Перебор — for(ISimulationEditorExtender* Extender : Extenders)
91   Объявляет — UClass* SupportedClass = Extender->GetSupportedSimulationFactoryClass();
93   Если (SupportedClass && SupportedClass->GetFName() == InSimulationClassName)
95     Возвращает Extender
99 Возвращает nullptr
```

<a id="sym-1014305"></a>

## ISimulationEditorExtender::DebugDrawSimulation

Source/Editor/ClothingSystemEditorInterface/Private/SimulationEditorExtender.cpp, строка 6 · function

```
void ISimulationEditorExtender::DebugDrawSimulation(const IClothingSimulationInterface * InSimulation,USkeletalMeshComponent * InOwnerComponent,FPrimitiveDrawInterface * PDI)
```

AST с фрагментами · строки 6–14

```
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ensureMsgf(InSimulation && InSimulation->DynamicCastToIClothingSimulation(), TEXT("DebugDrawSimulation(const IClothingSimulationInterface*, ...) must be implemented from 5.7, as the function will become pure virtual.")))
11 Вызывает DebugDrawSimulation(InSimulation->DynamicCastToIClothingSimulation(), InOwnerComponent, PDI)
13 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1014306"></a>

## ISimulationEditorExtender::DebugDrawSimulationTexts

Source/Editor/ClothingSystemEditorInterface/Private/SimulationEditorExtender.cpp, строка 16 · function

```
void ISimulationEditorExtender::DebugDrawSimulationTexts(const IClothingSimulationInterface * InSimulation,USkeletalMeshComponent * InOwnerComponent,FCanvas * Canvas,const FSceneView * SceneView)
```

AST с фрагментами · строки 16–24

```
18 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ensureMsgf(InSimulation && InSimulation->DynamicCastToIClothingSimulation(), TEXT("DebugDrawSimulationTexts(const IClothingSimulationInterface*, ...) must be implemented from 5.7, as the function will become pure virtual.")))
21 Вызывает DebugDrawSimulationTexts(InSimulation->DynamicCastToIClothingSimulation(), InOwnerComponent, Canvas, SceneView)
23 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1014307"></a>

## UClothingAssetFactoryBase::GetSupportedSourceAssetType

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 41 · prototype

```
const UClass * UClothingAssetFactoryBase::GetSupportedSourceAssetType() const
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014308"></a>

## UClothingAssetFactoryBase::CreateFromSkeletalMesh

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 50 · prototype

```
UClothingAssetBase * UClothingAssetFactoryBase::CreateFromSkeletalMesh(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014309"></a>

## UClothingAssetFactoryBase::CreateFromSourceAsset

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 58 · prototype

```
TArray<UClothingAssetBase * > UClothingAssetFactoryBase::CreateFromSourceAsset(USkeletalMesh * TargetMesh,const UObject * SourceAsset) const
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014310"></a>

## UClothingAssetFactoryBase::ImportLodToClothing

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 67 · prototype

```
UClothingAssetBase * UClothingAssetFactoryBase::ImportLodToClothing(USkeletalMesh * TargetMesh,FSkeletalMeshClothBuildParams & Params)
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1014311"></a>

## UClothingAssetFactoryBase::Import

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 72 · function

```
UClothingAssetBase * UClothingAssetFactoryBase::Import(const FString & Filename,USkeletalMesh * TargetMesh,FName InName=NAME_None)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–75

```
74 Возвращает nullptr
```

<a id="sym-1014312"></a>

## UClothingAssetFactoryBase::Reimport

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 78 · function

```
UClothingAssetBase * UClothingAssetFactoryBase::Reimport(const FString & Filename,USkeletalMesh * TargetMesh,UClothingAssetBase * OriginalAsset)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–81

```
80 Возвращает nullptr
```

<a id="sym-1014313"></a>

## UClothingAssetFactoryBase::CreateFromExistingCloth

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 84 · function

```
UClothingAssetBase * UClothingAssetFactoryBase::CreateFromExistingCloth(USkeletalMesh *,USkeletalMesh *,UClothingAssetBase *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–87

```
86 Возвращает nullptr
```

<a id="sym-1014314"></a>

## UClothingAssetFactoryBase::CanImport

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 90 · function

```
bool UClothingAssetFactoryBase::CanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1014315"></a>

## UClothingAssetFactoryBase::CreateFromApexAsset

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 96 · function

```
UClothingAssetBase * UClothingAssetFactoryBase::CreateFromApexAsset(nvidia::apex::ClothingAsset * InApexAsset,USkeletalMesh * TargetMesh,FName InName=NAME_None)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 96–99

```
98 Возвращает nullptr
```

<a id="sym-1014316"></a>

## IClothingAssetFactoryProvider::GetFactory

Source/Editor/ClothingSystemEditorInterface/Public/ClothingAssetFactoryInterface.h, строка 111 · prototype

```
UClothingAssetFactoryBase * IClothingAssetFactoryProvider::GetFactory()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1014317"></a>

## FClothingSystemEditorInterfaceModule::FClothingSystemEditorInterfaceModule

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 20 · prototype

```
UE_API FClothingSystemEditorInterfaceModule::FClothingSystemEditorInterfaceModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014299)

<a id="sym-1014318"></a>

## FClothingSystemEditorInterfaceModule::StartupModule

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 22 · prototype

```
UE_API void FClothingSystemEditorInterfaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014300)

<a id="sym-1014319"></a>

## FClothingSystemEditorInterfaceModule::ShutdownModule

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 23 · prototype

```
UE_API void FClothingSystemEditorInterfaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014301)

<a id="sym-1014320"></a>

## FClothingSystemEditorInterfaceModule::GetClothingAssetFactory

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 25 · prototype

```
UE_API UClothingAssetFactoryBase * FClothingSystemEditorInterfaceModule::GetClothingAssetFactory()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014302)

<a id="sym-1014321"></a>

## FClothingSystemEditorInterfaceModule::GetClothingAssetFactories

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 26 · prototype

```
UE_API TArray<UClothingAssetFactoryBase * > FClothingSystemEditorInterfaceModule::GetClothingAssetFactories()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014303)

<a id="sym-1014322"></a>

## FClothingSystemEditorInterfaceModule::GetSimulationEditorExtender

Source/Editor/ClothingSystemEditorInterface/Public/ClothingSystemEditorInterfaceModule.h, строка 27 · prototype

```
UE_API ISimulationEditorExtender * FClothingSystemEditorInterfaceModule::GetSimulationEditorExtender(FName InSimulationFactoryClassName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014304)

<a id="sym-1014323"></a>

## ISimulationEditorExtender::~ISimulationEditorExtender

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 34 · prototype

```
ISimulationEditorExtender::~ISimulationEditorExtender()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1014324"></a>

## ISimulationEditorExtender::GetSupportedSimulationFactoryClass

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 40 · prototype

```
UClass * ISimulationEditorExtender::GetSupportedSimulationFactoryClass()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1014325"></a>

## ISimulationEditorExtender::ExtendViewportShowMenu

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 47 · prototype

```
void ISimulationEditorExtender::ExtendViewportShowMenu(FMenuBuilder & InMenuBuilder,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1014326"></a>

## ISimulationEditorExtender::DebugDrawSimulation

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 56 · prototype

```
UE_API void ISimulationEditorExtender::DebugDrawSimulation(const IClothingSimulationInterface * InSimulation,USkeletalMeshComponent * InOwnerComponent,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014305)

Комментарий исходника

```
Called from the editor when clothing is active to process any active debug drawing, recommended to use the
show menu extension for controlling what data to draw
@param InSimulation - The running clothing simulation
@param InOwnerComponent - The component that owns the running clothing simulation
@param PDI - The drawing interface to use
```

<a id="sym-1014327"></a>

## ISimulationEditorExtender::DebugDrawSimulation

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 59 · function

```
void ISimulationEditorExtender::DebugDrawSimulation(const class IClothingSimulation * InSimulation,USkeletalMeshComponent * InOwnerComponent,FPrimitiveDrawInterface * PDI)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1014328"></a>

## ISimulationEditorExtender::DebugDrawSimulationTexts

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 69 · prototype

```
UE_API void ISimulationEditorExtender::DebugDrawSimulationTexts(const IClothingSimulationInterface * InSimulation,USkeletalMeshComponent * InOwnerComponent,FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014306)

Комментарий исходника

```
Called from the editor when clothing is active to process any active debug drawing of any text strings
Recommended to use the show menu extension for controlling what data to draw
@param InSimulation - The running clothing simulation
@param InOwnerComponent - The component that owns the running clothing simulation
@param Canvas - The canvas to use for drawing the text
@param SceneView - The view on which to project the text
```

<a id="sym-1014329"></a>

## ISimulationEditorExtender::DebugDrawSimulationTexts

Source/Editor/ClothingSystemEditorInterface/Public/SimulationEditorExtender.h, строка 72 · function

```
void ISimulationEditorExtender::DebugDrawSimulationTexts(const class IClothingSimulation * InSimulation,USkeletalMeshComponent * InOwnerComponent,FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1014330"></a>

## __anon5b5d74a60111::FMaterialIteratorWithLambda::FMaterialIteratorWithLambda

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 33 · function

```
__anon5b5d74a60111::FMaterialIteratorWithLambda::FMaterialIteratorWithLambda(const LambdaFunctionType & InLambda)
```

AST · строки 33–36

```
34 Инициализирует — : Lambda(InLambda)
35 Пустое тело функции.
```

<a id="sym-1014331"></a>

## __anon5b5d74a60111::FMaterialIteratorWithLambda::ProcessValue

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 38 · function

```
void __anon5b5d74a60111::FMaterialIteratorWithLambda::ProcessValue(const FString & InMaterialName,const UMaterialInterface * InMaterial,const FText & InDisplayName)
```

Передаёт управление Lambda с аргументами InMaterialName, InMaterial, InDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Lambda(InMaterialName, InMaterial, InDisplayName)
```

<a id="sym-1014332"></a>

## __anon5b5d74a60111::NameFromMaterial

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 44 · function

```
FName __anon5b5d74a60111::NameFromMaterial(const FString & MaterialName)
```

AST · строки 44–47

```
46 Возвращает *(FString(TEXT("BufferVisualizationMenu")) + MaterialName)
```

<a id="sym-1014333"></a>

## FBufferVisualizationMenuCommands::FBufferVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 55 · function

```
FBufferVisualizationMenuCommands::FBufferVisualizationMenuCommands()
```

AST · строки 55–65

```
56 Инициализирует — : TCommands<FBufferVisualizationMenuCommands> ( TEXT("VisualizationMenu"), // Context name for fast lookup NSLOCTEXT("Contexts", "VisualizationMenu", "Render Buffer Visualization"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set ), CommandMap()
64 Пустое тело функции.
```

<a id="sym-1014334"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 67 · function

```
UE_DEFINE_TCOMMANDS(class FBufferVisualizationMenuCommands)
```

Границы Ctags · строки 67–75

```
71 Вызывает CommandMap.Empty()
73 Вызывает CreateOverviewCommand()
74 Вызывает CreateVisualizationCommands()
```

<a id="sym-1014335"></a>

## FBufferVisualizationMenuCommands::CreateOverviewCommand

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 77 · function

```
void FBufferVisualizationMenuCommands::CreateOverviewCommand()
```

AST · строки 77–87

```
79 Объявляет — const FName& CommandName = OVERVIEW_COMMAND_NAME;
81 Объявляет — FBufferVisualizationRecord& OverviewRecord = CommandMap.Add(CommandName, FBufferVisualizationRecord());
82 Записывает в OverviewRecord.Name значение NAME_None
83 Объявляет — const FText MaterialDisplayDefaultName = FBufferVisualizationData::GetMaterialDefaultDisplayName();
84 Записывает в OverviewRecord.Command значение FUICommandInfoDecl(this->AsShared(), CommandName, MaterialDisplayDefaultName, MaterialDisplayDefaultName) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord())
```

<a id="sym-1014336"></a>

## FBufferVisualizationMenuCommands::CreateVisualizationCommands

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 89 · function

```
void FBufferVisualizationMenuCommands::CreateVisualizationCommands()
```

AST · строки 89–103

```
91 Объявляет — FMaterialIteratorWithLambda Iterator([this](const FString& InMaterialName, const UMaterialInterface* InMaterial, const FText& InDisplayName) { const FName CommandName = NameFromMaterial(InMaterialName); FBufferVisualizationRecord& Record = CommandMap.Add(CommandName, FBufferVisualizationRecord()); Record.Name = *InMaterialName; Record.Command = FUICommandInfoDecl(this->AsShared(), CommandName, InDisplayName, InDisplayName) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord()); });
102 Вызывает GetBufferVisualizationData().IterateOverAvailableMaterials(Iterator)
```

<a id="sym-1014337"></a>

## FBufferVisualizationMenuCommands::CreateVisualizationCommands::__anon5b5d74a60302

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 92 · function

```
FBufferVisualizationMenuCommands::CreateVisualizationCommands::__anon5b5d74a60302(const FString& InMaterialName, const UMaterialInterface* InMaterial, const FText& InDisplayName)
```

Лямбда AST · строки 92–100

```
91 Захват лямбды — [this]
93 Объявляет — const FName CommandName = NameFromMaterial(InMaterialName);
95 Объявляет — FBufferVisualizationRecord& Record = CommandMap.Add(CommandName, FBufferVisualizationRecord());
96 Записывает в Record.Name значение *InMaterialName
97 Записывает в Record.Command значение FUICommandInfoDecl(this->AsShared(), CommandName, InDisplayName, InDisplayName) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord())
```

<a id="sym-1014338"></a>

## FBufferVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 105 · function

```
void FBufferVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 105–116

```
107 Объявляет — const FBufferVisualizationMenuCommands& Commands = FBufferVisualizationMenuCommands::Get();
109 Вызывает Menu.BeginSection("LevelViewportBufferVisualizationMode", LOCTEXT( "BufferVisualizationHeader", "Buffer Visualization Mode" ) )
111 Вызывает Commands.AddOverviewCommandToMenu(Menu)
112 Вызывает Menu.AddMenuSeparator()
113 Вызывает Commands.AddVisualizationCommandsToMenu(Menu)
115 Вызывает Menu.EndSection()
```

<a id="sym-1014339"></a>

## FBufferVisualizationMenuCommands::AddOverviewCommandToMenu

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 118 · function

```
void FBufferVisualizationMenuCommands::AddOverviewCommandToMenu(FMenuBuilder & Menu) const
```

AST · строки 118–123

```
120 Вызывает check(CommandMap.Num() > 0)
122 Вызывает Menu.AddMenuEntry(OverviewCommand().Command, NAME_None, FBufferVisualizationData::GetMaterialDefaultDisplayName())
```

<a id="sym-1014340"></a>

## FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 125 · function

```
void FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu(FMenuBuilder & Menu) const
```

AST · строки 125–143

```
127 Вызывает check(CommandMap.Num() > 0)
129 Объявляет — const TBufferVisualizationModeCommandMap& Commands = CommandMap;
131 Объявляет — FMaterialIteratorWithLambda Iterator([&Menu, &Commands](const FString& InMaterialName, const UMaterialInterface* InMaterial, const FText& InDisplayName) { const FName CommandName = NameFromMaterial(InMaterialName); const FBufferVisualizationRecord* Record = Commands.Find(CommandName); if (ensureMsgf(Record != NULL, TEXT("Buffer visualization commands don't contain entry [%s]"), *CommandName.ToString())) { Menu.AddMenuEntry(Record->Command, NAME_None, InDisplayName); } });
142 Вызывает GetBufferVisualizationData().IterateOverAvailableMaterials(Iterator)
```

<a id="sym-1014341"></a>

## FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu::__anon5b5d74a60402

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 132 · function

```
FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu::__anon5b5d74a60402(const FString& InMaterialName, const UMaterialInterface* InMaterial, const FText& InDisplayName)
```

Лямбда AST · строки 132–140

```
131 Захват лямбды — [&Menu, &Commands]
133 Объявляет — const FName CommandName = NameFromMaterial(InMaterialName);
135 Объявляет — const FBufferVisualizationRecord* Record = Commands.Find(CommandName);
136 Если (ensureMsgf(Record != NULL, TEXT("Buffer visualization commands don't contain entry [%s]"), *CommandName.ToString()))
138   Вызывает Menu.AddMenuEntry(Record->Command, NAME_None, InDisplayName)
```

<a id="sym-1014342"></a>

## FBufferVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 145 · function

```
FBufferVisualizationMenuCommands::TCommandConstIterator FBufferVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014343"></a>

## FBufferVisualizationMenuCommands::OverviewCommand

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 150 · function

```
const FBufferVisualizationMenuCommands::FBufferVisualizationRecord & FBufferVisualizationMenuCommands::OverviewCommand() const
```

Границы Ctags · строки 150–155

```
152 Вызывает check(CommandMap.Num() > 0)
154 Возвращает CommandMap.FindChecked(OVERVIEW_COMMAND_NAME)
```

<a id="sym-1014344"></a>

## FBufferVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 157 · function

```
void FBufferVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает BuildCommandMap()
```

<a id="sym-1014345"></a>

## FBufferVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 162 · function

```
void FBufferVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 162–174

```
165 Цикл — for (FBufferVisualizationMenuCommands::TCommandConstIterator It = FBufferVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
167   Объявляет — const FBufferVisualizationMenuCommands::FBufferVisualizationRecord& Record = It.Value();
168   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FBufferVisualizationMenuCommands::ChangeBufferVisualizationMode, Client.ToWeakPtr(), Record.Name ), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FBufferVisualizationMenuCommands::IsBufferVisualizationModeSelected, Client.ToWeakPtr(), Record.Name ) )
```

<a id="sym-1014346"></a>

## FBufferVisualizationMenuCommands::ChangeBufferVisualizationMode

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 176 · function

```
void FBufferVisualizationMenuCommands::ChangeBufferVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 176–182

```
178 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
180   Вызывает Client->ChangeBufferVisualizationMode(InName)
```

<a id="sym-1014347"></a>

## FBufferVisualizationMenuCommands::IsBufferVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/BufferVisualizationMenuCommands.cpp, строка 184 · function

```
bool FBufferVisualizationMenuCommands::IsBufferVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 184–192

```
186 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
188   Возвращает Client->IsBufferVisualizationModeSelected(InName)
191 Возвращает false
```

<a id="sym-1014348"></a>

## IMPLEMENT_MODULE

Source/Editor/CommonMenuExtensions/Private/CommonMenuExtensionsModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FCommonMenuExtensionsModule,CommonMenuExtensions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1014349"></a>

## FCommonMenuExtensionsModule::StartupModule

Source/Editor/CommonMenuExtensions/Private/CommonMenuExtensionsModule.cpp, строка 18 · function

```
void FCommonMenuExtensionsModule::StartupModule()
```

AST · строки 18–30

```
20 Вызывает FBufferVisualizationMenuCommands::Register()
21 Вызывает FNaniteVisualizationMenuCommands::Register()
22 Вызывает FRayTracingDebugVisualizationMenuCommands::Register()
23 Вызывает FLumenVisualizationMenuCommands::Register()
24 Вызывает FMegaLightsVisualizationMenuCommands::Register()
25 Вызывает FSubstrateVisualizationMenuCommands::Register()
26 Вызывает FGroomVisualizationMenuCommands::Register()
27 Вызывает FVirtualShadowMapVisualizationMenuCommands::Register()
28 Вызывает FVirtualTextureVisualizationMenuCommands::Register()
29 Вызывает FShowFlagMenuCommands::Register()
```

<a id="sym-1014350"></a>

## FCommonMenuExtensionsModule::ShutdownModule

Source/Editor/CommonMenuExtensions/Private/CommonMenuExtensionsModule.cpp, строка 32 · function

```
void FCommonMenuExtensionsModule::ShutdownModule()
```

AST · строки 32–44

```
34 Вызывает FShowFlagMenuCommands::Unregister()
35 Вызывает FVirtualTextureVisualizationMenuCommands::Unregister()
36 Вызывает FVirtualShadowMapVisualizationMenuCommands::Unregister()
37 Вызывает FNaniteVisualizationMenuCommands::Unregister()
38 Вызывает FGroomVisualizationMenuCommands::Unregister()
39 Вызывает FSubstrateVisualizationMenuCommands::Unregister()
40 Вызывает FLumenVisualizationMenuCommands::Unregister()
41 Вызывает FMegaLightsVisualizationMenuCommands::Unregister()
42 Вызывает FRayTracingDebugVisualizationMenuCommands::Unregister()
43 Вызывает FBufferVisualizationMenuCommands::Unregister()
```

<a id="sym-1014351"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 24 · function

```
UE_DEFINE_TCOMMANDS(FGroomVisualizationMenuCommands)
```

Границы Ctags · строки 24–36

```
35 Пустое тело функции.
```

<a id="sym-1014352"></a>

## FGroomVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 38 · function

```
void FGroomVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 38–60

```
40 Объявляет — const FGroomVisualizationData& VisualizationData = GetGroomVisualizationData();
41 Объявляет — const FGroomVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
43 Вызывает CommandMap.Empty()
44 Цикл — for (FGroomVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
46   Объявляет — const FGroomVisualizationData::FModeRecord& Entry = It.Value();
47   Объявляет — FGroomVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FGroomVisualizationRecord());
48   Записывает в Record.Name значение Entry.ModeName
49   Записывает в Record.Mode значение Entry.Mode
50   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
```

<a id="sym-1014353"></a>

## FGroomVisualizationMenuCommands::InternalBuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 62 · function

```
void FGroomVisualizationMenuCommands::InternalBuildVisualisationSubMenu(FMenuBuilder & Menu,bool bIsGroomEditor)
```

AST · строки 62–140

```
64 Объявляет — const FGroomVisualizationMenuCommands& Commands = FGroomVisualizationMenuCommands::Get();
65 Если (Commands.IsPopulated())
69   Вызывает Menu.BeginSection("LevelViewportGroomVisualizationGeneral", LOCTEXT("GroomVisualizationGeneral", "Groom General"))
70   Если (!bIsGroomEditor)
72     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MacroGroups)
74   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Group)
75   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::LODColoration)
76   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Bounds)
77   Вызывает Menu.EndSection()
82   Вызывает Menu.BeginSection("LevelViewportGroomVisualizationAttributes", LOCTEXT("GroomVisualizationAttributes", "Groom Attributes"))
83   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Seed)
84   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::RootUV)
85   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::RootUDIM)
86   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::UV)
87   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Dimension)
88   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::RadiusVariation)
89   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Tangent)
90   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::ClumpID)
91   Вызывает Menu.EndSection()
96   Вызывает Menu.BeginSection("LevelViewportGroomVisualizationGuides", LOCTEXT("GroomVisualizationGuides", "Groom Guides"))
97   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::SimHairStrands)
98   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::RenderHairStrands)
99   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::CardGuides)
100   Вызывает Menu.EndSection()
105   Вызывает Menu.BeginSection("LevelViewportGroomVisualizationStrands", LOCTEXT("GroomVisualizationMaterial", "Groom Strands"))
106   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::ControlPoints)
107   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Color)
108   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Roughness)
109   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::AO)
110   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MaterialDepth)
111   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MaterialBaseColor)
112   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MaterialRoughness)
113   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MaterialSpecular)
114   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MaterialTangent)
115   Вызывает Menu.EndSection()
120   Вызывает Menu.BeginSection("LevelViewportGroomVisualizationAdvanced", LOCTEXT("GroomVisualizationAdvanced", "Groom Strands Advanced"))
121   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::VoxelsDensity)
123   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::ClusterAABB)
124   Если (!bIsGroomEditor)
126     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::LightBounds)
127     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::DeepOpacityMaps)
128     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MacroGroupScreenRect)
129     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::SamplePerPixel)
130     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::CoverageType)
131     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::TAAResolveType)
132     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::MeshProjection)
133     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Coverage)
134     Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Tile)
136   Вызывает Commands.AddCommandTypeToMenu(Menu, EGroomViewMode::Memory)
137   Вызывает Menu.EndSection()
```

<a id="sym-1014354"></a>

## FGroomVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 142 · function

```
void FGroomVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

Передаёт управление InternalBuildVisualisationSubMenu с аргументами Menu, false. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает InternalBuildVisualisationSubMenu(Menu, false)
```

<a id="sym-1014355"></a>

## FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 147 · function

```
void FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor(FMenuBuilder & Menu)
```

Передаёт управление InternalBuildVisualisationSubMenu с аргументами Menu, true. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает InternalBuildVisualisationSubMenu(Menu, true)
```

<a id="sym-1014356"></a>

## FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 152 · function

```
FToolMenuEntry FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem(const TWeakPtr<SEditorViewport> & Viewport)
```

Возвращает результат InternalBuildVisualizationSubMenuItem с аргументами Viewport, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает InternalBuildVisualizationSubMenuItem(Viewport, false)
```

<a id="sym-1014357"></a>

## FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 157 · function

```
FToolMenuEntry FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor(const TWeakPtr<SEditorViewport> & Viewport)
```

Возвращает результат InternalBuildVisualizationSubMenuItem с аргументами Viewport, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает InternalBuildVisualizationSubMenuItem(Viewport, true)
```

<a id="sym-1014358"></a>

## FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 162 · function

```
FToolMenuEntry FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem(const TWeakPtr<SEditorViewport> & Viewport,bool bIsGroomEditor)
```

AST · строки 162–196

```
164 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitSubMenu( "VisualizeGroomViewMode", LOCTEXT("VisualizeGroomViewModeDisplayName", "Groom"), LOCTEXT("GroomVisualizationMenu_ToolTip", "Select a mode for Groom visualization"), FNewMenuDelegate::CreateStatic( bIsGroomEditor ? &FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor : &FGroomVisualizationMenuCommands::BuildVisualisationSubMenu ), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = Viewport]() { if (TSharedPtr<SEditorViewport> Viewport = WeakViewport.Pin()) { if (const TSharedPtr<FEditorViewportClient>& Client = Viewport->GetViewportClient()) { return Client->IsViewModeEnabled(VMI_VisualizeGroom); } } return false; } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeGroomMode") );
195 Возвращает MenuEntry
```

<a id="sym-1014359"></a>

## FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem::__anon4bba34100102

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 178 · function

```
FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem::__anon4bba34100102()
```

Лямбда AST · строки 178–187

```
177 Захват лямбды — [WeakViewport = Viewport]
179 Если (TSharedPtr<SEditorViewport> Viewport = WeakViewport.Pin())
181   Если (const TSharedPtr<FEditorViewportClient>& Client = Viewport->GetViewportClient())
183     Возвращает Client->IsViewModeEnabled(VMI_VisualizeGroom)
186 Возвращает false
```

<a id="sym-1014360"></a>

## FGroomVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 198 · function

```
bool FGroomVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EGroomViewMode Mode) const
```

AST · строки 198–214

```
200 Объявляет — bool bAddedCommands = false;
202 Объявляет — const TGroomVisualizationModeCommandMap& Commands = CommandMap;
203 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
205   Объявляет — const FGroomVisualizationRecord& Record = It.Value();
206   Если (Record.Mode == Mode)
208     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
209     Записывает в bAddedCommands значение true
213 Возвращает bAddedCommands
```

<a id="sym-1014361"></a>

## FGroomVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 216 · function

```
FGroomVisualizationMenuCommands::TCommandConstIterator FGroomVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014362"></a>

## FGroomVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 221 · function

```
void FGroomVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает BuildCommandMap()
```

<a id="sym-1014363"></a>

## FGroomVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 226 · function

```
void FGroomVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 226–239

```
229 Цикл — for (FGroomVisualizationMenuCommands::TCommandConstIterator It = FGroomVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
231   Объявляет — const FGroomVisualizationMenuCommands::FGroomVisualizationRecord& Record = It.Value();
232   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FGroomVisualizationMenuCommands::ChangeGroomVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FGroomVisualizationMenuCommands::IsGroomVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014364"></a>

## FGroomVisualizationMenuCommands::ChangeGroomVisualizationMode

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 241 · function

```
void FGroomVisualizationMenuCommands::ChangeGroomVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 241–247

```
243 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
245   Вызывает Client->ChangeGroomVisualizationMode(InName)
```

<a id="sym-1014365"></a>

## FGroomVisualizationMenuCommands::IsGroomVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/GroomVisualizationMenuCommands.cpp, строка 249 · function

```
bool FGroomVisualizationMenuCommands::IsGroomVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 249–257

```
251 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
253   Возвращает Client->IsGroomVisualizationModeSelected(InName)
256 Возвращает false
```

<a id="sym-1014366"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 21 · function

```
UE_DEFINE_TCOMMANDS(FLumenVisualizationMenuCommands)
```

Границы Ctags · строки 21–33

```
32 Пустое тело функции.
```

<a id="sym-1014367"></a>

## FLumenVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 35 · function

```
void FLumenVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 35–71

```
37 Объявляет — const FLumenVisualizationData& VisualizationData = GetLumenVisualizationData();
38 Объявляет — const FLumenVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
40 Вызывает CommandMap.Empty()
41 Цикл — for (FLumenVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
43   Объявляет — const FLumenVisualizationData::FModeRecord& Entry = It.Value();
44   Объявляет — FLumenVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FLumenVisualizationRecord());
45   Записывает в Record.Name значение Entry.ModeName
46   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
55   Выбор ветви — switch (Entry.ModeType)
57     Ветка default
58     Ветка FLumenVisualizationData::FModeType::Overview
59       Записывает в Record.Type значение FLumenVisualizationType::Overview
60       Выходит из ближайшего цикла или switch — break;
62     Ветка FLumenVisualizationData::FModeType::General
63       Записывает в Record.Type значение FLumenVisualizationType::General
64       Выходит из ближайшего цикла или switch — break;
66     Ветка FLumenVisualizationData::FModeType::Performance
67       Записывает в Record.Type значение FLumenVisualizationType::Performance
68       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1014368"></a>

## FLumenVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 73 · function

```
void FLumenVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 73–99

```
75 Объявляет — const FLumenVisualizationMenuCommands& Commands = FLumenVisualizationMenuCommands::Get();
76 Если (Commands.IsPopulated())
80   Вызывает Menu.BeginSection("LevelViewportLumenVisualizationOverview", LOCTEXT("LumenVisualizationOverviewHeader", "Overview"))
81   Вызывает Commands.AddCommandTypeToMenu(Menu, FLumenVisualizationType::Overview)
82   Вызывает Menu.EndSection()
87   Вызывает Menu.BeginSection("LevelViewportLumenVisualizationGeneral", LOCTEXT("LumenVisualizationGeneralHeader", "General"))
88   Вызывает Commands.AddCommandTypeToMenu(Menu, FLumenVisualizationType::General)
89   Вызывает Menu.EndSection()
94   Вызывает Menu.BeginSection("LevelViewportLumenVisualizationPerformance", LOCTEXT("LumenVisualizationPerformanceHeader", "Performance"))
95   Вызывает Commands.AddCommandTypeToMenu(Menu, FLumenVisualizationType::Performance)
96   Вызывает Menu.EndSection()
```

<a id="sym-1014369"></a>

## FLumenVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 101 · function

```
bool FLumenVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FLumenVisualizationType Type) const
```

AST · строки 101–117

```
103 Объявляет — bool bAddedCommands = false;
105 Объявляет — const TLumenVisualizationModeCommandMap& Commands = CommandMap;
106 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
108   Объявляет — const FLumenVisualizationRecord& Record = It.Value();
109   Если (Record.Type == Type)
111     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
112     Записывает в bAddedCommands значение true
116 Возвращает bAddedCommands
```

<a id="sym-1014370"></a>

## FLumenVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 119 · function

```
FLumenVisualizationMenuCommands::TCommandConstIterator FLumenVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014371"></a>

## FLumenVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 124 · function

```
void FLumenVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает BuildCommandMap()
```

<a id="sym-1014372"></a>

## FLumenVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 129 · function

```
void FLumenVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 129–142

```
132 Цикл — for (FLumenVisualizationMenuCommands::TCommandConstIterator It = FLumenVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
134   Объявляет — const FLumenVisualizationMenuCommands::FLumenVisualizationRecord& Record = It.Value();
135   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FLumenVisualizationMenuCommands::ChangeLumenVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FLumenVisualizationMenuCommands::IsLumenVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014373"></a>

## FLumenVisualizationMenuCommands::ChangeLumenVisualizationMode

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 144 · function

```
void FLumenVisualizationMenuCommands::ChangeLumenVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 144–150

```
146 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
148   Вызывает Client->ChangeLumenVisualizationMode(InName)
```

<a id="sym-1014374"></a>

## FLumenVisualizationMenuCommands::IsLumenVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/LumenVisualizationMenuCommands.cpp, строка 152 · function

```
bool FLumenVisualizationMenuCommands::IsLumenVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 152–160

```
154 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
156   Возвращает Client->IsLumenVisualizationModeSelected(InName)
159 Возвращает false
```

<a id="sym-1014375"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 22 · function

```
UE_DEFINE_TCOMMANDS(FMegaLightsVisualizationMenuCommands)
```

Границы Ctags · строки 22–38

```
34 Цикл — for (int32 Index = 0; Index < int32(EMegaLightsVisualizationType::Count); ++Index)
36   Записывает в TypeCommandCounts[Index] значение 0
```

<a id="sym-1014376"></a>

## FMegaLightsVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 40 · function

```
void FMegaLightsVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 40–83

```
42 Объявляет — const FMegaLightsVisualizationData& VisualizationData = GetMegaLightsVisualizationData();
43 Объявляет — const FMegaLightsVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
45 Вызывает CommandMap.Empty()
46 Цикл — for (int32 Index = 0; Index < int32(EMegaLightsVisualizationType::Count); ++Index)
48   Записывает в TypeCommandCounts[Index] значение 0
51 Цикл — for (FMegaLightsVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
53   Объявляет — const FMegaLightsVisualizationData::FModeRecord& Entry = It.Value();
54   Объявляет — FMegaLightsVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FMegaLightsVisualizationRecord());
55   Записывает в Record.Name значение Entry.ModeName
56   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
65   Выбор ветви — switch (Entry.ModeType)
67     Ветка default
68     Ветка FMegaLightsVisualizationData::EModeType::Overview
69       Записывает в Record.Type значение EMegaLightsVisualizationType::Overview
70       Выходит из ближайшего цикла или switch — break;
72     Ветка FMegaLightsVisualizationData::EModeType::General
73       Записывает в Record.Type значение EMegaLightsVisualizationType::General
74       Выходит из ближайшего цикла или switch — break;
76     Ветка FMegaLightsVisualizationData::EModeType::LightComplexity
77       Записывает в Record.Type значение EMegaLightsVisualizationType::LightComplexity
78       Выходит из ближайшего цикла или switch — break;
81   Операция — ++TypeCommandCounts[int32(Record.Type)]
```

<a id="sym-1014377"></a>

## FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 85 · function

```
void FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu,TWeakPtr<SLevelViewport> WeakViewport)
```

AST · строки 85–111

```
87 Объявляет — const FMegaLightsVisualizationMenuCommands& Commands = FMegaLightsVisualizationMenuCommands::Get();
88 Если (Commands.IsPopulated())
92   Вызывает Menu.BeginSection("LevelViewportMegaLightsVisualizationOverview", LOCTEXT("MegaLightsVisualizationOverviewHeader", "Overview"))
93   Вызывает Commands.AddCommandTypeToMenu(Menu, EMegaLightsVisualizationType::Overview, WeakViewport)
94   Вызывает Menu.EndSection()
99   Вызывает Menu.BeginSection("LevelViewportMegaLightsVisualizationGeneral", LOCTEXT("MegaLightsVisualizationGeneralHeader", "General"))
100   Вызывает Commands.AddCommandTypeToMenu(Menu, EMegaLightsVisualizationType::General, WeakViewport)
101   Вызывает Menu.EndSection()
106   Вызывает Menu.BeginSection("LevelViewportMegaLightsVisualizationPerformance", LOCTEXT("MegaLightsVisualizationPerformanceHeader", "Performance"))
107   Вызывает Commands.AddCommandTypeToMenu(Menu, EMegaLightsVisualizationType::LightComplexity, WeakViewport)
108   Вызывает Menu.EndSection()
```

<a id="sym-1014378"></a>

## FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 113 · function

```
bool FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EMegaLightsVisualizationType Type,TWeakPtr<SLevelViewport> WeakViewport) const
```

AST · строки 113–176

```
115 Объявляет — bool bAddedCommands = false;
117 Если (TypeCommandCounts[int32(Type)] > 0)
119   Если (Type == EMegaLightsVisualizationType::LightComplexity)
121     Объявляет — FName SubMenuName = "LightComplexity";
122     Объявляет — FText SubMenuLabel = LOCTEXT("MegaLightsLightComplexitySubMenuLabel", "Light Complexity");
123     Объявляет — FText SubMenuTooltip = LOCTEXT("MegaLightsLightComplexitySubMenuToolTip", "Light complexity visualization.");
125     Вызывает Menu.AddSubMenu( SubMenuLabel, SubMenuTooltip, FNewMenuDelegate::CreateLambda([this, Type, SubMenuLabel](FMenuBuilder& SubMenu) { SubMenu.BeginSection(NAME_None, SubMenuLabel); for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It) { const FMegaLightsVisualizationRecord& Record = It.Value(); if (Record.Type == Type) { SubMenu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel()); } } SubMenu.EndSection(); }), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakViewport, SubMenuName]() { const TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin(); if (!Viewport.IsValid()) { return false; } const FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeMegaLights) && ViewportClient.CurrentMegaLightsVisualizationMode.ToString().StartsWith(SubMenuName.ToString()); })), NAME_None, EUserInterfaceActionType::RadioButton)
160   Иначе
162     Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
164       Объявляет — const FMegaLightsVisualizationRecord& Record = It.Value();
165       Если (Record.Type == Type)
167         Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
172   Записывает в bAddedCommands значение true
175 Возвращает bAddedCommands
```

<a id="sym-1014379"></a>

## FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu::__anona85ab4910102

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 129 · function

```
FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu::__anona85ab4910102(FMenuBuilder& SubMenu)
```

Лямбда AST · строки 129–142

```
128 Захват лямбды — [this, Type, SubMenuLabel]
130 Вызывает SubMenu.BeginSection(NAME_None, SubMenuLabel)
132 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
134   Объявляет — const FMegaLightsVisualizationRecord& Record = It.Value();
135   Если (Record.Type == Type)
137     Вызывает SubMenu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
141 Вызывает SubMenu.EndSection()
```

<a id="sym-1014380"></a>

## FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu::__anona85ab4910202

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 147 · function

```
FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu::__anona85ab4910202()
```

Лямбда AST · строки 147–156

```
146 Захват лямбды — [WeakViewport, SubMenuName]
148 Объявляет — const TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin();
149 Если (!Viewport.IsValid())
151   Возвращает false
153 Объявляет — const FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
154 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeMegaLights) && ViewportClient.CurrentMegaLightsVisualizationMode.ToString().StartsWith(SubMenuName.ToString())
```

<a id="sym-1014381"></a>

## FMegaLightsVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 178 · function

```
FMegaLightsVisualizationMenuCommands::TCommandConstIterator FMegaLightsVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014382"></a>

## FMegaLightsVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 183 · function

```
void FMegaLightsVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает BuildCommandMap()
```

<a id="sym-1014383"></a>

## FMegaLightsVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 188 · function

```
void FMegaLightsVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 188–201

```
191 Цикл — for (FMegaLightsVisualizationMenuCommands::TCommandConstIterator It = FMegaLightsVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
193   Объявляет — const FMegaLightsVisualizationMenuCommands::FMegaLightsVisualizationRecord& Record = It.Value();
194   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FMegaLightsVisualizationMenuCommands::ChangeMegaLightsVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FMegaLightsVisualizationMenuCommands::IsMegaLightsVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014384"></a>

## FMegaLightsVisualizationMenuCommands::ChangeMegaLightsVisualizationMode

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 203 · function

```
void FMegaLightsVisualizationMenuCommands::ChangeMegaLightsVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 203–209

```
205 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
207   Вызывает Client->ChangeMegaLightsVisualizationMode(InName)
```

<a id="sym-1014385"></a>

## FMegaLightsVisualizationMenuCommands::IsMegaLightsVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/MegaLightsVisualizationMenuCommands.cpp, строка 211 · function

```
bool FMegaLightsVisualizationMenuCommands::IsMegaLightsVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 211–219

```
213 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
215   Возвращает Client->IsMegaLightsVisualizationModeSelected(InName)
218 Возвращает false
```

<a id="sym-1014386"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 29 · function

```
UE_DEFINE_TCOMMANDS(FNaniteVisualizationMenuCommands)
```

Границы Ctags · строки 29–41

```
40 Пустое тело функции.
```

<a id="sym-1014387"></a>

## FNaniteVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 43 · function

```
void FNaniteVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 43–79

```
45 Объявляет — const FNaniteVisualizationData& VisualizationData = GetNaniteVisualizationData();
46 Объявляет — const FNaniteVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
48 Вызывает CommandMap.Empty()
49 Цикл — for (FNaniteVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
51   Объявляет — const FNaniteVisualizationData::FModeRecord& Entry = It.Value();
52   Объявляет — FNaniteVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FNaniteVisualizationRecord());
53   Записывает в Record.Name значение Entry.ModeName
54   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
63   Выбор ветви — switch (Entry.ModeType)
65     Ветка default
66     Ветка FNaniteVisualizationData::FModeType::Overview
67       Записывает в Record.Type значение FNaniteVisualizationType::Overview
68       Выходит из ближайшего цикла или switch — break;
70     Ветка FNaniteVisualizationData::FModeType::Standard
71       Записывает в Record.Type значение FNaniteVisualizationType::Standard
72       Выходит из ближайшего цикла или switch — break;
74     Ветка FNaniteVisualizationData::FModeType::Advanced
75       Записывает в Record.Type значение FNaniteVisualizationType::Advanced
76       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1014388"></a>

## FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 81 · function

```
void FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 81–110

```
83 Объявляет — const bool bShowAdvanced = GNaniteVisualizeAdvanced != 0;
85 Объявляет — const FNaniteVisualizationMenuCommands& Commands = FNaniteVisualizationMenuCommands::Get();
86 Если (Commands.IsPopulated())
88   Вызывает Menu.BeginSection("LevelViewportNaniteVisualizationMode", LOCTEXT("NaniteVisualizationHeader", "Nanite Visualization Mode"))
90   Если (Commands.AddCommandTypeToMenu(Menu, FNaniteVisualizationType::Overview))
92     Вызывает Menu.AddMenuSeparator()
95   Если (Commands.AddCommandTypeToMenu(Menu, FNaniteVisualizationType::Standard))
97     Если (bShowAdvanced)
99       Вызывает Menu.AddMenuSeparator()
103   Если (bShowAdvanced)
105     Вызывает Commands.AddCommandTypeToMenu(Menu, FNaniteVisualizationType::Advanced)
108   Вызывает Menu.EndSection()
```

<a id="sym-1014389"></a>

## FNaniteVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 112 · function

```
bool FNaniteVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FNaniteVisualizationType Type) const
```

AST · строки 112–128

```
114 Объявляет — bool bAddedCommands = false;
116 Объявляет — const TNaniteVisualizationModeCommandMap& Commands = CommandMap;
117 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
119   Объявляет — const FNaniteVisualizationRecord& Record = It.Value();
120   Если (Record.Type == Type)
122     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
123     Записывает в bAddedCommands значение true
127 Возвращает bAddedCommands
```

<a id="sym-1014390"></a>

## FNaniteVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 130 · function

```
FNaniteVisualizationMenuCommands::TCommandConstIterator FNaniteVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014391"></a>

## FNaniteVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 135 · function

```
void FNaniteVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает BuildCommandMap()
```

<a id="sym-1014392"></a>

## FNaniteVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 140 · function

```
void FNaniteVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 140–153

```
143 Цикл — for (FNaniteVisualizationMenuCommands::TCommandConstIterator It = FNaniteVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
145   Объявляет — const FNaniteVisualizationMenuCommands::FNaniteVisualizationRecord& Record = It.Value();
146   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FNaniteVisualizationMenuCommands::ChangeNaniteVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FNaniteVisualizationMenuCommands::IsNaniteVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014393"></a>

## FNaniteVisualizationMenuCommands::ChangeNaniteVisualizationMode

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 155 · function

```
void FNaniteVisualizationMenuCommands::ChangeNaniteVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 155–161

```
157 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
159   Вызывает Client->ChangeNaniteVisualizationMode(InName)
```

<a id="sym-1014394"></a>

## FNaniteVisualizationMenuCommands::IsNaniteVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/NaniteVisualizationMenuCommands.cpp, строка 163 · function

```
bool FNaniteVisualizationMenuCommands::IsNaniteVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 163–171

```
165 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
167   Возвращает Client->IsNaniteVisualizationModeSelected(InName)
170 Возвращает false
```

<a id="sym-1014395"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 31 · function

```
UE_DEFINE_TCOMMANDS(FRayTracingDebugVisualizationMenuCommands)
```

Границы Ctags · строки 31–43

```
42 Пустое тело функции.
```

<a id="sym-1014396"></a>

## FRayTracingDebugVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 45 · function

```
void FRayTracingDebugVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 45–100

```
47 Объявляет — const FRayTracingVisualizationData& VisualizationData = GetRayTracingVisualizationData();
48 Объявляет — const FRayTracingVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
50 Вызывает CommandMap.Empty()
51 Цикл — for (FRayTracingVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
53   Объявляет — const FRayTracingVisualizationData::FModeRecord& Entry = It.Value();
55   Если (Entry.bHiddenInEditor)
57     Переходит к следующей итерации — continue;
60   Объявляет — FVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FVisualizationRecord());
61   Записывает в Record.Name значение Entry.ModeName
62   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
71   Выбор ветви — switch (Entry.ModeType)
73     Ветка FRayTracingVisualizationData::FModeType::Overview
74       Записывает в Record.Type значение FVisualizationType::Overview
75       Выходит из ближайшего цикла или switch — break;
77     Ветка default
78     Ветка FRayTracingVisualizationData::FModeType::Standard
79       Записывает в Record.Type значение FVisualizationType::Standard
80       Выходит из ближайшего цикла или switch — break;
82     Ветка FRayTracingVisualizationData::FModeType::Performance
83       Записывает в Record.Type значение FVisualizationType::Performance
84       Выходит из ближайшего цикла или switch — break;
86     Ветка FRayTracingVisualizationData::FModeType::Timing
87       Записывает в Record.Type значение FVisualizationType::Timing
88       Выходит из ближайшего цикла или switch — break;
90     Ветка FRayTracingVisualizationData::FModeType::Other
91       Записывает в Record.Type значение FVisualizationType::Other
92       Выходит из ближайшего цикла или switch — break;
96 Вызывает UI_COMMAND(ShowNearFieldCommand, "Near Field", "Visualizations will show the near field layer of the ray tracing scene (disables r.RayTracing.Visualize.FarField).", EUserInterfaceActionType::RadioButton, FInputChord())
97 Вызывает UI_COMMAND(ShowFarFieldCommand, "Far Field", "Visualizations will show the far field layer of the ray tracing scene (enables r.RayTracing.Visualize.FarField).", EUserInterfaceActionType::RadioButton, FInputChord())
99 Вызывает UI_COMMAND(ShowOpaqueOnlyCommand, "Opaque Only", "Whether to only show opaque instances in ray tracing debug visualizations (r.RayTracing.Visualize.OpaqueOnly).", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1014397"></a>

## FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 102 · function

```
void FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu(UToolMenu * InMenu)
```

AST · строки 102–151

```
104 Если (!InMenu)
106   Завершает вызов без значения
109 Объявляет — const FRayTracingDebugVisualizationMenuCommands& Commands = FRayTracingDebugVisualizationMenuCommands::Get();
110 Если (!Commands.IsPopulated())
112   Завершает вызов без значения
116 Объявляет — FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None);
117 Вызывает Commands.AddCommandTypeToSection(UnnamedSection, FVisualizationType::Overview)
121 Объявляет — FToolMenuSection& GeneralSection = InMenu->AddSection( "LevelViewportRayTracingVisualizationGeneral", LOCTEXT("RayTracingVisualizationGeneral", "General") );
124 Вызывает Commands.AddCommandTypeToSection(GeneralSection, FVisualizationType::Standard)
128 Объявляет — FToolMenuSection& PerformanceSection = InMenu->AddSection( "LevelViewportRayTracingVisualizationPerformance", LOCTEXT("RayTracingVisualizationPerformance", "Performance") );
132 Вызывает Commands.AddCommandTypeToSection(PerformanceSection, FVisualizationType::Performance)
135 Объявляет — const bool bShowTiming = GRayTracingVisualizeTiming != 0;
136 Если (bShowTiming)
138   Объявляет — FToolMenuSection& TimingSection = InMenu->AddSection("LevelViewportRayTracingVisualizationTiming", LOCTEXT("RayTracingVisualizationTiming", "Timing"));
139   Вызывает Commands.AddCommandTypeToSection(TimingSection, FVisualizationType::Timing)
142 Объявляет — const bool bShowOther = GRayTracingVisualizeOther != 0;
143 Если (bShowOther)
145   Объявляет — FToolMenuSection& OtherSection = InMenu->AddSection("LevelViewportRayTracingVisualizationOther", LOCTEXT("RayTracingVisualizationOther", "Other"));
146   Вызывает Commands.AddCommandTypeToSection(OtherSection, FVisualizationType::Other)
149 Вызывает Commands.AddLayersSection(*InMenu)
150 Вызывает Commands.AddOptionsSection(*InMenu)
```

<a id="sym-1014398"></a>

## FRayTracingDebugVisualizationMenuCommands::AddCommandTypeToSection

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 153 · function

```
bool FRayTracingDebugVisualizationMenuCommands::AddCommandTypeToSection(FToolMenuSection & InSection,const FVisualizationType Type) const
```

AST · строки 153–168

```
155 Объявляет — bool bAddedCommands = false;
157 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
159   Объявляет — const FVisualizationRecord& Record = It.Value();
160   Если (Record.Type == Type)
162     Вызывает InSection.AddMenuEntry(Record.Command, Record.Command->GetLabel())
163     Записывает в bAddedCommands значение true
167 Возвращает bAddedCommands
```

<a id="sym-1014399"></a>

## FRayTracingDebugVisualizationMenuCommands::AddLayersSection

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 170 · function

```
bool FRayTracingDebugVisualizationMenuCommands::AddLayersSection(UToolMenu & InMenu) const
```

AST · строки 170–177

```
172 Объявляет — FToolMenuSection& Section = InMenu.AddSection("LevelViewportRayTracingVisualizationLayers", LOCTEXT("RayTracingVisualizationLayers", "Layers"));
173 Вызывает Section.AddMenuEntry(ShowNearFieldCommand)
174 Вызывает Section.AddMenuEntry(ShowFarFieldCommand)
176 Возвращает true
```

<a id="sym-1014400"></a>

## FRayTracingDebugVisualizationMenuCommands::AddOptionsSection

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 179 · function

```
bool FRayTracingDebugVisualizationMenuCommands::AddOptionsSection(UToolMenu & InMenu) const
```

AST · строки 179–185

```
181 Объявляет — FToolMenuSection& Section = InMenu.AddSection("LevelViewportRayTracingVisualizationOptions", LOCTEXT("RayTracingVisualizationOptions", "Options"));
182 Вызывает Section.AddMenuEntry(ShowOpaqueOnlyCommand)
184 Возвращает true
```

<a id="sym-1014401"></a>

## FRayTracingDebugVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 187 · function

```
FRayTracingDebugVisualizationMenuCommands::TCommandConstIterator FRayTracingDebugVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014402"></a>

## FRayTracingDebugVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 192 · function

```
void FRayTracingDebugVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает BuildCommandMap()
```

<a id="sym-1014403"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 197 · function

```
void FRayTracingDebugVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 197–262

```
200 Цикл — for (FRayTracingDebugVisualizationMenuCommands::TCommandConstIterator It = FRayTracingDebugVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
202   Объявляет — const FRayTracingDebugVisualizationMenuCommands::FVisualizationRecord& Record = It.Value();
203   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FRayTracingDebugVisualizationMenuCommands::ChangeRayTracingDebugVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FRayTracingDebugVisualizationMenuCommands::IsRayTracingDebugVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
211 Объявляет — TWeakPtr<FEditorViewportClient> WeakClient = Client;
212 Объявляет — IConsoleVariable* FarFieldCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Visualize.FarField"));
213 Вызывает check(FarFieldCVar)
215 Вызывает CommandList.MapAction( ShowNearFieldCommand, FExecuteAction::CreateLambda([=]() { FarFieldCVar->Set(false, ECVF_SetByConsole); if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { Client->Invalidate(); } }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([=]() { return !FarFieldCVar->GetBool(); }) )
230 Вызывает CommandList.MapAction( ShowFarFieldCommand, FExecuteAction::CreateLambda([=]() { FarFieldCVar->Set(true, ECVF_SetByConsole); if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { Client->Invalidate(); } }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([=]() { return FarFieldCVar->GetBool(); }) )
245 Объявляет — IConsoleVariable* OpaqueOnlyCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Visualize.OpaqueOnly"));
246 Вызывает check(OpaqueOnlyCVar)
248 Вызывает CommandList.MapAction( ShowOpaqueOnlyCommand, FExecuteAction::CreateLambda([=]() { OpaqueOnlyCVar->Set(!OpaqueOnlyCVar->GetBool()); if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { Client->Invalidate(); } }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([=]() { return OpaqueOnlyCVar->GetBool(); }) )
```

<a id="sym-1014404"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670102

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 218 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670102()
```

Лямбда AST · строки 218–225

```
217 Захват лямбды — [=]
219 Вызывает FarFieldCVar->Set(false, ECVF_SetByConsole)
221 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
223   Вызывает Client->Invalidate()
```

<a id="sym-1014405"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670202

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 226 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670202()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Возвращает true
```

<a id="sym-1014406"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670302

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 227 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670302()
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [=]
227 Возвращает !FarFieldCVar->GetBool()
```

<a id="sym-1014407"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670402

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 233 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670402()
```

Лямбда AST · строки 233–240

```
232 Захват лямбды — [=]
234 Вызывает FarFieldCVar->Set(true, ECVF_SetByConsole)
236 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
238   Вызывает Client->Invalidate()
```

<a id="sym-1014408"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670502

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 241 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670502()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Возвращает true
```

<a id="sym-1014409"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670602

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 242 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670602()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [=]
242 Возвращает FarFieldCVar->GetBool()
```

<a id="sym-1014410"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670702

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 251 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670702()
```

Лямбда AST · строки 251–258

```
250 Захват лямбды — [=]
252 Вызывает OpaqueOnlyCVar->Set(!OpaqueOnlyCVar->GetBool())
254 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
256   Вызывает Client->Invalidate()
```

<a id="sym-1014411"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670802

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 259 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670802()
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — []
259 Возвращает true
```

<a id="sym-1014412"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670902

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 260 · function

```
FRayTracingDebugVisualizationMenuCommands::BindCommands::__anone7dcd8670902()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [=]
260 Возвращает OpaqueOnlyCVar->GetBool()
```

<a id="sym-1014413"></a>

## FRayTracingDebugVisualizationMenuCommands::ChangeRayTracingDebugVisualizationMode

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 264 · function

```
void FRayTracingDebugVisualizationMenuCommands::ChangeRayTracingDebugVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 264–270

```
266 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
268   Вызывает Client->ChangeRayTracingDebugVisualizationMode(InName)
```

<a id="sym-1014414"></a>

## FRayTracingDebugVisualizationMenuCommands::IsRayTracingDebugVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/RayTracingDebugVisualizationMenuCommands.cpp, строка 272 · function

```
bool FRayTracingDebugVisualizationMenuCommands::IsRayTracingDebugVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 272–280

```
274 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
276   Возвращает Client->IsRayTracingDebugVisualizationModeSelected(InName)
279 Возвращает false
```

<a id="sym-1014415"></a>

## __anon72ded6540111::FlagGroupExistsInArray

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 10 · function

```
bool __anon72ded6540111::FlagGroupExistsInArray(const TArray<EShowFlagGroup> & Array,const FShowFlagData & Flag)
```

AST · строки 10–16

```
12 Возвращает Array.FindByPredicate([&Flag](EShowFlagGroup Group) { return Flag.Group == Group; }) != NULL
```

<a id="sym-1014416"></a>

## __anon72ded6540111::FlagGroupExistsInArray::__anon72ded6540202

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 13 · function

```
__anon72ded6540111::FlagGroupExistsInArray::__anon72ded6540202(EShowFlagGroup Group)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — [&Flag]
14 Возвращает Flag.Group == Group
```

<a id="sym-1014417"></a>

## FShowFlagFilter::FShowFlagFilter

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 19 · function

```
FShowFlagFilter::FShowFlagFilter(EDefaultMode InDefaultMode)
```

AST · строки 19–28

```
20 Инициализирует — : DefaultMode(InDefaultMode), IncludedGroups(), ExcludedGroups(), IncludedFlags(), ExcludedFlags(), AllowedFlagIndices(), bHaveFiltered(false)
27 Пустое тело функции.
```

<a id="sym-1014418"></a>

## FShowFlagFilter::GetFilteredIndices

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 30 · function

```
const FShowFlagFilter::FGroupedShowFlagIndices & FShowFlagFilter::GetFilteredIndices(bool bForceRebuild) const
```

Границы Ctags · строки 30–39

```
32 Если ( bForceRebuild || !bHaveFiltered )
34   Вызывает RebuildIndexArray()
35   Записывает в bHaveFiltered значение true
38 Возвращает AllowedFlagIndices
```

<a id="sym-1014419"></a>

## FShowFlagFilter::RebuildIndexArray

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 41 · function

```
void FShowFlagFilter::RebuildIndexArray() const
```

AST · строки 41–57

```
43 Вызывает AllowedFlagIndices.ClearAll()
45 Объявляет — const TArray<FShowFlagData>& AllShowFlags = GetShowFlagMenuItems();
47 Цикл — for (uint32 Index = 0; Index < static_cast<uint32>(AllShowFlags.Num()); ++Index)
49   Объявляет — const FShowFlagData& Flag = AllShowFlags[Index];
50   Если (!ShouldIncludeFlag(Flag))
52     Переходит к следующей итерации — continue;
55   Вызывает AllowedFlagIndices[Flag.Group].Add(Index)
```

<a id="sym-1014420"></a>

## FShowFlagFilter::ShouldIncludeFlag

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 59 · function

```
bool FShowFlagFilter::ShouldIncludeFlag(const FShowFlagData & Flag) const
```

AST · строки 59–82

```
61 Если ( IncludedFlags.Contains(static_cast<FEngineShowFlags::EShowFlag>(Flag.EngineShowFlagIndex)) )
63   Возвращает true
66 Если ( ExcludedFlags.Contains(static_cast<FEngineShowFlags::EShowFlag>(Flag.EngineShowFlagIndex)) )
68   Возвращает false
71 Если ( FlagGroupExistsInArray(IncludedGroups, Flag) )
73   Возвращает true
76 Если ( FlagGroupExistsInArray(ExcludedGroups, Flag) )
78   Возвращает false
81 Возвращает DefaultMode == IncludeAllFlagsByDefault
```

<a id="sym-1014421"></a>

## FShowFlagFilter::IncludeFlag

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 84 · function

```
FShowFlagFilter & FShowFlagFilter::IncludeFlag(FEngineShowFlags::EShowFlag Flag)
```

Границы Ctags · строки 84–88

```
86 Вызывает IncludedFlags.Add(Flag)
87 Возвращает *this
```

<a id="sym-1014422"></a>

## FShowFlagFilter::ExcludeFlag

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 90 · function

```
FShowFlagFilter & FShowFlagFilter::ExcludeFlag(FEngineShowFlags::EShowFlag Flag)
```

Границы Ctags · строки 90–94

```
92 Вызывает ExcludedFlags.Add(Flag)
93 Возвращает *this
```

<a id="sym-1014423"></a>

## FShowFlagFilter::IncludeGroup

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 96 · function

```
FShowFlagFilter & FShowFlagFilter::IncludeGroup(EShowFlagGroup Group)
```

Границы Ctags · строки 96–100

```
98 Вызывает IncludedGroups.Add(Group)
99 Возвращает *this
```

<a id="sym-1014424"></a>

## FShowFlagFilter::ExcludeGroup

Source/Editor/CommonMenuExtensions/Private/ShowFlagFilter.cpp, строка 102 · function

```
FShowFlagFilter & FShowFlagFilter::ExcludeGroup(EShowFlagGroup Group)
```

Границы Ctags · строки 102–106

```
104 Вызывает ExcludedGroups.Add(Group)
105 Возвращает *this
```

<a id="sym-1014425"></a>

## __anon9b368a550111::GetLocalizedShowFlagName

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 29 · function

```
FText __anon9b368a550111::GetLocalizedShowFlagName(const FShowFlagData & Flag)
```

AST · строки 29–46

```
31 Объявляет — FFormatNamedArguments Args;
32 Вызывает Args.Add(TEXT("ShowFlagName"), Flag.DisplayName)
34 Выбор ветви — switch (Flag.Group)
36   Ветка SFG_Visualize
38     Возвращает FText::Format(LOCTEXT("VisualizeFlagLabel", "Visualize {ShowFlagName}"), Args)
41   Ветка default
43     Возвращает FText::Format(LOCTEXT("ShowFlagLabel", "Show {ShowFlagName}"), Args)
```

<a id="sym-1014426"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 49 · function

```
UE_DEFINE_TCOMMANDS(FShowFlagMenuCommands)
```

Границы Ctags · строки 49–62

```
61 Пустое тело функции.
```

<a id="sym-1014427"></a>

## FShowFlagMenuCommands::UpdateCustomShowFlags

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 64 · function

```
void FShowFlagMenuCommands::UpdateCustomShowFlags() const
```

AST · строки 64–70

```
66 Если (GetShowFlagMenuItems().Num() != ShowFlagCommands.Num())
68   Вызывает const_cast<FShowFlagMenuCommands*>(this)->CreateShowFlagCommands()
```

<a id="sym-1014428"></a>

## FShowFlagMenuCommands::BuildShowFlagsMenu

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 72 · function

```
void FShowFlagMenuCommands::BuildShowFlagsMenu(UToolMenu * Menu,const FShowFlagFilter & Filter) const
```

AST · строки 72–96

```
74 Вызывает check(bCommandsInitialised)
76 Вызывает UpdateCustomShowFlags()
78 Объявляет — const FShowFlagFilter::FGroupedShowFlagIndices& FlagIndices = Filter.GetFilteredIndices();
79 Если ( FlagIndices.TotalIndices() < 1 )
81   Завершает вызов без значения
85 Объявляет — FToolMenuSection& Section = Menu->AddSection("ShowFlagsMenuSectionCommon", LOCTEXT("CommonShowFlagHeader", "Common Show Flags"));
88 Вызывает PopulateCommonShowFlagsSection(Section, Filter)
92 Объявляет — FToolMenuSection& Section = Menu->AddSection("LevelViewportShowFlags", LOCTEXT("AllShowFlagHeader", "All Show Flags"));
94 Вызывает PopulateAllShowFlagsSection(Section, Filter)
```

<a id="sym-1014429"></a>

## FShowFlagMenuCommands::PopulateCommonShowFlagsSection

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 98 · function

```
void FShowFlagMenuCommands::PopulateCommonShowFlagsSection(FToolMenuSection & Section,const FShowFlagFilter & Filter) const
```

AST · строки 98–120

```
100 Объявляет — const FShowFlagFilter::FGroupedShowFlagIndices& GroupedFlagIndices = Filter.GetFilteredIndices();
101 Объявляет — const TArray<uint32>& FlagIndices = GroupedFlagIndices[SFG_Normal];
103 Если (FlagIndices.Num() < 1)
105   Завершает вызов без значения
108 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < FlagIndices.Num(); ++ArrayIndex)
110   Объявляет — const uint32 FlagIndex = FlagIndices[ArrayIndex];
111   Объявляет — const FShowFlagCommand& ShowFlagCommand = ShowFlagCommands[FlagIndex];
113   Вызывает ensure(Section.FindEntry(ShowFlagCommand.ShowMenuItem->GetCommandName()) == nullptr)
114   Вызывает Section.AddMenuEntry( *FString::Printf(TEXT("Common_%s"), *ShowFlagCommand.ShowMenuItem->GetCommandName().ToString()), ShowFlagCommand.ShowMenuItem, ShowFlagCommand.LabelOverride )
```

<a id="sym-1014430"></a>

## FShowFlagMenuCommands::PopulateAllShowFlagsSection

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 122 · function

```
void FShowFlagMenuCommands::PopulateAllShowFlagsSection(FToolMenuSection & Section,const FShowFlagFilter & Filter) const
```

AST · строки 122–223

```
124 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_PostProcess, "SFG_PostProcess", LOCTEXT("PostProcessShowFlagsMenu", "Post Processing"), LOCTEXT("PostProcessShowFlagsMenu_ToolTip", "Post process show flags"), "ShowFlagsMenu.SubMenu.PostProcessing" )
133 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_LightTypes, "SFG_LightTypes", LOCTEXT("LightTypesShowFlagsMenu", "Light Types"), LOCTEXT("LightTypesShowFlagsMenu_ToolTip", "Light Types show flags"), "ShowFlagsMenu.SubMenu.LightTypes" )
142 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_LightingComponents, "SFG_LightingComponents", LOCTEXT("LightingComponentsShowFlagsMenu", "Lighting Components"), LOCTEXT("LightingComponentsShowFlagsMenu_ToolTip", "Lighting Components show flags"), "ShowFlagsMenu.SubMenu.LightingComponents" )
151 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_LightingFeatures, "SFG_LightingFeatures", LOCTEXT("LightingFeaturesShowFlagsMenu", "Lighting Features"), LOCTEXT("LightingFeaturesShowFlagsMenu_ToolTip", "Lighting Features show flags"), "ShowFlagsMenu.SubMenu.LightingFeatures" )
160 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Lumen, "SFG_Lumen", LOCTEXT("LumenShowFlagsMenu", "Lumen"), LOCTEXT("LumenShowFlagsMenu_ToolTip", "Lumen show flags"), "ShowFlagsMenu.SubMenu.Lumen" )
169 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_MegaLights, "SFG_MegaLights", LOCTEXT("MegaLightsShowFlagsMenu", "MegaLights"), LOCTEXT("MegaLightsShowFlagsMenu_ToolTip", "MegaLights show flags"), "ShowFlagsMenu.SubMenu.MegaLights" )
178 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Nanite, "SFG_Nanite", LOCTEXT("NaniteShowFlagsMenu", "Nanite"), LOCTEXT("NaniteShowFlagsMenu_ToolTip", "Nanite show flags"), "ShowFlagsMenu.SubMenu.Nanite" )
187 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Developer, "SFG_Developer", LOCTEXT("DeveloperShowFlagsMenu", "Developer"), LOCTEXT("DeveloperShowFlagsMenu_ToolTip", "Developer show flags"), "ShowFlagsMenu.SubMenu.Developer" )
196 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Visualize, "SFG_Visualize", LOCTEXT("VisualizeShowFlagsMenu", "Visualize"), LOCTEXT("VisualizeShowFlagsMenu_ToolTip", "Visualize show flags"), "ShowFlagsMenu.SubMenu.Visualize" )
205 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Advanced, "SFG_Advanced", LOCTEXT("AdvancedShowFlagsMenu", "Advanced"), LOCTEXT("AdvancedShowFlagsMenu_ToolTip", "Advanced show flags"), "ShowFlagsMenu.SubMenu.Advanced" )
214 Вызывает CreateSubMenuIfRequired( Section, Filter, SFG_Custom, "SFG_Custom", LOCTEXT("CustomShowFlagsMenu", "Custom"), LOCTEXT("CustomShowFlagsMenu_ToolTip", "Custom show flags"), NAME_None )
```

<a id="sym-1014431"></a>

## FShowFlagMenuCommands::GetCommands

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 225 · function

```
const TArray<FShowFlagMenuCommands::FShowFlagCommand> & FShowFlagMenuCommands::GetCommands() const
```

Границы Ctags · строки 225–228

```
227 Возвращает ShowFlagCommands
```

<a id="sym-1014432"></a>

## FShowFlagMenuCommands::FindCommandForFlag

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 230 · function

```
TSharedPtr<const FUICommandInfo> FShowFlagMenuCommands::FindCommandForFlag(FEngineShowFlags::EShowFlag FlagIndex) const
```

AST · строки 230–240

```
232 Цикл — for (int32 Index = 0; Index < ShowFlagCommands.Num(); ++Index)
234   Если (ShowFlagCommands[Index].FlagIndex == FlagIndex)
236     Возвращает ShowFlagCommands[Index].ShowMenuItem
239 Возвращает nullptr
```

<a id="sym-1014433"></a>

## FShowFlagMenuCommands::CreateSubMenuIfRequired

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 242 · function

```
void FShowFlagMenuCommands::CreateSubMenuIfRequired(FToolMenuSection & Section,const FShowFlagFilter & Filter,EShowFlagGroup Group,const FName SubMenuName,const FText & MenuLabel,const FText & ToolTip,const FName IconName) const
```

AST · строки 242–253

```
244 Объявляет — const FShowFlagFilter::FGroupedShowFlagIndices& GroupedFlagIndices = Filter.GetFilteredIndices();
245 Объявляет — const TArray<uint32>& FlagIndices = GroupedFlagIndices[Group];
247 Если ( FlagIndices.Num() < 1 )
249   Завершает вызов без значения
252 Вызывает Section.AddSubMenu(SubMenuName, MenuLabel, ToolTip, FNewToolMenuDelegate::CreateStatic(&FShowFlagMenuCommands::StaticCreateShowFlagsSubMenu, FlagIndices, 0), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), IconName))
```

<a id="sym-1014434"></a>

## FShowFlagMenuCommands::CreateShowFlagsSubMenu

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 255 · function

```
void FShowFlagMenuCommands::CreateShowFlagsSubMenu(UToolMenu * Menu,TArray<uint32> FlagIndices,int32 EntryOffset) const
```

AST · строки 255–282

```
260 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
261 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < FlagIndices.Num(); ++ArrayIndex)
263   Объявляет — const uint32 FlagIndex = FlagIndices[ArrayIndex];
264   Объявляет — const FShowFlagCommand& ShowFlagCommand = ShowFlagCommands[FlagIndex];
266   Вызывает ensure(Section.FindEntry(ShowFlagCommand.ShowMenuItem->GetCommandName()) == nullptr)
268   Объявляет — FFormatNamedArguments Args;
269   Вызывает Args.Add(TEXT("ShowFlagDefault"), FText::AsCultureInvariant("ShowFlag." + FEngineShowFlags::FindNameByIndex(ShowFlagCommand.FlagIndex) + " 2"))
271   Объявляет — FText OverrideEnabledWarning = FEngineShowFlags::IsForceFlagSet(ShowFlagCommand.FlagIndex) ? FText::GetEmpty() : FText::Format(LOCTEXT("ShowFlagOverrideWarning", "ShowFlag override on. Set to default in console to use Editor UI (Set: \"{ShowFlagDefault}\")."), Args);
275   Вызывает Section.AddMenuEntry(ShowFlagCommand.ShowMenuItem->GetCommandName(), ShowFlagCommand.ShowMenuItem, ShowFlagCommand.LabelOverride, OverrideEnabledWarning)
277   Если (ArrayIndex == EntryOffset - 1)
279     Вызывает Section.AddSeparator(NAME_None)
```

<a id="sym-1014435"></a>

## FShowFlagMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 284 · function

```
void FShowFlagMenuCommands::RegisterCommands()
```

AST · строки 284–288

```
286 Вызывает CreateShowFlagCommands()
287 Записывает в bCommandsInitialised значение true
```

<a id="sym-1014436"></a>

## FShowFlagMenuCommands::CreateShowFlagCommands

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 290 · function

```
void FShowFlagMenuCommands::CreateShowFlagCommands()
```

AST · строки 290–328

```
292 Объявляет — TBitArray<> ExistingCommands;
294 Объявляет — int32 MaxIndex = 0;
295 Перебор — for (const FShowFlagCommand& Command : ShowFlagCommands)
297   Записывает в MaxIndex значение FMath::Max(MaxIndex, (int32)Command.FlagIndex)
300 Вызывает ExistingCommands.Init(false, MaxIndex + 1)
301 Перебор — for (const FShowFlagCommand& Command : ShowFlagCommands)
303   Записывает в ExistingCommands[Command.FlagIndex] значение true
306 Объявляет — const TArray<FShowFlagData>& AllShowFlags = GetShowFlagMenuItems();
308 Цикл — for (int32 ShowFlagIndex = 0; ShowFlagIndex < AllShowFlags.Num(); ++ShowFlagIndex)
310   Объявляет — const FShowFlagData& ShowFlag = AllShowFlags[ShowFlagIndex];
311   Если ((int32)ShowFlag.EngineShowFlagIndex < ExistingCommands.Num() && ExistingCommands[ShowFlag.EngineShowFlagIndex])
313     Переходит к следующей итерации — continue;
316   Объявляет — const FText LocalizedName = GetLocalizedShowFlagName(ShowFlag);
319   Объявляет — const FText ShowFlagDesc;
321   Объявляет — TSharedPtr<FUICommandInfo> ShowFlagCommand = FUICommandInfoDecl(this->AsShared(), ShowFlag.ShowFlagName, LocalizedName, ShowFlagDesc) .UserInterfaceType(EUserInterfaceActionType::ToggleButton) .DefaultChord(ShowFlag.InputChord) .Icon(GetShowFlagIcon(ShowFlag));
326   Вызывает ShowFlagCommands.Add(FShowFlagCommand(static_cast<FEngineShowFlags::EShowFlag>(ShowFlag.EngineShowFlagIndex), ShowFlagCommand, ShowFlag.DisplayName))
```

<a id="sym-1014437"></a>

## FShowFlagMenuCommands::StaticCreateShowFlagsSubMenu

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 330 · function

```
void FShowFlagMenuCommands::StaticCreateShowFlagsSubMenu(UToolMenu * Menu,TArray<uint32> FlagIndices,int32 EntryOffset)
```

AST · строки 330–333

```
332 Вызывает FShowFlagMenuCommands::Get().CreateShowFlagsSubMenu(Menu, FlagIndices, EntryOffset)
```

<a id="sym-1014438"></a>

## FShowFlagMenuCommands::GetShowFlagIcon

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 335 · function

```
FSlateIcon FShowFlagMenuCommands::GetShowFlagIcon(const FShowFlagData & Flag) const
```

AST · строки 335–340

```
337 Возвращает Flag.Group == EShowFlagGroup::SFG_Normal ? FSlateIcon(FAppStyle::GetAppStyleSetName(), FAppStyle::Join(GetContextName(), TCHAR_TO_ANSI(*FString::Printf(TEXT(".%s"), *Flag.ShowFlagName.ToString())))) : FSlateIcon()
```

<a id="sym-1014439"></a>

## FShowFlagMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 342 · function

```
void FShowFlagMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 342–358

```
344 Вызывает check(bCommandsInitialised)
345 Вызывает check(Client.IsValid())
347 Вызывает UpdateCustomShowFlags()
349 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ShowFlagCommands.Num(); ++ArrayIndex)
351   Объявляет — const FShowFlagCommand& ShowFlagCommand = ShowFlagCommands[ArrayIndex];
353   Вызывает CommandList.MapAction(ShowFlagCommand.ShowMenuItem, FExecuteAction::CreateStatic(&FShowFlagMenuCommands::ToggleShowFlag, Client.ToWeakPtr(), ShowFlagCommand.FlagIndex), FCanExecuteAction::CreateStatic(&FEngineShowFlags::IsForceFlagSet, static_cast<uint32>(ShowFlagCommand.FlagIndex)), FIsActionChecked::CreateStatic(&FShowFlagMenuCommands::IsShowFlagEnabled, Client.ToWeakPtr(), ShowFlagCommand.FlagIndex))
```

<a id="sym-1014440"></a>

## FShowFlagMenuCommands::ToggleShowFlag

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 360 · function

```
void FShowFlagMenuCommands::ToggleShowFlag(TWeakPtr<FEditorViewportClient> WeakClient,FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

AST · строки 360–366

```
362 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
364   Вызывает Client->HandleToggleShowFlag(EngineShowFlagIndex)
```

<a id="sym-1014441"></a>

## FShowFlagMenuCommands::IsShowFlagEnabled

Source/Editor/CommonMenuExtensions/Private/ShowFlagMenuCommands.cpp, строка 368 · function

```
bool FShowFlagMenuCommands::IsShowFlagEnabled(TWeakPtr<FEditorViewportClient> WeakClient,FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

AST · строки 368–376

```
370 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
372   Возвращает Client->HandleIsShowFlagEnabled(EngineShowFlagIndex)
375 Возвращает false
```

<a id="sym-1014442"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 21 · function

```
UE_DEFINE_TCOMMANDS(FSubstrateVisualizationMenuCommands)
```

Границы Ctags · строки 21–33

```
32 Пустое тело функции.
```

<a id="sym-1014443"></a>

## FSubstrateVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 35 · function

```
void FSubstrateVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 35–56

```
37 Объявляет — const FSubstrateVisualizationData& VisualizationData = GetSubstrateVisualizationData();
38 Объявляет — const FSubstrateVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
40 Вызывает CommandMap.Empty()
41 Цикл — for (FSubstrateVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
43   Объявляет — const FSubstrateVisualizationData::FModeRecord& Entry = It.Value();
44   Объявляет — FSubstrateVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FSubstrateVisualizationRecord());
45   Записывает в Record.Name значение Entry.ModeName
46   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
54   Записывает в Record.ViewMode значение Entry.ViewMode
```

<a id="sym-1014444"></a>

## FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 58 · function

```
void FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 58–83

```
60 Объявляет — const FSubstrateVisualizationMenuCommands& Commands = FSubstrateVisualizationMenuCommands::Get();
61 Если (Commands.IsPopulated())
65   Вызывает Menu.BeginSection("LevelViewportSubstrateVisualizationModeGeneral", LOCTEXT("SubstrateVisualizationGeneral", "Substrate General View Mode"))
66   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::MaterialProperties)
67   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::MaterialCount)
68   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::MaterialByteCount)
69   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::SubstrateInfo)
70   Вызывает Menu.EndSection()
75   Вызывает Menu.BeginSection("LevelViewportSubstrateVisualizationModeAdvanced", LOCTEXT("SubstrateVisualizationAdvanced", "Substrate Advanced View Mode"))
76   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::AdvancedMaterialProperties)
77   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::MaterialClassification)
78   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::RoughRefractionClassification)
79   Вызывает Commands.AddCommandTypeToMenu(Menu, FSubstrateViewMode::DecalClassification)
80   Вызывает Menu.EndSection()
```

<a id="sym-1014445"></a>

## FSubstrateVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 85 · function

```
bool FSubstrateVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FSubstrateViewMode ViewMode) const
```

AST · строки 85–101

```
87 Объявляет — bool bAddedCommands = false;
89 Объявляет — const TSubstrateVisualizationModeCommandMap& Commands = CommandMap;
90 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
92   Объявляет — const FSubstrateVisualizationRecord& Record = It.Value();
93   Если (Record.ViewMode == ViewMode)
95     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
96     Записывает в bAddedCommands значение true
100 Возвращает bAddedCommands
```

<a id="sym-1014446"></a>

## FSubstrateVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 103 · function

```
FSubstrateVisualizationMenuCommands::TCommandConstIterator FSubstrateVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014447"></a>

## FSubstrateVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 108 · function

```
void FSubstrateVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает BuildCommandMap()
```

<a id="sym-1014448"></a>

## FSubstrateVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 113 · function

```
void FSubstrateVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 113–126

```
116 Цикл — for (FSubstrateVisualizationMenuCommands::TCommandConstIterator It = FSubstrateVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
118   Объявляет — const FSubstrateVisualizationMenuCommands::FSubstrateVisualizationRecord& Record = It.Value();
119   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FSubstrateVisualizationMenuCommands::ChangeSubstrateVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FSubstrateVisualizationMenuCommands::IsSubstrateVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014449"></a>

## FSubstrateVisualizationMenuCommands::ChangeSubstrateVisualizationMode

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 128 · function

```
void FSubstrateVisualizationMenuCommands::ChangeSubstrateVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 128–134

```
130 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
132   Вызывает Client->ChangeSubstrateVisualizationMode(InName)
```

<a id="sym-1014450"></a>

## FSubstrateVisualizationMenuCommands::IsSubstrateVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/SubstrateVisualizationMenuCommands.cpp, строка 136 · function

```
bool FSubstrateVisualizationMenuCommands::IsSubstrateVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 136–144

```
138 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
140   Возвращает Client->IsSubstrateVisualizationModeSelected(InName)
143 Возвращает false
```

<a id="sym-1014451"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 29 · function

```
UE_DEFINE_TCOMMANDS(FVirtualShadowMapVisualizationMenuCommands)
```

Границы Ctags · строки 29–41

```
40 Пустое тело функции.
```

<a id="sym-1014452"></a>

## FVirtualShadowMapVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 43 · function

```
void FVirtualShadowMapVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 43–78

```
45 Объявляет — const FVirtualShadowMapVisualizationData& VisualizationData = GetVirtualShadowMapVisualizationData();
46 Объявляет — const FVirtualShadowMapVisualizationData::TModeMap& ModeMap = VisualizationData.GetModeMap();
48 Вызывает CommandMap.Empty()
49 Цикл — for (FVirtualShadowMapVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
51   Объявляет — const FVirtualShadowMapVisualizationData::FModeRecord& Entry = It.Value();
52   Объявляет — FVirtualShadowMapVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FVirtualShadowMapVisualizationRecord());
53   Записывает в Record.Name значение Entry.ModeName
54   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord())
62   Выбор ветви — switch (Entry.ModeType)
64     Ветка FVirtualShadowMapVisualizationData::FModeType::Standard
65       Записывает в Record.Type значение FVirtualShadowMapVisualizationType::Standard
66       Выходит из ближайшего цикла или switch — break;
68     Ветка default
69     Ветка FVirtualShadowMapVisualizationData::FModeType::Advanced
70       Записывает в Record.Type значение FVirtualShadowMapVisualizationType::Advanced
71       Выходит из ближайшего цикла или switch — break;
75 Вызывает UI_COMMAND(ShowStatsCommand, "Show Statistics", "r.Shadow.Virtual.ShowStats", EUserInterfaceActionType::Check, FInputChord())
76 Вызывает UI_COMMAND(VisualizeNextLightCommand, "Visualize next light", "r.Shadow.Virtual.Visualize.NextLight", EUserInterfaceActionType::Button, FInputChord())
77 Вызывает UI_COMMAND(VisualizePrevLightCommand, "Visualize previous light", "r.Shadow.Virtual.Visualize.PrevLight", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1014453"></a>

## FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 80 · function

```
void FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 80–97

```
82 Объявляет — const bool bShowAdvanced = GVirtualShadowMapVisualizeAdvanced != 0;
84 Объявляет — const FVirtualShadowMapVisualizationMenuCommands& Commands = FVirtualShadowMapVisualizationMenuCommands::Get();
85 Если (Commands.IsPopulated())
87   Вызывает Menu.BeginSection("LevelViewportVirtualShadowMapVisualizationMode", LOCTEXT("VirtualShadowMapVisualizationHeader", "Visualization Mode"))
89   Вызывает Commands.AddCommandTypeToMenu(Menu, FVirtualShadowMapVisualizationType::Standard, false)
90   Если (bShowAdvanced)
92     Вызывает Commands.AddCommandTypeToMenu(Menu, FVirtualShadowMapVisualizationType::Advanced, true)
95   Вызывает Menu.EndSection()
```

<a id="sym-1014454"></a>

## FVirtualShadowMapVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 99 · function

```
bool FVirtualShadowMapVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FVirtualShadowMapVisualizationType Type,bool bSeparatorBefore) const
```

AST · строки 99–121

```
101 Объявляет — bool bAddedCommands = false;
103 Вызывает Menu.AddMenuEntry(ShowStatsCommand, NAME_None, ShowStatsCommand->GetLabel())
105 Объявляет — const TVirtualShadowMapVisualizationModeCommandMap& Commands = CommandMap;
106 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
108   Объявляет — const FVirtualShadowMapVisualizationRecord& Record = It.Value();
109   Если (Record.Type == Type)
111     Если (!bAddedCommands && bSeparatorBefore)
113       Вызывает Menu.AddMenuSeparator()
115     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
116     Записывает в bAddedCommands значение true
120 Возвращает bAddedCommands
```

<a id="sym-1014455"></a>

## FVirtualShadowMapVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 123 · function

```
FVirtualShadowMapVisualizationMenuCommands::TCommandConstIterator FVirtualShadowMapVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014456"></a>

## FVirtualShadowMapVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 128 · function

```
void FVirtualShadowMapVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает BuildCommandMap()
```

<a id="sym-1014457"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 133 · function

```
void FVirtualShadowMapVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 133–180

```
136 Цикл — for (FVirtualShadowMapVisualizationMenuCommands::TCommandConstIterator It = FVirtualShadowMapVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
138   Объявляет — const FVirtualShadowMapVisualizationMenuCommands::FVirtualShadowMapVisualizationRecord& Record = It.Value();
139   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FVirtualShadowMapVisualizationMenuCommands::ChangeVirtualShadowMapVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FVirtualShadowMapVisualizationMenuCommands::IsVirtualShadowMapVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
147 Объявляет — IConsoleVariable* ShowStatsVisibleCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.Virtual.Stats.Visible"));
148 Вызывает check(ShowStatsVisibleCVar)
149 Вызывает CommandList.MapAction( ShowStatsCommand, FExecuteAction::CreateLambda([=]() { ShowStatsVisibleCVar->Set(!ShowStatsVisibleCVar->GetBool()); }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([=]() { return ShowStatsVisibleCVar->GetBool(); }) )
158 Вызывает CommandList.MapAction( VisualizeNextLightCommand, FExecuteAction::CreateLambda([]() { IConsoleCommand* Command = IConsoleManager::Get().FindConsoleObject(TEXT("r.Shadow.Virtual.Visualize.NextLight"))->AsCommand(); TArray<FString> Args; Command->Execute(Args, nullptr, *GLog); }), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled )
169 Вызывает CommandList.MapAction( VisualizePrevLightCommand, FExecuteAction::CreateLambda([]() { IConsoleCommand* Command = IConsoleManager::Get().FindConsoleObject(TEXT("r.Shadow.Virtual.Visualize.PrevLight"))->AsCommand(); TArray<FString> Args; Command->Execute(Args, nullptr, *GLog); }), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled )
```

<a id="sym-1014458"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570102

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 152 · function

```
FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570102()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [=]
153 Вызывает ShowStatsVisibleCVar->Set(!ShowStatsVisibleCVar->GetBool())
```

<a id="sym-1014459"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570202

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 155 · function

```
FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570202()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Возвращает true
```

<a id="sym-1014460"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570302

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 156 · function

```
FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570302()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [=]
156 Возвращает ShowStatsVisibleCVar->GetBool()
```

<a id="sym-1014461"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570402

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 161 · function

```
FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570402()
```

Лямбда AST · строки 161–165

```
160 Захват лямбды — []
162 Объявляет — IConsoleCommand* Command = IConsoleManager::Get().FindConsoleObject(TEXT("r.Shadow.Virtual.Visualize.NextLight"))->AsCommand();
163 Объявляет — TArray<FString> Args;
164 Вызывает Command->Execute(Args, nullptr, *GLog)
```

<a id="sym-1014462"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570502

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 172 · function

```
FVirtualShadowMapVisualizationMenuCommands::BindCommands::__anonfc11f5570502()
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — []
173 Объявляет — IConsoleCommand* Command = IConsoleManager::Get().FindConsoleObject(TEXT("r.Shadow.Virtual.Visualize.PrevLight"))->AsCommand();
174 Объявляет — TArray<FString> Args;
175 Вызывает Command->Execute(Args, nullptr, *GLog)
```

<a id="sym-1014463"></a>

## FVirtualShadowMapVisualizationMenuCommands::ChangeVirtualShadowMapVisualizationMode

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 182 · function

```
void FVirtualShadowMapVisualizationMenuCommands::ChangeVirtualShadowMapVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 182–188

```
184 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
186   Вызывает Client->ChangeVirtualShadowMapVisualizationMode(InName)
```

<a id="sym-1014464"></a>

## FVirtualShadowMapVisualizationMenuCommands::IsVirtualShadowMapVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/VirtualShadowMapVisualizationMenuCommands.cpp, строка 190 · function

```
bool FVirtualShadowMapVisualizationMenuCommands::IsVirtualShadowMapVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 190–198

```
192 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
194   Возвращает Client->IsVirtualShadowMapVisualizationModeSelected(InName)
197 Возвращает false
```

<a id="sym-1014465"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 15 · function

```
UE_DEFINE_TCOMMANDS(FVirtualTextureVisualizationMenuCommands)
```

Границы Ctags · строки 15–27

```
26 Пустое тело функции.
```

<a id="sym-1014466"></a>

## FVirtualTextureVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 29 · function

```
void FVirtualTextureVisualizationMenuCommands::BuildCommandMap()
```

AST · строки 29–50

```
31 Вызывает CommandMap.Empty()
33 Объявляет — const FVirtualTextureVisualizationData& VisualizationData = GetVirtualTextureVisualizationData();
34 Цикл — for (FVirtualTextureVisualizationData::TModeArray::TConstIterator It = VisualizationData.GetModes().CreateConstIterator(); It; ++It)
36   Объявляет — const FVirtualTextureVisualizationData::FModeRecord& Entry = *It;
37   Объявляет — FVisualizationRecord& Record = CommandMap.Add(Entry.ModeName, FVisualizationRecord());
38   Записывает в Record.Name значение Entry.ModeName
39   Записывает в Record.ModeID значение Entry.ModeID
40   Записывает в Record.Command значение FUICommandInfoDecl( this->AsShared(), Entry.ModeName, Entry.ModeText, Entry.ModeDesc) .UserInterfaceType(EUserInterfaceActionType::RadioButton) .DefaultChord(FInputChord() )
```

<a id="sym-1014467"></a>

## FVirtualTextureVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 52 · function

```
void FVirtualTextureVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

AST · строки 52–60

```
54 Объявляет — const FVirtualTextureVisualizationMenuCommands& Commands = FVirtualTextureVisualizationMenuCommands::Get();
55 Если (Commands.IsPopulated())
57   Вызывает Commands.AddCommandTypeToMenu(Menu, EVirtualTextureVisualizationMode::PendingMips)
58   Вызывает Commands.AddCommandTypeToMenu(Menu, EVirtualTextureVisualizationMode::StackCount)
```

<a id="sym-1014468"></a>

## FVirtualTextureVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 62 · function

```
bool FVirtualTextureVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EVirtualTextureVisualizationMode ModeID) const
```

AST · строки 62–78

```
64 Объявляет — bool bAddedCommands = false;
66 Объявляет — const TVisualizationModeCommandMap& Commands = CommandMap;
67 Цикл — for (TCommandConstIterator It = CreateCommandConstIterator(); It; ++It)
69   Объявляет — const FVisualizationRecord& Record = It.Value();
70   Если (Record.ModeID == ModeID)
72     Вызывает Menu.AddMenuEntry(Record.Command, NAME_None, Record.Command->GetLabel())
73     Записывает в bAddedCommands значение true
77 Возвращает bAddedCommands
```

<a id="sym-1014469"></a>

## FVirtualTextureVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 80 · function

```
FVirtualTextureVisualizationMenuCommands::TCommandConstIterator FVirtualTextureVisualizationMenuCommands::CreateCommandConstIterator() const
```

Возвращает результат CommandMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает CommandMap.CreateConstIterator()
```

<a id="sym-1014470"></a>

## FVirtualTextureVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 85 · function

```
void FVirtualTextureVisualizationMenuCommands::RegisterCommands()
```

Передаёт управление BuildCommandMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает BuildCommandMap()
```

<a id="sym-1014471"></a>

## FVirtualTextureVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 90 · function

```
void FVirtualTextureVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

AST · строки 90–102

```
92 Цикл — for (FVirtualTextureVisualizationMenuCommands::TCommandConstIterator It = FVirtualTextureVisualizationMenuCommands::Get().CreateCommandConstIterator(); It; ++It)
94   Объявляет — const FVirtualTextureVisualizationMenuCommands::FVisualizationRecord& Record = It.Value();
95   Вызывает CommandList.MapAction( Record.Command, FExecuteAction::CreateStatic(&FVirtualTextureVisualizationMenuCommands::ChangeVisualizationMode, Client.ToWeakPtr(), Record.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FVirtualTextureVisualizationMenuCommands::IsVisualizationModeSelected, Client.ToWeakPtr(), Record.Name) )
```

<a id="sym-1014472"></a>

## FVirtualTextureVisualizationMenuCommands::ChangeVisualizationMode

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 104 · function

```
void FVirtualTextureVisualizationMenuCommands::ChangeVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 104–110

```
106 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
108   Вызывает Client->ChangeVirtualTextureVisualizationMode(InName)
```

<a id="sym-1014473"></a>

## FVirtualTextureVisualizationMenuCommands::IsVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Private/VirtualTextureVisualizationMenuCommands.cpp, строка 112 · function

```
bool FVirtualTextureVisualizationMenuCommands::IsVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

AST · строки 112–120

```
114 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
116   Возвращает Client->IsVirtualTextureVisualizationModeSelected(InName)
119 Возвращает false
```

<a id="sym-1014474"></a>

## FBufferVisualizationMenuCommands::FBufferVisualizationRecord::FBufferVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 29 · function

```
FBufferVisualizationMenuCommands::FBufferVisualizationRecord::FBufferVisualizationRecord()
```

AST · строки 29–33

```
30 Инициализирует — : Name(), Command()
32 Пустое тело функции.
```

<a id="sym-1014475"></a>

## FBufferVisualizationMenuCommands::FBufferVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 39 · prototype

```
UE_API FBufferVisualizationMenuCommands::FBufferVisualizationMenuCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014333)

<a id="sym-1014476"></a>

## FBufferVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 41 · prototype

```
UE_API TCommandConstIterator FBufferVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014342)

<a id="sym-1014477"></a>

## FBufferVisualizationMenuCommands::OverviewCommand

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 42 · prototype

```
UE_API const FBufferVisualizationRecord & FBufferVisualizationMenuCommands::OverviewCommand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1014478"></a>

## FBufferVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 44 · prototype

```
UE_API void FBufferVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014338)

<a id="sym-1014479"></a>

## FBufferVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 46 · prototype

```
UE_API void FBufferVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014344)

<a id="sym-1014480"></a>

## FBufferVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 48 · prototype

```
UE_API void FBufferVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014345)

<a id="sym-1014481"></a>

## FBufferVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 51 · prototype

```
void FBufferVisualizationMenuCommands::BuildCommandMap()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 159](symbols-1015.md#sym-1014344)

<a id="sym-1014482"></a>

## FBufferVisualizationMenuCommands::CreateOverviewCommand

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 53 · prototype

```
void FBufferVisualizationMenuCommands::CreateOverviewCommand()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014335)

<a id="sym-1014483"></a>

## FBufferVisualizationMenuCommands::CreateVisualizationCommands

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 54 · prototype

```
void FBufferVisualizationMenuCommands::CreateVisualizationCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014336)

<a id="sym-1014484"></a>

## FBufferVisualizationMenuCommands::AddOverviewCommandToMenu

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 56 · prototype

```
void FBufferVisualizationMenuCommands::AddOverviewCommandToMenu(FMenuBuilder & Menu) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014339)

<a id="sym-1014485"></a>

## FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 57 · prototype

```
void FBufferVisualizationMenuCommands::AddVisualizationCommandsToMenu(FMenuBuilder & menu) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014340)

<a id="sym-1014486"></a>

## FBufferVisualizationMenuCommands::ChangeBufferVisualizationMode

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 59 · prototype

```
void FBufferVisualizationMenuCommands::ChangeBufferVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014346)

<a id="sym-1014487"></a>

## FBufferVisualizationMenuCommands::IsBufferVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/BufferVisualizationMenuCommands.h, строка 60 · prototype

```
bool FBufferVisualizationMenuCommands::IsBufferVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014347)

<a id="sym-1014488"></a>

## FCommonMenuExtensionsModule::StartupModule

Source/Editor/CommonMenuExtensions/Public/CommonMenuExtensionsModule.h, строка 11 · prototype

```
void FCommonMenuExtensionsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014349)

<a id="sym-1014489"></a>

## FCommonMenuExtensionsModule::ShutdownModule

Source/Editor/CommonMenuExtensions/Public/CommonMenuExtensionsModule.h, строка 12 · prototype

```
void FCommonMenuExtensionsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014350)

<a id="sym-1014490"></a>

## FGroomVisualizationMenuCommands::FGroomVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 38 · prototype

```
UE_API FGroomVisualizationMenuCommands::FGroomVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014491"></a>

## FGroomVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 40 · prototype

```
UE_API TCommandConstIterator FGroomVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014361)

<a id="sym-1014492"></a>

## FGroomVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 42 · prototype

```
UE_API void FGroomVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014354)

<a id="sym-1014493"></a>

## FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 43 · prototype

```
UE_API void FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014355)

<a id="sym-1014494"></a>

## FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 44 · prototype

```
UE_API FToolMenuEntry FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem(const TWeakPtr<SEditorViewport> & Viewport)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014356)

<a id="sym-1014495"></a>

## FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 45 · prototype

```
UE_API FToolMenuEntry FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor(const TWeakPtr<SEditorViewport> & Viewport)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014357)

<a id="sym-1014496"></a>

## FGroomVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 47 · prototype

```
UE_API void FGroomVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014362)

<a id="sym-1014497"></a>

## FGroomVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 49 · prototype

```
UE_API void FGroomVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014363)

<a id="sym-1014498"></a>

## FGroomVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 51 · function

```
bool FGroomVisualizationMenuCommands::IsPopulated() const
```

AST · строки 51–54

```
53 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014499"></a>

## FGroomVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 57 · prototype

```
void FGroomVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014352)

<a id="sym-1014500"></a>

## FGroomVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 58 · prototype

```
bool FGroomVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EGroomViewMode Type) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014360)

<a id="sym-1014501"></a>

## FGroomVisualizationMenuCommands::InternalBuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 60 · prototype

```
void FGroomVisualizationMenuCommands::InternalBuildVisualisationSubMenu(FMenuBuilder & Menu,bool bIsGroomEditor)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014353)

<a id="sym-1014502"></a>

## FGroomVisualizationMenuCommands::ChangeGroomVisualizationMode

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 61 · prototype

```
void FGroomVisualizationMenuCommands::ChangeGroomVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014364)

<a id="sym-1014503"></a>

## FGroomVisualizationMenuCommands::IsGroomVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 62 · prototype

```
bool FGroomVisualizationMenuCommands::IsGroomVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014365)

<a id="sym-1014504"></a>

## FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem

Source/Editor/CommonMenuExtensions/Public/GroomVisualizationMenuCommands.h, строка 64 · prototype

```
FToolMenuEntry FGroomVisualizationMenuCommands::InternalBuildVisualizationSubMenuItem(const TWeakPtr<SEditorViewport> & Viewport,bool bIsGroomEditor)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014358)

<a id="sym-1014505"></a>

## FLumenVisualizationMenuCommands::FLumenVisualizationRecord::FLumenVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 38 · function

```
FLumenVisualizationMenuCommands::FLumenVisualizationRecord::FLumenVisualizationRecord()
```

AST · строки 38–43

```
39 Инициализирует — : Name() , Command() , Type(FLumenVisualizationType::Overview)
42 Пустое тело функции.
```

<a id="sym-1014506"></a>

## FLumenVisualizationMenuCommands::FLumenVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 49 · prototype

```
UE_API FLumenVisualizationMenuCommands::FLumenVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014507"></a>

## FLumenVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 51 · prototype

```
UE_API TCommandConstIterator FLumenVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014370)

<a id="sym-1014508"></a>

## FLumenVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 53 · prototype

```
UE_API void FLumenVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014368)

<a id="sym-1014509"></a>

## FLumenVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 55 · prototype

```
UE_API void FLumenVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014371)

<a id="sym-1014510"></a>

## FLumenVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 57 · prototype

```
UE_API void FLumenVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014372)

<a id="sym-1014511"></a>

## FLumenVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 59 · function

```
bool FLumenVisualizationMenuCommands::IsPopulated() const
```

AST · строки 59–62

```
61 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014512"></a>

## FLumenVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 65 · prototype

```
void FLumenVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014367)

<a id="sym-1014513"></a>

## FLumenVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 66 · prototype

```
bool FLumenVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FLumenVisualizationType Type) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014369)

<a id="sym-1014514"></a>

## FLumenVisualizationMenuCommands::ChangeLumenVisualizationMode

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 68 · prototype

```
void FLumenVisualizationMenuCommands::ChangeLumenVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014373)

<a id="sym-1014515"></a>

## FLumenVisualizationMenuCommands::IsLumenVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/LumenVisualizationMenuCommands.h, строка 69 · prototype

```
bool FLumenVisualizationMenuCommands::IsLumenVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014374)

<a id="sym-1014516"></a>

## FMegaLightsVisualizationMenuCommands::FMegaLightsVisualizationRecord::FMegaLightsVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 40 · function

```
FMegaLightsVisualizationMenuCommands::FMegaLightsVisualizationRecord::FMegaLightsVisualizationRecord()
```

AST · строки 40–45

```
41 Инициализирует — : Name() , Command() , Type(EMegaLightsVisualizationType::Overview)
44 Пустое тело функции.
```

<a id="sym-1014517"></a>

## FMegaLightsVisualizationMenuCommands::FMegaLightsVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 51 · prototype

```
UE_API FMegaLightsVisualizationMenuCommands::FMegaLightsVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014518"></a>

## FMegaLightsVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 53 · prototype

```
UE_API TCommandConstIterator FMegaLightsVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014381)

<a id="sym-1014519"></a>

## FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 55 · prototype

```
UE_API void FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu,TWeakPtr<SLevelViewport> WeakViewport)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014377)

<a id="sym-1014520"></a>

## FMegaLightsVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 57 · prototype

```
UE_API void FMegaLightsVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014382)

<a id="sym-1014521"></a>

## FMegaLightsVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 59 · prototype

```
UE_API void FMegaLightsVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014383)

<a id="sym-1014522"></a>

## FMegaLightsVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 61 · function

```
bool FMegaLightsVisualizationMenuCommands::IsPopulated() const
```

AST · строки 61–64

```
63 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014523"></a>

## FMegaLightsVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 67 · prototype

```
void FMegaLightsVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014376)

<a id="sym-1014524"></a>

## FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 68 · prototype

```
bool FMegaLightsVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EMegaLightsVisualizationType Type,TWeakPtr<SLevelViewport> WeakViewport) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014378)

<a id="sym-1014525"></a>

## FMegaLightsVisualizationMenuCommands::ChangeMegaLightsVisualizationMode

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 70 · prototype

```
void FMegaLightsVisualizationMenuCommands::ChangeMegaLightsVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014384)

<a id="sym-1014526"></a>

## FMegaLightsVisualizationMenuCommands::IsMegaLightsVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/MegaLightsVisualizationMenuCommands.h, строка 71 · prototype

```
bool FMegaLightsVisualizationMenuCommands::IsMegaLightsVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014385)

<a id="sym-1014527"></a>

## FNaniteVisualizationMenuCommands::FNaniteVisualizationRecord::FNaniteVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 38 · function

```
FNaniteVisualizationMenuCommands::FNaniteVisualizationRecord::FNaniteVisualizationRecord()
```

AST · строки 38–43

```
39 Инициализирует — : Name() , Command() , Type(FNaniteVisualizationType::Overview)
42 Пустое тело функции.
```

<a id="sym-1014528"></a>

## FNaniteVisualizationMenuCommands::FNaniteVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 49 · prototype

```
UE_API FNaniteVisualizationMenuCommands::FNaniteVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014529"></a>

## FNaniteVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 51 · prototype

```
UE_API TCommandConstIterator FNaniteVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014390)

<a id="sym-1014530"></a>

## FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 53 · prototype

```
UE_API void FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014388)

<a id="sym-1014531"></a>

## FNaniteVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 55 · prototype

```
UE_API void FNaniteVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014391)

<a id="sym-1014532"></a>

## FNaniteVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 57 · prototype

```
UE_API void FNaniteVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014392)

<a id="sym-1014533"></a>

## FNaniteVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 59 · function

```
bool FNaniteVisualizationMenuCommands::IsPopulated() const
```

AST · строки 59–62

```
61 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014534"></a>

## FNaniteVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 65 · prototype

```
void FNaniteVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014387)

<a id="sym-1014535"></a>

## FNaniteVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 66 · prototype

```
bool FNaniteVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FNaniteVisualizationType Type) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014389)

<a id="sym-1014536"></a>

## FNaniteVisualizationMenuCommands::ChangeNaniteVisualizationMode

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 68 · prototype

```
void FNaniteVisualizationMenuCommands::ChangeNaniteVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014393)

<a id="sym-1014537"></a>

## FNaniteVisualizationMenuCommands::IsNaniteVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/NaniteVisualizationMenuCommands.h, строка 69 · prototype

```
bool FNaniteVisualizationMenuCommands::IsNaniteVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014394)

<a id="sym-1014538"></a>

## FRayTracingDebugVisualizationMenuCommands::FVisualizationRecord::FVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 38 · function

```
FRayTracingDebugVisualizationMenuCommands::FVisualizationRecord::FVisualizationRecord()
```

AST · строки 38–43

```
39 Инициализирует — : Name() , Command() , Type(FVisualizationType::Overview)
42 Пустое тело функции.
```

<a id="sym-1014539"></a>

## FRayTracingDebugVisualizationMenuCommands::FRayTracingDebugVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 49 · prototype

```
UE_API FRayTracingDebugVisualizationMenuCommands::FRayTracingDebugVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014540"></a>

## FRayTracingDebugVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 51 · prototype

```
UE_API TCommandConstIterator FRayTracingDebugVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014401)

<a id="sym-1014541"></a>

## FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 53 · prototype

```
UE_API void FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014397)

<a id="sym-1014542"></a>

## FRayTracingDebugVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 55 · prototype

```
UE_API void FRayTracingDebugVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014402)

<a id="sym-1014543"></a>

## FRayTracingDebugVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 57 · prototype

```
UE_API void FRayTracingDebugVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014403)

<a id="sym-1014544"></a>

## FRayTracingDebugVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 59 · function

```
bool FRayTracingDebugVisualizationMenuCommands::IsPopulated() const
```

AST · строки 59–62

```
61 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014545"></a>

## FRayTracingDebugVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 65 · prototype

```
void FRayTracingDebugVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014396)

<a id="sym-1014546"></a>

## FRayTracingDebugVisualizationMenuCommands::AddCommandTypeToSection

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 67 · prototype

```
bool FRayTracingDebugVisualizationMenuCommands::AddCommandTypeToSection(FToolMenuSection & InSection,const FVisualizationType Type) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014398)

<a id="sym-1014547"></a>

## FRayTracingDebugVisualizationMenuCommands::AddLayersSection

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 68 · prototype

```
bool FRayTracingDebugVisualizationMenuCommands::AddLayersSection(UToolMenu & InMenu) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014399)

<a id="sym-1014548"></a>

## FRayTracingDebugVisualizationMenuCommands::AddOptionsSection

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 69 · prototype

```
bool FRayTracingDebugVisualizationMenuCommands::AddOptionsSection(UToolMenu & InMenu) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014400)

<a id="sym-1014549"></a>

## FRayTracingDebugVisualizationMenuCommands::ChangeRayTracingDebugVisualizationMode

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 71 · prototype

```
void FRayTracingDebugVisualizationMenuCommands::ChangeRayTracingDebugVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014413)

<a id="sym-1014550"></a>

## FRayTracingDebugVisualizationMenuCommands::IsRayTracingDebugVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/RayTracingDebugVisualizationMenuCommands.h, строка 72 · prototype

```
bool FRayTracingDebugVisualizationMenuCommands::IsRayTracingDebugVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014414)

<a id="sym-1014551"></a>

## FShowFlagFilter::FGroupedShowFlagIndices::FGroupedShowFlagIndices

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 26 · function

```
FShowFlagFilter::FGroupedShowFlagIndices::FGroupedShowFlagIndices()
```

AST · строки 26–29

```
27 Инициализирует — : GroupedIndices{}
28 Пустое тело функции.
```

<a id="sym-1014552"></a>

## FShowFlagFilter::FGroupedShowFlagIndices::operator []

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 31 · function

```
TArray<uint32> & FShowFlagFilter::FGroupedShowFlagIndices::operator [](EShowFlagGroup Group)
```

Возвращает результат индексирования GroupedIndices значением Group. Проверка допустимости индекса внутри оператора [] зависит от типа GroupedIndices.

Границы Ctags · строки 31–34

```
33 Возвращает GroupedIndices[Group]
```

<a id="sym-1014553"></a>

## FShowFlagFilter::FGroupedShowFlagIndices::operator []

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 36 · function

```
const TArray<uint32> & FShowFlagFilter::FGroupedShowFlagIndices::operator [](EShowFlagGroup Group) const
```

Возвращает результат индексирования GroupedIndices значением Group. Проверка допустимости индекса внутри оператора [] зависит от типа GroupedIndices.

Границы Ctags · строки 36–39

```
38 Возвращает GroupedIndices[Group]
```

<a id="sym-1014554"></a>

## FShowFlagFilter::FGroupedShowFlagIndices::ClearAll

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 41 · function

```
void FShowFlagFilter::FGroupedShowFlagIndices::ClearAll()
```

AST · строки 41–47

```
43 Цикл — for ( int32 Index = 0; Index < SFG_Max; ++Index )
45   Вызывает GroupedIndices[Index].Empty()
```

<a id="sym-1014555"></a>

## FShowFlagFilter::FGroupedShowFlagIndices::TotalIndices

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 49 · function

```
int32 FShowFlagFilter::FGroupedShowFlagIndices::TotalIndices() const
```

AST · строки 49–59

```
51 Объявляет — int32 Count = 0;
53 Цикл — for (int32 Index = 0; Index < SFG_Max; ++Index)
55   Обновляет Count операцией += с GroupedIndices[Index].Num()
58 Возвращает Count
```

<a id="sym-1014556"></a>

## FShowFlagFilter::FShowFlagFilter

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 65 · prototype

```
UE_API FShowFlagFilter::FShowFlagFilter(EDefaultMode InDefaultMode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014417)

<a id="sym-1014557"></a>

## FShowFlagFilter::IncludeFlag

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 73 · prototype

```
UE_API FShowFlagFilter & FShowFlagFilter::IncludeFlag(FEngineShowFlags::EShowFlag Flag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014421)

Комментарий исходника

```
Operations (earlier = higher priority):
- Include all explicitly included flags.
- Exclude all explicitly excluded flags.
- Include all flags in the include groups.
- Exclude all flags in the exclude groups.
- Include or exclude remaining flags depending on the default mode.
```

<a id="sym-1014558"></a>

## FShowFlagFilter::ExcludeFlag

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 74 · prototype

```
UE_API FShowFlagFilter & FShowFlagFilter::ExcludeFlag(FEngineShowFlags::EShowFlag Flag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014422)

<a id="sym-1014559"></a>

## FShowFlagFilter::IncludeGroup

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 75 · prototype

```
UE_API FShowFlagFilter & FShowFlagFilter::IncludeGroup(EShowFlagGroup Group)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014423)

<a id="sym-1014560"></a>

## FShowFlagFilter::ExcludeGroup

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 76 · prototype

```
UE_API FShowFlagFilter & FShowFlagFilter::ExcludeGroup(EShowFlagGroup Group)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014424)

<a id="sym-1014561"></a>

## FShowFlagFilter::GetFilteredIndices

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 78 · prototype

```
UE_API const FGroupedShowFlagIndices & FShowFlagFilter::GetFilteredIndices(bool bForceRebuild=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1014562"></a>

## FShowFlagFilter::ShouldIncludeFlag

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 81 · prototype

```
UE_API bool FShowFlagFilter::ShouldIncludeFlag(const FShowFlagData & Flag) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014420)

<a id="sym-1014563"></a>

## FShowFlagFilter::RebuildIndexArray

Source/Editor/CommonMenuExtensions/Public/ShowFlagFilter.h, строка 82 · prototype

```
UE_API void FShowFlagFilter::RebuildIndexArray() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014419)

<a id="sym-1014564"></a>

## FShowFlagMenuCommands::FShowFlagCommand::FShowFlagCommand

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 38 · function

```
FShowFlagMenuCommands::FShowFlagCommand::FShowFlagCommand(FEngineShowFlags::EShowFlag InFlagIndex,const TSharedPtr<FUICommandInfo> & InShowMenuItem,const FText & InLabelOverride)
```

AST · строки 38–43

```
39 Инициализирует — : FlagIndex(InFlagIndex), ShowMenuItem(InShowMenuItem), LabelOverride(InLabelOverride)
42 Пустое тело функции.
```

<a id="sym-1014565"></a>

## FShowFlagMenuCommands::FShowFlagCommand::FShowFlagCommand

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 45 · function

```
FShowFlagMenuCommands::FShowFlagCommand::FShowFlagCommand(FEngineShowFlags::EShowFlag InFlagIndex,const TSharedPtr<FUICommandInfo> & InShowMenuItem)
```

AST · строки 45–50

```
46 Инициализирует — : FlagIndex(InFlagIndex), ShowMenuItem(InShowMenuItem), LabelOverride()
49 Пустое тело функции.
```

<a id="sym-1014566"></a>

## FShowFlagMenuCommands::FShowFlagMenuCommands

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 53 · prototype

```
UE_API FShowFlagMenuCommands::FShowFlagMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014567"></a>

## FShowFlagMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 55 · prototype

```
UE_API void FShowFlagMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014435)

<a id="sym-1014568"></a>

## FShowFlagMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 57 · prototype

```
UE_API void FShowFlagMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014439)

<a id="sym-1014569"></a>

## FShowFlagMenuCommands::BuildShowFlagsMenu

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 58 · prototype

```
UE_API void FShowFlagMenuCommands::BuildShowFlagsMenu(UToolMenu * Menu,const FShowFlagFilter & Filter=FShowFlagFilter (FShowFlagFilter::IncludeAllFlagsByDefault)) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014428)

<a id="sym-1014570"></a>

## FShowFlagMenuCommands::PopulateCommonShowFlagsSection

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 60 · prototype

```
UE_API void FShowFlagMenuCommands::PopulateCommonShowFlagsSection(FToolMenuSection & Section,const FShowFlagFilter & Filter=FShowFlagFilter (FShowFlagFilter::IncludeAllFlagsByDefault)) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014429)

<a id="sym-1014571"></a>

## FShowFlagMenuCommands::PopulateAllShowFlagsSection

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 63 · prototype

```
UE_API void FShowFlagMenuCommands::PopulateAllShowFlagsSection(FToolMenuSection & Section,const FShowFlagFilter & Filter=FShowFlagFilter (FShowFlagFilter::IncludeAllFlagsByDefault)) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014430)

<a id="sym-1014572"></a>

## FShowFlagMenuCommands::GetCommands

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 67 · prototype

```
UE_API const TArray<FShowFlagCommand> & FShowFlagMenuCommands::GetCommands() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1014573"></a>

## FShowFlagMenuCommands::FindCommandForFlag

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 68 · prototype

```
UE_API TSharedPtr<const FUICommandInfo> FShowFlagMenuCommands::FindCommandForFlag(FEngineShowFlags::EShowFlag FlagIndex) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014432)

<a id="sym-1014574"></a>

## FShowFlagMenuCommands::StaticCreateShowFlagsSubMenu

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 71 · prototype

```
void FShowFlagMenuCommands::StaticCreateShowFlagsSubMenu(UToolMenu * Menu,TArray<uint32> FlagIndices,int32 EntryOffset)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014437)

<a id="sym-1014575"></a>

## FShowFlagMenuCommands::ToggleShowFlag

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 72 · prototype

```
void FShowFlagMenuCommands::ToggleShowFlag(TWeakPtr<FEditorViewportClient> WeakClient,FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014440)

<a id="sym-1014576"></a>

## FShowFlagMenuCommands::IsShowFlagEnabled

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 73 · prototype

```
bool FShowFlagMenuCommands::IsShowFlagEnabled(TWeakPtr<FEditorViewportClient> WeakClient,FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014441)

<a id="sym-1014577"></a>

## FShowFlagMenuCommands::GetShowFlagIcon

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 75 · prototype

```
FSlateIcon FShowFlagMenuCommands::GetShowFlagIcon(const FShowFlagData & Flag) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014438)

<a id="sym-1014578"></a>

## FShowFlagMenuCommands::CreateShowFlagCommands

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 77 · prototype

```
void FShowFlagMenuCommands::CreateShowFlagCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014436)

<a id="sym-1014579"></a>

## FShowFlagMenuCommands::UpdateCustomShowFlags

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 78 · prototype

```
void FShowFlagMenuCommands::UpdateCustomShowFlags() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014427)

<a id="sym-1014580"></a>

## FShowFlagMenuCommands::CreateSubMenuIfRequired

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 79 · prototype

```
void FShowFlagMenuCommands::CreateSubMenuIfRequired(FToolMenuSection & Section,const FShowFlagFilter & Filter,EShowFlagGroup Group,const FName SubMenuName,const FText & MenuLabel,const FText & ToolTip,const FName IconName) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014433)

<a id="sym-1014581"></a>

## FShowFlagMenuCommands::CreateShowFlagsSubMenu

Source/Editor/CommonMenuExtensions/Public/ShowFlagMenuCommands.h, строка 80 · prototype

```
void FShowFlagMenuCommands::CreateShowFlagsSubMenu(UToolMenu * Menu,TArray<uint32> MenuCommands,int32 EntryOffset) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014434)

<a id="sym-1014582"></a>

## FSubstrateVisualizationMenuCommands::FSubstrateVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 36 · prototype

```
UE_API FSubstrateVisualizationMenuCommands::FSubstrateVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014583"></a>

## FSubstrateVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 38 · prototype

```
UE_API TCommandConstIterator FSubstrateVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014446)

<a id="sym-1014584"></a>

## FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 40 · prototype

```
UE_API void FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014444)

<a id="sym-1014585"></a>

## FSubstrateVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 42 · prototype

```
UE_API void FSubstrateVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014447)

<a id="sym-1014586"></a>

## FSubstrateVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 44 · prototype

```
UE_API void FSubstrateVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014448)

<a id="sym-1014587"></a>

## FSubstrateVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 46 · function

```
bool FSubstrateVisualizationMenuCommands::IsPopulated() const
```

AST · строки 46–49

```
48 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014588"></a>

## FSubstrateVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 52 · prototype

```
void FSubstrateVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014443)

<a id="sym-1014589"></a>

## FSubstrateVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 53 · prototype

```
bool FSubstrateVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FSubstrateViewMode ViewMode) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014445)

<a id="sym-1014590"></a>

## FSubstrateVisualizationMenuCommands::ChangeSubstrateVisualizationMode

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 55 · prototype

```
void FSubstrateVisualizationMenuCommands::ChangeSubstrateVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014449)

<a id="sym-1014591"></a>

## FSubstrateVisualizationMenuCommands::IsSubstrateVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/SubstrateVisualizationMenuCommands.h, строка 56 · prototype

```
bool FSubstrateVisualizationMenuCommands::IsSubstrateVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014450)

<a id="sym-1014592"></a>

## FVirtualShadowMapVisualizationMenuCommands::FVirtualShadowMapVisualizationRecord::FVirtualShadowMapVisualizationRecord

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 38 · function

```
FVirtualShadowMapVisualizationMenuCommands::FVirtualShadowMapVisualizationRecord::FVirtualShadowMapVisualizationRecord()
```

AST · строки 38–43

```
39 Инициализирует — : Name() , Command() , Type(FVirtualShadowMapVisualizationType::Standard)
42 Пустое тело функции.
```

<a id="sym-1014593"></a>

## FVirtualShadowMapVisualizationMenuCommands::FVirtualShadowMapVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 49 · prototype

```
UE_API FVirtualShadowMapVisualizationMenuCommands::FVirtualShadowMapVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014594"></a>

## FVirtualShadowMapVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 51 · prototype

```
UE_API TCommandConstIterator FVirtualShadowMapVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014455)

<a id="sym-1014595"></a>

## FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 53 · prototype

```
UE_API void FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014453)

<a id="sym-1014596"></a>

## FVirtualShadowMapVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 55 · prototype

```
UE_API void FVirtualShadowMapVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014456)

<a id="sym-1014597"></a>

## FVirtualShadowMapVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 57 · prototype

```
UE_API void FVirtualShadowMapVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014457)

<a id="sym-1014598"></a>

## FVirtualShadowMapVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 59 · function

```
bool FVirtualShadowMapVisualizationMenuCommands::IsPopulated() const
```

AST · строки 59–62

```
61 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014599"></a>

## FVirtualShadowMapVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 65 · prototype

```
void FVirtualShadowMapVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014452)

<a id="sym-1014600"></a>

## FVirtualShadowMapVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 66 · prototype

```
bool FVirtualShadowMapVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FVirtualShadowMapVisualizationType Type,bool bSeparatorBefore=false) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014454)

<a id="sym-1014601"></a>

## FVirtualShadowMapVisualizationMenuCommands::ChangeVirtualShadowMapVisualizationMode

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 68 · prototype

```
void FVirtualShadowMapVisualizationMenuCommands::ChangeVirtualShadowMapVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014463)

<a id="sym-1014602"></a>

## FVirtualShadowMapVisualizationMenuCommands::IsVirtualShadowMapVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/VirtualShadowMapVisualizationMenuCommands.h, строка 69 · prototype

```
bool FVirtualShadowMapVisualizationMenuCommands::IsVirtualShadowMapVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014464)

<a id="sym-1014603"></a>

## FVirtualTextureVisualizationMenuCommands::FVirtualTextureVisualizationMenuCommands

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 34 · prototype

```
UE_API FVirtualTextureVisualizationMenuCommands::FVirtualTextureVisualizationMenuCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1014604"></a>

## FVirtualTextureVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 36 · prototype

```
UE_API TCommandConstIterator FVirtualTextureVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014469)

<a id="sym-1014605"></a>

## FVirtualTextureVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 38 · prototype

```
UE_API void FVirtualTextureVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014467)

<a id="sym-1014606"></a>

## FVirtualTextureVisualizationMenuCommands::RegisterCommands

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 40 · prototype

```
UE_API void FVirtualTextureVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014470)

<a id="sym-1014607"></a>

## FVirtualTextureVisualizationMenuCommands::BindCommands

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 42 · prototype

```
UE_API void FVirtualTextureVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014471)

<a id="sym-1014608"></a>

## FVirtualTextureVisualizationMenuCommands::IsPopulated

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 44 · function

```
bool FVirtualTextureVisualizationMenuCommands::IsPopulated() const
```

AST · строки 44–47

```
46 Возвращает CommandMap.Num() > 0
```

<a id="sym-1014609"></a>

## FVirtualTextureVisualizationMenuCommands::BuildCommandMap

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 50 · prototype

```
void FVirtualTextureVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014466)

<a id="sym-1014610"></a>

## FVirtualTextureVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 51 · prototype

```
bool FVirtualTextureVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const EVirtualTextureVisualizationMode ModeID) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014468)

<a id="sym-1014611"></a>

## FVirtualTextureVisualizationMenuCommands::ChangeVisualizationMode

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 53 · prototype

```
void FVirtualTextureVisualizationMenuCommands::ChangeVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014472)

<a id="sym-1014612"></a>

## FVirtualTextureVisualizationMenuCommands::IsVisualizationModeSelected

Source/Editor/CommonMenuExtensions/Public/VirtualTextureVisualizationMenuCommands.h, строка 54 · prototype

```
bool FVirtualTextureVisualizationMenuCommands::IsVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014473)

<a id="sym-1014613"></a>

## IMPLEMENT_MODULE

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FComponentVisualizersModule,ComponentVisualizers)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1014614"></a>

## FComponentVisualizersModule::StartupModule

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 48 · function

```
void FComponentVisualizersModule::StartupModule()
```

AST · строки 48–67

```
50 Вызывает RegisterComponentVisualizer(UPointLightComponent::StaticClass()->GetFName(), MakeShareable(new FPointLightComponentVisualizer))
51 Вызывает RegisterComponentVisualizer(USpotLightComponent::StaticClass()->GetFName(), MakeShareable(new FSpotLightComponentVisualizer))
52 Вызывает RegisterComponentVisualizer(URectLightComponent::StaticClass()->GetFName(), MakeShareable(new FRectLightComponentVisualizer))
53 Вызывает RegisterComponentVisualizer(UAudioComponent::StaticClass()->GetFName(), MakeShareable(new FAudioComponentVisualizer))
54 Вызывает RegisterComponentVisualizer(UForceFeedbackComponent::StaticClass()->GetFName(), MakeShareable(new FForceFeedbackComponentVisualizer))
55 Вызывает RegisterComponentVisualizer(URadialForceComponent::StaticClass()->GetFName(), MakeShareable(new FRadialForceComponentVisualizer))
56 Вызывает RegisterComponentVisualizer(UPhysicsConstraintComponent::StaticClass()->GetFName(), MakeShareable(new FConstraintComponentVisualizer))
57 Вызывает RegisterComponentVisualizer(UPhysicalAnimationComponent::StaticClass()->GetFName(), MakeShareable(new FPhysicsAnimationComponentVisualizer))
58 Вызывает RegisterComponentVisualizer(USpringArmComponent::StaticClass()->GetFName(), MakeShareable(new FSpringArmComponentVisualizer))
59 Вызывает RegisterComponentVisualizer(USplineComponent::StaticClass()->GetFName(), MakeShareable(new FSplineComponentVisualizer))
60 Вызывает RegisterComponentVisualizer(USplineMeshComponent::StaticClass()->GetFName(), MakeShareable(new FSplineMeshComponentVisualizer))
61 Вызывает RegisterComponentVisualizer(UPawnSensingComponent::StaticClass()->GetFName(), MakeShareable(new FSensingComponentVisualizer))
62 Вызывает RegisterComponentVisualizer(UPhysicsSpringComponent::StaticClass()->GetFName(), MakeShareable(new FSpringComponentVisualizer))
63 Вызывает RegisterComponentVisualizer(UDecalComponent::StaticClass()->GetFName(), MakeShareable(new FDecalComponentVisualizer))
64 Вызывает RegisterComponentVisualizer(UStereoLayerComponent::StaticClass()->GetFName(), MakeShareable(new FStereoLayerComponentVisualizer))
65 Вызывает RegisterComponentVisualizer(UWorldPartitionStreamingSourceComponent::StaticClass()->GetFName(), MakeShareable(new FWorldPartitionStreamingSourceComponentVisualizer))
66 Вызывает RegisterComponentVisualizer(ULocalFogVolumeComponent::StaticClass()->GetFName(), MakeShareable(new FLocalFogVolumeComponentVisualizer))
```

<a id="sym-1014615"></a>

## FComponentVisualizersModule::ShutdownModule

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 69 · function

```
void FComponentVisualizersModule::ShutdownModule()
```

AST · строки 69–79

```
71 Если (GUnrealEd != NULL)
74   Перебор — for(FName ClassName : RegisteredComponentClassNames)
76     Вызывает GUnrealEd->UnregisterComponentVisualizer(ClassName)
```

<a id="sym-1014616"></a>

## FComponentVisualizersModule::RegisterComponentVisualizer

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 81 · function

```
void FComponentVisualizersModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

AST · строки 81–94

```
83 Если (GUnrealEd != NULL)
85   Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
88 Вызывает RegisteredComponentClassNames.Add(ComponentClassName)
90 Если (Visualizer.IsValid())
92   Вызывает Visualizer->OnRegister()
```

<a id="sym-1014617"></a>

## FComponentVisualizersModule::MuteComponentVisualizer

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 96 · function

```
void FComponentVisualizersModule::MuteComponentVisualizer(FName ComponentClassName)
```

AST · строки 96–112

```
98 Если (!GUnrealEd || !RegisteredComponentClassNames.Contains(ComponentClassName) || MutedComponentVisualizers.Contains(ComponentClassName))
100   Завершает вызов без значения
103 Если (const TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(ComponentClassName))
106   Вызывает GUnrealEd->UnregisterComponentVisualizer(ComponentClassName)
107   Вызывает RegisteredComponentClassNames.Remove(ComponentClassName)
110   Вызывает MutedComponentVisualizers.Add(ComponentClassName, Visualizer)
```

<a id="sym-1014618"></a>

## FComponentVisualizersModule::UnmuteComponentVisualizer

Source/Editor/ComponentVisualizers/Private/ComponentVisualizers.cpp, строка 114 · function

```
void FComponentVisualizersModule::UnmuteComponentVisualizer(FName ComponentClassName)
```

AST · строки 114–132

```
116 Если (!GUnrealEd || RegisteredComponentClassNames.Contains(ComponentClassName) || !MutedComponentVisualizers.Contains(ComponentClassName))
118   Завершает вызов без значения
121 Если (const TSharedPtr<FComponentVisualizer>* VisualizerPtr = MutedComponentVisualizers.Find(ComponentClassName))
123   Объявляет — const TSharedPtr<FComponentVisualizer> Visualizer = *VisualizerPtr;
126   Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
127   Вызывает RegisteredComponentClassNames.Add(ComponentClassName)
130   Вызывает MutedComponentVisualizers.Remove(ComponentClassName)
```

<a id="sym-1014619"></a>

## FConstraintComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/ConstraintComponentVisualizer.cpp, строка 23 · function

```
void FConstraintComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 23–90

```
25 Объявляет — const UPhysicsConstraintComponent* ConstraintComp = Cast<const UPhysicsConstraintComponent>(Component);
26 Если (ConstraintComp != NULL)
28   Объявляет — const FConstraintInstance& Instance = ConstraintComp->ConstraintInstance;
30   Объявляет — FTransform Con1Frame, Con2Frame;
33   Если (Instance.IsValidConstraintInstance())
35     Объявляет — FTransform BodyTransform1 = ConstraintComp->GetBodyTransform(EConstraintFrame::Frame1);
36     Объявляет — FTransform BodyTransform2 = ConstraintComp->GetBodyTransform(EConstraintFrame::Frame2);
37     Вызывает BodyTransform1.RemoveScaling()
38     Вызывает BodyTransform2.RemoveScaling()
40     Записывает в Con1Frame значение Instance.GetRefFrame(EConstraintFrame::Frame1)
41     Записывает в Con2Frame значение Instance.GetRefFrame(EConstraintFrame::Frame2)
43     Объявляет — const float LastKnownScale = Instance.GetLastKnownScale();
45     Если (ConstraintComp->GetPhysicsObject(EConstraintFrame::Frame1))
47       Вызывает Con1Frame.ScaleTranslation(LastKnownScale)
51     Вызывает Con2Frame.SetScale3D(Con2Frame.GetScale3D() * LastKnownScale)
53     Если (ConstraintComp->GetPhysicsObject(EConstraintFrame::Frame2))
55       Вызывает Con2Frame.ScaleTranslation(LastKnownScale)
58     Обновляет Con1Frame операцией *= с BodyTransform1
59     Обновляет Con2Frame операцией *= с BodyTransform2
62   Иначе
64     Записывает в Con1Frame значение ConstraintComp->GetComponentTransform()
65     Вызывает Con1Frame.RemoveScaling()
66     Записывает в Con2Frame значение ConstraintComp->GetComponentTransform()
67     Вызывает Con2Frame.SetRotation(Con2Frame.GetRotation() * ConstraintComp->ConstraintInstance.AngularRotationOffset.Quaternion())
68     Вызывает Con1Frame.RemoveScaling()
71   Объявляет — FBox Body1Box = ConstraintComp->GetBodyBox(EConstraintFrame::Frame1);
72   Объявляет — FBox Body2Box = ConstraintComp->GetBodyBox(EConstraintFrame::Frame2);
75   Вызывает Instance.DrawConstraint(PDI, 1.f, 1.f, true, true, Con1Frame, Con2Frame, false, false)
78   Если (Body1Box.IsValid)
80     Вызывает PDI->DrawLine( Con1Frame.GetTranslation(), Body1Box.GetCenter(), JointFrame1Color, SDPG_World )
81     Вызывает DrawWireBox(PDI, Body1Box, JointFrame1Color, SDPG_World )
84   Если (Body2Box.IsValid)
86     Вызывает PDI->DrawLine( Con2Frame.GetTranslation(), Body2Box.GetCenter(), JointFrame2Color, SDPG_World )
87     Вызывает DrawWireBox(PDI, Body2Box, JointFrame2Color, SDPG_World )
```

<a id="sym-1014620"></a>

## FDecalComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/DecalComponentVisualizer.cpp, строка 17 · function

```
void FDecalComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 17–28

```
19 Объявляет — const UDecalComponent* DecalComponent = Cast<const UDecalComponent>(Component);
20 Если (DecalComponent)
22   Объявляет — const FMatrix LocalToWorld = DecalComponent->GetComponentTransform().ToMatrixWithScale();
24   Объявляет — const FLinearColor DrawColor = FColor(0, 157, 0, 255);
26   Вызывает DrawOrientedWireBox(PDI, LocalToWorld.GetOrigin(), LocalToWorld.GetScaledAxis( EAxis::X ), LocalToWorld.GetScaledAxis( EAxis::Y ), LocalToWorld.GetScaledAxis( EAxis::Z ), DecalComponent->DecalSize, DrawColor, SDPG_World)
```

<a id="sym-1014621"></a>

## FLocalFogVolumeComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/LocalFogVolumeComponentVisualizer.cpp, строка 10 · function

```
void FLocalFogVolumeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 10–26

```
12 Если (View->Family->EngineShowFlags.CompositeEditorPrimitives)
14   Объявляет — const ULocalFogVolumeComponent* LocalFogVolume = Cast<const ULocalFogVolumeComponent>(Component);
15   Если (LocalFogVolume != NULL)
17     Объявляет — FTransform LocalFogVolumeTransform = LocalFogVolume->GetComponentTransform();
19     Объявляет — const float MaximumAxisScale = LocalFogVolumeTransform.GetMaximumAxisScale() * ULocalFogVolumeComponent::GetBaseVolumeSize();
20     Вызывает LocalFogVolumeTransform.SetScale3D(FVector(MaximumAxisScale, MaximumAxisScale, MaximumAxisScale))
23     Вызывает DrawWireSphereAutoSides(PDI, LocalFogVolumeTransform, FColor(200, 255, 255), 1.0f, SDPG_World)
```

<a id="sym-1014622"></a>

## AManipulator::AManipulator

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 23 · function

```
AManipulator::AManipulator()
```

AST · строки 23–57

```
24 Инициализирует — : Super()
26 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> MeshRef(TEXT("/Engine/VREditor/TransformGizmo/SM_Sequencer_Node"));
27 Объявляет — UStaticMesh* StaticMesh = MeshRef.Object;
28 Вызывает check(StaticMesh != nullptr)
30 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MaterialRef(TEXT("/Engine/VREditor/TransformGizmo/Main"));
31 Объявляет — UMaterial* Material = MaterialRef.Object;
32 Вызывает check(Material != nullptr)
34 Объявляет — const bool bTransient = true;
35 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"), bTransient);
36 Вызывает check(SceneComponent != nullptr)
37 Записывает в this->RootComponent значение SceneComponent
39 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("KeyMesh"))
40 Вызывает StaticMeshComponent->SetCanEverAffectNavigation(false)
41 Вызывает StaticMeshComponent->SetMobility(EComponentMobility::Movable)
42 Вызывает StaticMeshComponent->SetupAttachment(RootComponent)
43 Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
44 Вызывает StaticMeshComponent->CreateAndSetMaterialInstanceDynamicFromMaterial(0, Material)
46 Вызывает StaticMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
47 Вызывает StaticMeshComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
48 Вызывает StaticMeshComponent->SetCollisionResponseToChannel(ECC_Visibility, ECR_Block)
50 Вызывает StaticMeshComponent->SetGenerateOverlapEvents(false)
51 Записывает в StaticMeshComponent->bCastDynamicShadow значение false
52 Записывает в StaticMeshComponent->bCastStaticShadow значение false
53 Записывает в StaticMeshComponent->bAffectDistanceFieldLighting значение false
54 Записывает в StaticMeshComponent->bAffectDynamicIndirectLighting значение false
56 Записывает в AssociatedComponent значение nullptr
```

<a id="sym-1014623"></a>

## AManipulator::PostEditMove

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 59 · function

```
void AManipulator::PostEditMove(bool bFinished)
```

AST · строки 59–68

```
61 Вызывает Super::PostEditMove(bFinished)
63 Если (AssociatedComponent != nullptr)
65   Объявляет — const FTransform& Transform = GetActorTransform();
66   Вызывает AssociatedComponent->SetWorldTransform(Transform)
```

<a id="sym-1014624"></a>

## AManipulator::IsEditorOnly

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 70 · function

```
bool AManipulator::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-1014625"></a>

## AManipulator::OnPressed

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 75 · function

```
void AManipulator::OnPressed(UViewportInteractor * Interactor,const FHitResult & InHitResult,bool & bOutResultedInDrag)
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-1014626"></a>

## AManipulator::OnHover

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 80 · function

```
void AManipulator::OnHover(UViewportInteractor * Interactor)
```

AST · строки 80–83

```
81 Пустое тело функции.
```

<a id="sym-1014627"></a>

## AManipulator::OnHoverEnter

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 85 · function

```
void AManipulator::OnHoverEnter(UViewportInteractor * Interactor,const FHitResult & InHitResult)
```

AST · строки 85–88

```
86 Пустое тело функции.
```

<a id="sym-1014628"></a>

## AManipulator::OnHoverLeave

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 90 · function

```
void AManipulator::OnHoverLeave(UViewportInteractor * Interactor,const UActorComponent * NewComponent)
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-1014629"></a>

## AManipulator::OnDragRelease

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 95 · function

```
void AManipulator::OnDragRelease(UViewportInteractor * Interactor)
```

AST · строки 95–98

```
96 Пустое тело функции.
```

<a id="sym-1014630"></a>

## AManipulator::SetAssociatedComponent

Source/Editor/ComponentVisualizers/Private/Manipulator.cpp, строка 100 · function

```
void AManipulator::SetAssociatedComponent(USceneComponent * SceneComponent)
```

AST · строки 100–109

```
102 Записывает в AssociatedComponent значение SceneComponent
105 Если (AssociatedComponent != nullptr)
107   Вызывает SetActorTransform(AssociatedComponent->GetComponentToWorld())
```

<a id="sym-1014631"></a>

## FPhysicsAnimationComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/PhysicalAnimationComponentVisualizer.cpp, строка 9 · function

```
void FPhysicsAnimationComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 9–15

```
11 Если (const UPhysicalAnimationComponent* PhysAnimComp = Cast<const UPhysicalAnimationComponent>(Component))
13   Вызывает PhysAnimComp->DebugDraw(PDI)
```

<a id="sym-1014632"></a>

## FPointLightComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 27 · function

```
void FPointLightComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 27–50

```
29 Если (View->Family->EngineShowFlags.LightRadius)
31   Объявляет — const UPointLightComponent* PointLightComp = Cast<const UPointLightComponent>(Component);
32   Если (PointLightComp != NULL)
34     Объявляет — FTransform LightTM = PointLightComp->GetComponentTransform();
35     Вызывает LightTM.RemoveScaling()
38     Вызывает DrawWireSphereAutoSides(PDI, LightTM, FColor(200, 255, 255), PointLightComp->AttenuationRadius, SDPG_World)
41     Вызывает DrawWireCapsule(PDI, LightTM.GetTranslation(), LightTM.GetUnitAxis( EAxis::X ), LightTM.GetUnitAxis( EAxis::Y ), LightTM.GetUnitAxis( EAxis::Z ), FColor(231, 239, 0, 255), PointLightComp->SourceRadius, 0.5f * PointLightComp->SourceLength + PointLightComp->SourceRadius, 25, SDPG_World)
44     Если (PointLightComp->IESTexture)
46       Вызывает LightProfileVisualizer.DrawVisualization( PointLightComp->IESTexture, LightTM, View, PDI )
```

<a id="sym-1014633"></a>

## TextureLightProfileVisualizerImpl::FilterLightProfile

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 63 · function

```
float TextureLightProfileVisualizerImpl::FilterLightProfile(const FTextureLightProfileData & TextureLightProfileData,const float X,const float Y)
```

AST · строки 63–91

```
65 Объявляет — const int32 SizeX = TextureLightProfileData.SizeX;
66 Объявляет — const int32 SizeY = TextureLightProfileData.SizeY;
67 Объявляет — const int32 BytesPerPixel = TextureLightProfileData.BytesPerPixel;
70 Объявляет — float UnNormalizedX = FMath::Clamp(X * static_cast<float>(SizeX), 0.0f, static_cast<float>(SizeX - 1));
71 Объявляет — float UnNormalizedY = FMath::Clamp(Y * static_cast<float>(SizeY), 0.0f,static_cast<float>(SizeY - 1));
73 Объявляет — int32 X0 = (uint32)UnNormalizedX;
74 Объявляет — int32 X1 = FMath::Min(X0 + 1, SizeX - 1);
76 Объявляет — int32 Y0 = (uint32)UnNormalizedY;
77 Объявляет — int32 Y1 = FMath::Min(Y0 + 1, SizeY - 1);
79 Объявляет — float XFraction = UnNormalizedX - static_cast<float>(X0);
80 Объявляет — float YFraction = UnNormalizedY - static_cast<float>(Y0);
82 Объявляет — float V00 = reinterpret_cast<const FFloat16*>(&TextureLightProfileData.Data[ (Y0 * SizeX * BytesPerPixel) + (X0 * BytesPerPixel) ])->GetFloat();
83 Объявляет — float V10 = reinterpret_cast<const FFloat16*>(&TextureLightProfileData.Data[ (Y1 * SizeX * BytesPerPixel) + (X0 * BytesPerPixel) ])->GetFloat();
84 Объявляет — float V01 = reinterpret_cast<const FFloat16*>(&TextureLightProfileData.Data[ (Y0 * SizeX * BytesPerPixel) + (X1 * BytesPerPixel) ])->GetFloat();
85 Объявляет — float V11 = reinterpret_cast<const FFloat16*>(&TextureLightProfileData.Data[ (Y1 * SizeX * BytesPerPixel) + (X1 * BytesPerPixel) ])->GetFloat();
87 Объявляет — float V0 = FMath::Lerp(V00, V10, YFraction);
88 Объявляет — float V1 = FMath::Lerp(V01, V11, YFraction);
90 Возвращает FMath::Lerp(V0, V1, XFraction)
```

<a id="sym-1014634"></a>

## TextureLightProfileVisualizerImpl::ComputeLightProfileMultiplier

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 93 · function

```
float TextureLightProfileVisualizerImpl::ComputeLightProfileMultiplier(const FTextureLightProfileData & TextureLightProfileData,FVector WorldPosition,FVector LightPosition,FVector LightDirection,FTransform InvLightTransform)
```

AST · строки 93–109

```
95 Объявляет — FVector ToLight = (LightPosition - WorldPosition).GetSafeNormal();
96 Объявляет — FVector LocalToLight = InvLightTransform.TransformVector( ToLight );
99 Объявляет — double DotProd = FVector::DotProduct(ToLight, LightDirection);
101 Объявляет — float Angle = (float)FMath::Asin(DotProd);
103 Объявляет — float NormAngle = Angle / UE_PI + 0.5f;
105 Объявляет — float TangentAngle = (float)FMath::Atan2( -LocalToLight.Z, -LocalToLight.Y );
106 Объявляет — float NormTangentAngle = (TangentAngle / (UE_PI * 2.f) + 0.5f);
108 Возвращает FilterLightProfile( TextureLightProfileData, NormAngle, NormTangentAngle )
```

<a id="sym-1014635"></a>

## TextureLightProfileVisualizerImpl::FPolarCoordinates::FPolarCoordinates

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 116 · prototype

```
TextureLightProfileVisualizerImpl::FPolarCoordinates::FPolarCoordinates()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1014636"></a>

## TextureLightProfileVisualizerImpl::FPolarCoordinates::FPolarCoordinates

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 118 · function

```
TextureLightProfileVisualizerImpl::FPolarCoordinates::FPolarCoordinates(int32 InVAngle,int32 InHAngle)
```

AST · строки 118–123

```
119 Инициализирует — : Altitude( InVAngle ) , Azimuth( InHAngle )
122 Вызывает Normalize()
```

<a id="sym-1014637"></a>

## TextureLightProfileVisualizerImpl::FPolarCoordinates::Normalize

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 126 · function

```
void TextureLightProfileVisualizerImpl::FPolarCoordinates::Normalize()
```

AST · строки 126–153

```
128 Объявляет — int32 NormalizedAzimuth = Azimuth;
129 Объявляет — int32 NormalizedAltitude = Altitude;
131 Если ( Azimuth >= MaxAzimuth )
133   Обновляет NormalizedAzimuth операцией -= с MaxAzimuth
134   Записывает в NormalizedAltitude значение MaxAzimuth - NormalizedAltitude
136 Иначе
136   Если ( Azimuth < 0 )
138     Обновляет NormalizedAzimuth операцией += с MaxAzimuth
139     Записывает в NormalizedAltitude значение MaxAzimuth - NormalizedAltitude
142 Если ( NormalizedAltitude >= MaxAltitude )
144   Обновляет NormalizedAltitude операцией -= с MaxAltitude
146 Иначе
146   Если ( NormalizedAltitude < 0 )
148     Обновляет NormalizedAltitude операцией += с MaxAltitude
151 Записывает в Azimuth значение NormalizedAzimuth
152 Записывает в Altitude значение NormalizedAltitude
```

<a id="sym-1014638"></a>

## TextureLightProfileVisualizerImpl::FPolarSampler::ForEach

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 163 · function

```
void TextureLightProfileVisualizerImpl::FPolarSampler::ForEach(TFunction<void (FPolarCoordinates PolarCoordinates)> Func)
```

AST · строки 163–174

```
165 Объявляет — FPolarCoordinates PolarCoordinates;
167 Цикл — for ( PolarCoordinates.Altitude = 0; PolarCoordinates.Altitude < FPolarCoordinates::MaxAltitude; PolarCoordinates.Altitude += Step )
169   Цикл — for ( PolarCoordinates.Azimuth = 0; PolarCoordinates.Azimuth < FPolarCoordinates::MaxAzimuth; PolarCoordinates.Azimuth += Step )
171     Вызывает Func( PolarCoordinates )
```

<a id="sym-1014639"></a>

## TextureLightProfileVisualizerImpl::FPolarSampler::ComputePolarIndex

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 176 · function

```
int32 TextureLightProfileVisualizerImpl::FPolarSampler::ComputePolarIndex(const FPolarCoordinates & PolarCoordinates)
```

AST · строки 176–184

```
178 Объявляет — int32 VAngleIndex = PolarCoordinates.Altitude / Step;
179 Объявляет — int32 HAngleIndex = PolarCoordinates.Azimuth / Step;
181 Объявляет — int32 MaxHAngleIndex = FPolarCoordinates::MaxAzimuth / Step;
183 Возвращает ( HAngleIndex + ( VAngleIndex * MaxHAngleIndex ) )
```

<a id="sym-1014640"></a>

## TextureLightProfileVisualizerImpl::FPolarSampler::ComputePosition

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 186 · function

```
FVector TextureLightProfileVisualizerImpl::FPolarSampler::ComputePosition(const FTransform & Referential,const FPolarCoordinates & PolarCoordinates,float Distance)
```

AST · строки 186–198

```
188 Объявляет — FVector Direction = FVector::ForwardVector;
189 Объявляет — FRotator Rotator( PolarCoordinates.Altitude, PolarCoordinates.Azimuth, 0.f );
191 Объявляет — FVector RotatedDirection = Rotator.RotateVector( Direction ) * Distance;
192 Записывает в RotatedDirection значение Referential.TransformVector( RotatedDirection )
194 Объявляет — const FVector Origin = Referential.GetTranslation();
195 Объявляет — const FVector Position = Origin + RotatedDirection;
197 Возвращает Position
```

<a id="sym-1014641"></a>

## TextureLightProfileVisualizerImpl::FPolarSampler::GetVerticalNeighbor

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 200 · function

```
FPolarCoordinates TextureLightProfileVisualizerImpl::FPolarSampler::GetVerticalNeighbor(const FPolarCoordinates & PolarCoordinates)
```

Возвращает результат FPolarCoordinates с аргументами  PolarCoordinates.Altitude + Step, PolarCoordinates.Azimuth . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FPolarCoordinates( PolarCoordinates.Altitude + Step, PolarCoordinates.Azimuth )
```

<a id="sym-1014642"></a>

## TextureLightProfileVisualizerImpl::FPolarSampler::GetHorizontalNeighbor

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 205 · function

```
FPolarCoordinates TextureLightProfileVisualizerImpl::FPolarSampler::GetHorizontalNeighbor(const FPolarCoordinates & PolarCoordinates)
```

Возвращает результат FPolarCoordinates с аргументами  PolarCoordinates.Altitude, PolarCoordinates.Azimuth + Step . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FPolarCoordinates( PolarCoordinates.Altitude, PolarCoordinates.Azimuth + Step )
```

<a id="sym-1014643"></a>

## FTextureLightProfileVisualizer::FTextureLightProfileVisualizer

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 212 · function

```
FTextureLightProfileVisualizer::FTextureLightProfileVisualizer()
```

AST · строки 212–215

```
213 Инициализирует — : CachedLightProfile( nullptr )
214 Пустое тело функции.
```

<a id="sym-1014644"></a>

## FTextureLightProfileVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 217 · function

```
void FTextureLightProfileVisualizer::DrawVisualization(UTextureLightProfile * TextureLightProfile,const FTransform & LightTM,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 217–263

```
219 Объявляет — using namespace TextureLightProfileVisualizerImpl;
221 Если (!UpdateIntensitiesCache(TextureLightProfile, LightTM))
223   Завершает вызов без значения
226 Вызывает FPolarSampler::ForEach( [ &LightTM, PDI, this ]( FPolarCoordinates PolarCoordinates ) -> void { float PolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( PolarCoordinates ) ] * 100.f; const FVector Position = FPolarSampler::ComputePosition( LightTM, PolarCoordinates, PolarDistance ); // Draw line to vertical neighbor { const FPolarCoordinates VerticalNeighbor = FPolarSampler::GetVerticalNeighbor( PolarCoordinates ); int32 NextVAngleIntensityIndex = FPolarSampler::ComputePolarIndex( VerticalNeighbor ); float NextVAngleIntensity = IntensitiesCache[ NextVAngleIntensityIndex ]; if ( !FMath::IsNearlyZero( NextVAngleIntensity ) ) { float VerticalNeighborPolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( VerticalNeighbor ) ] * 100.f; FVector VerticalNeighborPosition = FPolarSampler::ComputePosition( LightTM, VerticalNeighbor, VerticalNeighborPolarDistance ); PDI->DrawLine( Position, VerticalNeighborPosition, FColor(231, 239, 0, 255), SDPG_World ); } } // Draw line to horizontal neighbor { const FPolarCoordinates HorizontalNeighbor = FPolarSampler::GetHorizontalNeighbor( PolarCoordinates ); int32 NextHAngleIntensityIndex = FPolarSampler::ComputePolarIndex( HorizontalNeighbor ); float NextHAngleIntensity = IntensitiesCache[ NextHAngleIntensityIndex ]; if ( !FMath::IsNearlyZero( NextHAngleIntensity ) ) { float HorizontalNeighborPolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( HorizontalNeighbor ) ] * 100.f; FVector HorizontalNeighborPosition = FPolarSampler::ComputePosition( LightTM, HorizontalNeighbor, HorizontalNeighborPolarDistance ); PDI->DrawLine( Position, HorizontalNeighborPosition, FColor(231, 239, 0, 255), SDPG_World ); } } } )
```

<a id="sym-1014645"></a>

## FTextureLightProfileVisualizer::DrawVisualization::__anon2b5f647c0102

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 228 · function

```
void FTextureLightProfileVisualizer::DrawVisualization::__anon2b5f647c0102( FPolarCoordinates PolarCoordinates )
```

Лямбда AST · строки 228–261

```
227 Захват лямбды — [ &LightTM, PDI, this ]
229 Объявляет — float PolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( PolarCoordinates ) ] * 100.f;
230 Объявляет — const FVector Position = FPolarSampler::ComputePosition( LightTM, PolarCoordinates, PolarDistance );
234 Объявляет — const FPolarCoordinates VerticalNeighbor = FPolarSampler::GetVerticalNeighbor( PolarCoordinates );
235 Объявляет — int32 NextVAngleIntensityIndex = FPolarSampler::ComputePolarIndex( VerticalNeighbor );
236 Объявляет — float NextVAngleIntensity = IntensitiesCache[ NextVAngleIntensityIndex ];
238 Если ( !FMath::IsNearlyZero( NextVAngleIntensity ) )
240   Объявляет — float VerticalNeighborPolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( VerticalNeighbor ) ] * 100.f;
242   Объявляет — FVector VerticalNeighborPosition = FPolarSampler::ComputePosition( LightTM, VerticalNeighbor, VerticalNeighborPolarDistance );
243   Вызывает PDI->DrawLine( Position, VerticalNeighborPosition, FColor(231, 239, 0, 255), SDPG_World )
249 Объявляет — const FPolarCoordinates HorizontalNeighbor = FPolarSampler::GetHorizontalNeighbor( PolarCoordinates );
250 Объявляет — int32 NextHAngleIntensityIndex = FPolarSampler::ComputePolarIndex( HorizontalNeighbor );
251 Объявляет — float NextHAngleIntensity = IntensitiesCache[ NextHAngleIntensityIndex ];
253 Если ( !FMath::IsNearlyZero( NextHAngleIntensity ) )
255   Объявляет — float HorizontalNeighborPolarDistance = IntensitiesCache[ FPolarSampler::ComputePolarIndex( HorizontalNeighbor ) ] * 100.f;
257   Объявляет — FVector HorizontalNeighborPosition = FPolarSampler::ComputePosition( LightTM, HorizontalNeighbor, HorizontalNeighborPolarDistance );
258   Вызывает PDI->DrawLine( Position, HorizontalNeighborPosition, FColor(231, 239, 0, 255), SDPG_World )
```

<a id="sym-1014646"></a>

## FTextureLightProfileVisualizer::UpdateIntensitiesCache

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 265 · function

```
bool FTextureLightProfileVisualizer::UpdateIntensitiesCache(UTextureLightProfile * TextureLightProfile,const FTransform & LightTM)
```

AST · строки 265–314

```
267 Объявляет — using namespace TextureLightProfileVisualizerImpl;
270 Если ( !TextureLightProfile || ! TextureLightProfile->Source.IsValid() || TextureLightProfile->Source.GetFormat() != TSF_RGBA16F )
272   Записывает в CachedLightProfile значение nullptr
273   Вызывает IntensitiesCache.Empty()
274   Возвращает false
277 Если ( CachedLightProfile == TextureLightProfile )
279   Возвращает true
282 Записывает в CachedLightProfile значение TextureLightProfile
284 Объявляет — constexpr int32 Step = 5;
286 Объявляет — const FVector LightDirection = LightTM.GetUnitAxis( EAxis::X );
287 Объявляет — const FTransform InvLightTransform = LightTM.Inverse();
289 Объявляет — const FVector StartPos = LightTM.GetTranslation();
291 Объявляет — TArray64< uint8 > MipData;
292 Вызывает verify( TextureLightProfile->Source.GetMipData( MipData, 0 ) )
294 Объявляет — FTextureLightProfileData TextureLightProfileData{ MipData, (int32)TextureLightProfile->Source.GetSizeX(), (int32)TextureLightProfile->Source.GetSizeY(), (int32)TextureLightProfile->Source.GetBytesPerPixel() };
296 Объявляет — int32 NumIntensities = ( FPolarCoordinates::MaxAltitude / FPolarSampler::Step ) * ( FPolarCoordinates::MaxAzimuth / FPolarSampler::Step );
298 Вызывает IntensitiesCache.Empty( NumIntensities )
299 Вызывает IntensitiesCache.AddZeroed( NumIntensities )
301 Вызывает FPolarSampler::ForEach( [ &LightTM, &TextureLightProfileData, &StartPos, &LightDirection, &InvLightTransform, this ]( FPolarCoordinates PolarCoordinates ) -> void { const FVector EndPos = FPolarSampler::ComputePosition( LightTM, PolarCoordinates, 1.f ); float LightProfileIntensity = ComputeLightProfileMultiplier( TextureLightProfileData, EndPos, StartPos, LightDirection, InvLightTransform ); int32 SampleIndex = FPolarSampler::ComputePolarIndex( PolarCoordinates ); IntensitiesCache[ SampleIndex ] = LightProfileIntensity; } )
313 Возвращает true
```

<a id="sym-1014647"></a>

## FTextureLightProfileVisualizer::UpdateIntensitiesCache::__anon2b5f647c0202

Source/Editor/ComponentVisualizers/Private/PointLightComponentVisualizer.cpp, строка 303 · function

```
void FTextureLightProfileVisualizer::UpdateIntensitiesCache::__anon2b5f647c0202( FPolarCoordinates PolarCoordinates )
```

Лямбда AST · строки 303–311

```
302 Захват лямбды — [ &LightTM, &TextureLightProfileData, &StartPos, &LightDirection, &InvLightTransform, this ]
304 Объявляет — const FVector EndPos = FPolarSampler::ComputePosition( LightTM, PolarCoordinates, 1.f );
306 Объявляет — float LightProfileIntensity = ComputeLightProfileMultiplier( TextureLightProfileData, EndPos, StartPos, LightDirection, InvLightTransform );
308 Объявляет — int32 SampleIndex = FPolarSampler::ComputePolarIndex( PolarCoordinates );
310 Записывает в IntensitiesCache[ SampleIndex ] значение LightProfileIntensity
```

<a id="sym-1014648"></a>

## FRadialForceComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/RadialForceComponentVisualizer.cpp, строка 16 · function

```
void FRadialForceComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 16–27

```
18 Объявляет — const URadialForceComponent* ForceComp = Cast<const URadialForceComponent>(Component);
19 Если (ForceComp != NULL)
21   Объявляет — FTransform TM = ForceComp->GetComponentTransform();
22   Вызывает TM.RemoveScaling()
25   Вызывает DrawWireSphereAutoSides(PDI, TM, FColor(200, 255, 255), ForceComp->Radius, SDPG_World)
```

<a id="sym-1014649"></a>

## FRectLightComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/RectLightComponentVisualizer.cpp, строка 26 · function

```
void FRectLightComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 26–144

```
28 Если (View->Family->EngineShowFlags.LightRadius)
30   Объявляет — const URectLightComponent* RectLightComp = Cast<const URectLightComponent>(Component);
31   Если (RectLightComp != NULL)
33     Объявляет — FTransform LightTM = RectLightComp->GetComponentTransform();
34     Вызывает LightTM.RemoveScaling()
37     Вызывает DrawWireSphereAutoSides(PDI, LightTM, FColor(200, 255, 255), RectLightComp->AttenuationRadius, SDPG_World)
39     Объявляет — FBox Box( FVector( 0.0f, -0.5f * RectLightComp->SourceWidth, -0.5f * RectLightComp->SourceHeight ), FVector( 0.0f, 0.5f * RectLightComp->SourceWidth, 0.5f * RectLightComp->SourceHeight ) );
44     Объявляет — const FColor ElementColor(231, 239, 0, 255);
46     Объявляет — auto DrawBarnRect = [&](const FVector& P0, const FVector& P1, const FVector& P2, const FVector& P3, const FColor& Color) { FVector TP0 = LightTM.TransformPosition(P0); FVector TP1 = LightTM.TransformPosition(P1); FVector TP2 = LightTM.TransformPosition(P2); FVector TP3 = LightTM.TransformPosition(P3); PDI->DrawLine(TP0, TP1, Color, SDPG_World); PDI->DrawLine(TP1, TP2, Color, SDPG_World); PDI->DrawLine(TP2, TP3, Color, SDPG_World); PDI->DrawLine(TP3, TP0, Color, SDPG_World); };
58     Объявляет — const float BarnMaxAngle = GetRectLightBarnDoorMaxAngle();
59     Объявляет — const float AngleRad = FMath::DegreesToRadians(FMath::Clamp(RectLightComp->BarnDoorAngle, 0.f, BarnMaxAngle));
60     Объявляет — const float BarnDepth = FMath::Cos(AngleRad) * RectLightComp->BarnDoorLength;
61     Объявляет — const float BarnExtent = FMath::Sin(AngleRad) * RectLightComp->BarnDoorLength;
63     Объявляет — FVector Corners[8];
67     Объявляет — FVector P0(0.0f, +0.5f * RectLightComp->SourceWidth, -0.5f * RectLightComp->SourceHeight);
68     Объявляет — FVector P1(0.0f, +0.5f * RectLightComp->SourceWidth, +0.5f * RectLightComp->SourceHeight);
69     Объявляет — FVector P2(BarnDepth, +0.5f * RectLightComp->SourceWidth + BarnExtent, +0.5f * RectLightComp->SourceHeight + BarnExtent);
70     Объявляет — FVector P3(BarnDepth, +0.5f * RectLightComp->SourceWidth + BarnExtent, -0.5f * RectLightComp->SourceHeight - BarnExtent);
71     Записывает в Corners[0] значение P3
72     Записывает в Corners[1] значение P2
74     Вызывает DrawBarnRect(P0, P1, P2, P3, ElementColor)
78     Объявляет — FVector P0(0.0f, -0.5f * RectLightComp->SourceWidth, +0.5f * RectLightComp->SourceHeight);
79     Объявляет — FVector P1(0.0f, +0.5f * RectLightComp->SourceWidth, +0.5f * RectLightComp->SourceHeight);
80     Объявляет — FVector P2(BarnDepth, +0.5f * RectLightComp->SourceWidth + BarnExtent, +0.5f * RectLightComp->SourceHeight + BarnExtent);
81     Объявляет — FVector P3(BarnDepth, -0.5f * RectLightComp->SourceWidth - BarnExtent, +0.5f * RectLightComp->SourceHeight + BarnExtent);
82     Записывает в Corners[2] значение P2
83     Записывает в Corners[3] значение P3
85     Вызывает DrawBarnRect(P0, P1, P2, P3, ElementColor)
89     Объявляет — FVector P0(0.0f, -0.5f * RectLightComp->SourceWidth, -0.5f * RectLightComp->SourceHeight);
90     Объявляет — FVector P1(0.0f, -0.5f * RectLightComp->SourceWidth, +0.5f * RectLightComp->SourceHeight);
91     Объявляет — FVector P2(BarnDepth, -0.5f * RectLightComp->SourceWidth - BarnExtent, +0.5f * RectLightComp->SourceHeight + BarnExtent);
92     Объявляет — FVector P3(BarnDepth, -0.5f * RectLightComp->SourceWidth - BarnExtent, -0.5f * RectLightComp->SourceHeight - BarnExtent);
93     Записывает в Corners[4] значение P2
94     Записывает в Corners[5] значение P3
96     Вызывает DrawBarnRect(P0, P1, P2, P3, ElementColor)
100     Объявляет — FVector P0(0.0f, -0.5f * RectLightComp->SourceWidth, -0.5f * RectLightComp->SourceHeight);
101     Объявляет — FVector P1(0.0f, +0.5f * RectLightComp->SourceWidth, -0.5f * RectLightComp->SourceHeight);
102     Объявляет — FVector P2(BarnDepth, +0.5f * RectLightComp->SourceWidth + BarnExtent, -0.5f * RectLightComp->SourceHeight - BarnExtent);
103     Объявляет — FVector P3(BarnDepth, -0.5f * RectLightComp->SourceWidth - BarnExtent, -0.5f * RectLightComp->SourceHeight - BarnExtent);
104     Записывает в Corners[6] значение P3
105     Записывает в Corners[7] значение P2
107     Вызывает DrawBarnRect(P0, P1, P2, P3, ElementColor)
111     Вызывает DrawWireBox(PDI, LightTM.ToMatrixNoScale(), Box, ElementColor, SDPG_World)
113     Если (GVisualizeCullingBarnDoors != 0)
115       Объявляет — const FColor CullingRectColor(255, 0, 0, 255);
118       Объявляет — float HorizontalBarnExtent;
119       Объявляет — float HorizontalBarnDepth;
120       Вызывает CalculateRectLightCullingBarnExtentAndDepth(RectLightComp->SourceWidth, RectLightComp->BarnDoorLength, AngleRad, RectLightComp->AttenuationRadius, HorizontalBarnExtent, HorizontalBarnDepth)
122       Объявляет — TStaticArray<FVector, 8> HorizontalCorners;
123       Вызывает CalculateRectLightBarnCorners(RectLightComp->SourceWidth, RectLightComp->SourceHeight, HorizontalBarnExtent, HorizontalBarnDepth, HorizontalCorners)
125       Вызывает DrawBarnRect(HorizontalCorners[0], HorizontalCorners[2], HorizontalCorners[3], HorizontalCorners[1], CullingRectColor)
126       Вызывает DrawBarnRect(HorizontalCorners[4], HorizontalCorners[6], HorizontalCorners[7], HorizontalCorners[5], CullingRectColor)
130       Объявляет — float VerticalBarnExtent;
131       Объявляет — float VerticalBarnDepth;
132       Вызывает CalculateRectLightCullingBarnExtentAndDepth(RectLightComp->SourceHeight, RectLightComp->BarnDoorLength, AngleRad, RectLightComp->AttenuationRadius, VerticalBarnExtent, VerticalBarnDepth)
134       Объявляет — TStaticArray<FVector, 8> VerticalCorners;
135       Вызывает CalculateRectLightBarnCorners(RectLightComp->SourceWidth, RectLightComp->SourceHeight, VerticalBarnExtent, VerticalBarnDepth, VerticalCorners)
137       Вызывает DrawBarnRect(VerticalCorners[0], VerticalCorners[4], VerticalCorners[6], VerticalCorners[2], CullingRectColor)
138       Вызывает DrawBarnRect(VerticalCorners[5], VerticalCorners[7], VerticalCorners[3], VerticalCorners[1], CullingRectColor)
```

<a id="sym-1014650"></a>

## FRectLightComponentVisualizer::DrawVisualization::__anon148727c00102

Source/Editor/ComponentVisualizers/Private/RectLightComponentVisualizer.cpp, строка 47 · function

```
FRectLightComponentVisualizer::DrawVisualization::__anon148727c00102(const FVector& P0, const FVector& P1, const FVector& P2, const FVector& P3, const FColor& Color)
```

Лямбда AST · строки 47–56

```
46 Захват лямбды — [&]
48 Объявляет — FVector TP0 = LightTM.TransformPosition(P0);
49 Объявляет — FVector TP1 = LightTM.TransformPosition(P1);
50 Объявляет — FVector TP2 = LightTM.TransformPosition(P2);
51 Объявляет — FVector TP3 = LightTM.TransformPosition(P3);
52 Вызывает PDI->DrawLine(TP0, TP1, Color, SDPG_World)
53 Вызывает PDI->DrawLine(TP1, TP2, Color, SDPG_World)
54 Вызывает PDI->DrawLine(TP2, TP3, Color, SDPG_World)
55 Вызывает PDI->DrawLine(TP3, TP0, Color, SDPG_World)
```

<a id="sym-1014651"></a>

## FSensingComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SensingComponentVisualizer.cpp, строка 19 · function

```
void FSensingComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 19–48

```
21 Если (View->Family->EngineShowFlags.VisualizeSenses)
23   Объявляет — const UPawnSensingComponent* Senses = Cast<const UPawnSensingComponent>(Component);
24   Если (Senses != NULL)
26     Объявляет — const FTransform Transform = FTransform(Senses->GetSensorRotation(), Senses->GetSensorLocation());
29     Если (Senses->LOSHearingThreshold > 0.0f)
31       Вызывает DrawWireSphere(PDI, Transform, FColor::Yellow, Senses->LOSHearingThreshold, 16, SDPG_World)
35     Если (Senses->HearingThreshold > 0.0f)
37       Вызывает DrawWireSphere(PDI, Transform, FColor::Cyan, Senses->HearingThreshold, 16, SDPG_World)
41     Если (Senses->SightRadius > 0.0f)
43       Объявляет — TArray<FVector> Verts;
44       Вызывает DrawWireCone(PDI, Verts, Transform, Senses->SightRadius, Senses->GetPeripheralVisionAngle(), 10, FColor::Green, SDPG_World)
```

<a id="sym-1014652"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 48 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineVisProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014653"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 49 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineKeyProxy,HSplineVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014654"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 50 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineAttributeKeyProxy,HSplineVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014655"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 51 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineSegmentProxy,HSplineVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014656"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 52 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineTangentHandleProxy,HSplineVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014657"></a>

## SplineComponentVisualizerLocals::IsEnabledForSpline

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 75 · function

```
bool SplineComponentVisualizerLocals::IsEnabledForSpline(const USplineComponent * InSplineComponent)
```

AST · строки 75–85

```
77 Объявляет — auto ModularFeatureName = ISplineComponentVisualizerSuppressor::GetModularFeatureName();
79 Если (IModularFeatures::Get().IsModularFeatureAvailable(ModularFeatureName))
81   Возвращает !IModularFeatures::Get().GetModularFeature<ISplineComponentVisualizerSuppressor>(ModularFeatureName).ShouldSuppress(InSplineComponent)
84 Возвращает true
```

<a id="sym-1014658"></a>

## SplineComponentVisualizerLocals::RaycastWorld

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 90 · function

```
bool SplineComponentVisualizerLocals::RaycastWorld(const UWorld * World,FEditorViewportClient * ViewportClient,FViewport * Viewport,FHitResult & HitResultOut)
```

AST · строки 90–141

```
92 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
97 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
99 Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, Viewport->GetMouseX(), Viewport->GetMouseY());
100 Объявляет — FRay Ray(MouseViewportRay.GetOrigin(), MouseViewportRay.GetDirection());
102 Объявляет — FCollisionObjectQueryParams ObjectQueryParams(FCollisionObjectQueryParams::AllObjects);
103 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams::DefaultQueryParam;
104 Записывает в QueryParams.bTraceComplex значение true
106 Объявляет — TArray<FHitResult> OutHits;
107 Объявляет — FVector RayEnd = (FVector)(Ray.PointAt(HALF_WORLD_MAX));
108 Если (World->LineTraceMultiByObjectType(OutHits, (FVector)Ray.Origin, RayEnd, ObjectQueryParams, QueryParams) == false)
110   Возвращает false
113 Объявляет — double NearestVisible = TNumericLimits<double>::Max();
114 Перебор — for (const FHitResult& CurResult : OutHits)
116   Объявляет — UPrimitiveComponent* Component = CurResult.Component.Get();
117   Объявляет — AActor* Actor = CurResult.GetActor();
120   Если (Cast<UBrushComponent>(Component) != nullptr && Cast<AVolume>(Actor) != nullptr)
123     Переходит к следующей итерации — continue;
127   Если ((Actor && Actor->IsHidden()) || (Component && !Component->IsVisibleInEditor()))
130     Переходит к следующей итерации — continue;
133   Если (CurResult.Distance < NearestVisible)
135     Записывает в HitResultOut значение CurResult
136     Записывает в NearestVisible значение CurResult.Distance
140 Возвращает NearestVisible < TNumericLimits<double>::Max()
```

<a id="sym-1014659"></a>

## SplineComponentVisualizerLocals::IsCurvePointType

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 143 · function

```
bool SplineComponentVisualizerLocals::IsCurvePointType(EInterpCurveMode SplinePointType)
```

AST · строки 143–148

```
145 Объявляет — FInterpCurvePoint<float> Dummy;
146 Записывает в Dummy.InterpMode значение SplinePointType
147 Возвращает Dummy.IsCurveKey()
```

<a id="sym-1014660"></a>

## SplineComponentVisualizerLocals::IsCurvePointType

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 150 · function

```
bool SplineComponentVisualizerLocals::IsCurvePointType(ESplinePointType::Type SplinePointType)
```

AST · строки 150–153

```
152 Возвращает IsCurvePointType(ConvertSplinePointTypeToInterpCurveMode(SplinePointType))
```

<a id="sym-1014661"></a>

## USplineComponentVisualizerSelectionState::GetVerifiedLastKeyIndexSelected

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 156 · function

```
int32 USplineComponentVisualizerSelectionState::GetVerifiedLastKeyIndexSelected(const int32 InNumSplinePoints) const
```

AST · строки 156–162

```
158 Вызывает check(LastKeyIndexSelected != INDEX_NONE)
159 Вызывает check(LastKeyIndexSelected >= 0)
160 Вызывает check(LastKeyIndexSelected < InNumSplinePoints)
161 Возвращает LastKeyIndexSelected
```

<a id="sym-1014662"></a>

## USplineComponentVisualizerSelectionState::GetVerifiedSelectedTangentHandle

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 164 · function

```
void USplineComponentVisualizerSelectionState::GetVerifiedSelectedTangentHandle(const int32 InNumSplinePoints,int32 & OutSelectedTangentHandle,ESelectedTangentHandle & OutSelectedTangentHandleType) const
```

AST · строки 164–172

```
166 Вызывает check(SelectedTangentHandle != INDEX_NONE)
167 Вызывает check(SelectedTangentHandle >= 0)
168 Вызывает check(SelectedTangentHandle < InNumSplinePoints)
169 Вызывает check(SelectedTangentHandleType != ESelectedTangentHandle::None)
170 Записывает в OutSelectedTangentHandle значение SelectedTangentHandle
171 Записывает в OutSelectedTangentHandleType значение SelectedTangentHandleType
```

<a id="sym-1014663"></a>

## USplineComponentVisualizerSelectionState::Reset

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 173 · function

```
void USplineComponentVisualizerSelectionState::Reset()
```

AST · строки 173–181

```
175 Записывает в SplinePropertyPath значение FComponentPropertyPath()
176 Вызывает ClearSelectedKeys()
177 Записывает в CachedRotation значение FQuat()
178 Вызывает ClearSelectedSegmentIndex()
179 Вызывает ClearSelectedTangentHandle()
180 Вызывает ClearSelectedAttribute()
```

<a id="sym-1014664"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedKeys

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 183 · function

```
void USplineComponentVisualizerSelectionState::ClearSelectedKeys()
```

AST · строки 183–187

```
185 Вызывает SelectedKeys.Reset()
186 Записывает в LastKeyIndexSelected значение INDEX_NONE
```

<a id="sym-1014665"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedSegmentIndex

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 189 · function

```
void USplineComponentVisualizerSelectionState::ClearSelectedSegmentIndex()
```

Выполняет присваивание SelectedSegmentIndex из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в SelectedSegmentIndex значение INDEX_NONE
```

<a id="sym-1014666"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedTangentHandle

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 194 · function

```
void USplineComponentVisualizerSelectionState::ClearSelectedTangentHandle()
```

AST · строки 194–198

```
196 Записывает в SelectedTangentHandle значение INDEX_NONE
197 Записывает в SelectedTangentHandleType значение ESelectedTangentHandle::None
```

<a id="sym-1014667"></a>

## USplineComponentVisualizerSelectionState::IsSplinePointSelected

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 200 · function

```
bool USplineComponentVisualizerSelectionState::IsSplinePointSelected(const int32 InIndex) const
```

Возвращает результат SelectedKeys.Contains с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает SelectedKeys.Contains(InIndex)
```

<a id="sym-1014668"></a>

## FSplineComponentVisualizerCommands::FSplineComponentVisualizerCommands

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 209 · function

```
FSplineComponentVisualizerCommands::FSplineComponentVisualizerCommands()
```

AST · строки 209–217

```
209 Инициализирует — : TCommands <FSplineComponentVisualizerCommands> ( "SplineComponentVisualizer", // Context name for fast lookup LOCTEXT("SplineComponentVisualizer", "Spline Component Visualizer"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() )
216 Пустое тело функции.
```

<a id="sym-1014669"></a>

## FSplineComponentVisualizerCommands::RegisterCommands

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 219 · function

```
void FSplineComponentVisualizerCommands::RegisterCommands()
```

AST с фрагментами · строки 219–278

```
221 Вызывает UI_COMMAND(DeleteKey, "Delete Spline Point", "Delete the currently selected spline point.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
222 Вызывает UI_COMMAND(DuplicateKey, "Duplicate Spline Point", "Duplicate the currently selected spline point.", EUserInterfaceActionType::Button, FInputChord())
223 Вызывает UI_COMMAND(AddKey, "Add Spline Point Here", "Add a new spline point at the cursor location.", EUserInterfaceActionType::Button, FInputChord())
224 Вызывает UI_COMMAND(SelectAll, "Select All Spline Points", "Select all spline points.", EUserInterfaceActionType::Button, FInputChord())
225 Вызывает UI_COMMAND(SelectNextSplinePoint, "Select Next Spline Point", "Select next spline point.", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
226 Вызывает UI_COMMAND(SelectPrevSplinePoint, "Select Prev Spline Point", "Select prev spline point.", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
227 Вызывает UI_COMMAND(AddNextSplinePoint, "Add Next Spline Point", "Add next spline point.", EUserInterfaceActionType::Button, FInputChord(EKeys::Period, EModifierKey::Shift))
228 Вызывает UI_COMMAND(AddPrevSplinePoint, "Add Prev Spline Point", "Add prev spline point.", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma, EModifierKey::Shift))
229 Вызывает UI_COMMAND(ResetToUnclampedTangent, "Unclamped Tangent", "Reset the tangent for this spline point to its default unclamped value.", EUserInterfaceActionType::Button, FInputChord(EKeys::T))
230 Вызывает UI_COMMAND(ResetToClampedTangent, "Clamped Tangent", "Reset the tangent for this spline point to its default clamped value.", EUserInterfaceActionType::Button, FInputChord(EKeys::T, EModifierKey::Shift))
231 Вызывает UI_COMMAND(SetKeyToCurve, "Curve", "Set spline point to Curve type", EUserInterfaceActionType::RadioButton, FInputChord())
232 Вызывает UI_COMMAND(SetKeyToLinear, "Linear", "Set spline point to Linear type", EUserInterfaceActionType::RadioButton, FInputChord())
233 Вызывает UI_COMMAND(SetKeyToConstant, "Constant", "Set spline point to Constant type", EUserInterfaceActionType::RadioButton, FInputChord())
234 Вызывает UI_COMMAND(FocusViewportToSelection, "Focus Selected", "Moves the camera in front of the selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
235 Вызывает UI_COMMAND(SnapKeyToNearestSplinePoint, "Snap to Nearest Spline Point", "Snap selected spline point to nearest non-adjacent spline point on current or nearby spline.", EUserInterfaceActionType::Button, FInputChord(EKeys::P, EModifierKey::Shift))
236 Вызывает UI_COMMAND(AlignKeyToNearestSplinePoint, "Align to Nearest Spline Point", "Align selected spline point to nearest non-adjacent spline point on current or nearby spline.", EUserInterfaceActionType::Button, FInputChord())
237 Вызывает UI_COMMAND(AlignKeyPerpendicularToNearestSplinePoint, "Align Perpendicular to Nearest Spline Point", "Align perpendicular selected spline point to nearest non-adjacent spline point on current or nearby spline.", EUserInterfaceActionType::Button, FInputChord())
238 Вызывает UI_COMMAND(SnapKeyToActor, "Snap to Actor", "Snap selected spline point to actor, Ctrl-LMB to select the actor after choosing this option.", EUserInterfaceActionType::Button, FInputChord(EKeys::P, (EModifierKey::Alt | EModifierKey::Shift)))
239 Вызывает UI_COMMAND(AlignKeyToActor, "Align to Actor", "Align selected spline point to actor, Ctrl-LMB to select the actor after choosing this option.", EUserInterfaceActionType::Button, FInputChord())
240 Вызывает UI_COMMAND(AlignKeyPerpendicularToActor, "Align Perpendicular to Actor", "Align perpendicular  selected spline point to actor, Ctrl-LMB to select the actor after choosing this option.", EUserInterfaceActionType::Button, FInputChord())
241 Вызывает UI_COMMAND(ToggleSnapTangentAdjustments, "Allow Tangents Updates On Snap", "Allow tangents to update when performing snap operations on points.", EUserInterfaceActionType::ToggleButton, FInputChord())
243 Операция — #define AXIS_UI_COMMAND(CommandName, Axis, LabelText, TooltipText, ButtonType) \ FUICommandInfo::MakeCommandInfo( \ AsShared(), \ CommandName, \ TEXT(#CommandName), \ FText::Format(LOCTEXT(#CommandName, LabelText), AxisDisplayInfo::GetAxisDisplayName(Axis)), \ FText::Format(LOCTEXT(#CommandName TEXT("_ToolTip"), TooltipText), AxisDisplayInfo::GetAxisDisplayName(Axis)), \ FSlateIcon(), \ ButtonType, \ FInputChord() \ ); \
255 Вызывает AXIS_UI_COMMAND(SnapAllToSelectedY, EAxisList::Left, "Snap All To Selected {0}", "Snap all spline points to selected spline point world {0} position.", EUserInterfaceActionType::Button)
256 Вызывает AXIS_UI_COMMAND(SnapAllToSelectedZ, EAxisList::Up, "Snap All To Selected {0}", "Snap all spline points to selected spline point world {0} position.", EUserInterfaceActionType::Button)
257 Вызывает AXIS_UI_COMMAND(SnapAllToSelectedX, EAxisList::Forward ,"Snap All To Selected {0}", "Snap all spline points to selected spline point world {0} position.", EUserInterfaceActionType::Button)
259 Вызывает AXIS_UI_COMMAND(SnapToLastSelectedY, EAxisList::Left, "Snap To Last Selected {0}", "Snap selected spline points to world {0} position of last selected spline point.", EUserInterfaceActionType::Button)
260 Вызывает AXIS_UI_COMMAND(SnapToLastSelectedZ, EAxisList::Up, "Snap To Last Selected {0}", "Snap selected spline points to world {0} position of last selected spline point.", EUserInterfaceActionType::Button)
261 Вызывает AXIS_UI_COMMAND(SnapToLastSelectedX, EAxisList::Forward, "Snap To Last Selected {0}", "Snap selected spline points to world {0} position of last selected spline point.", EUserInterfaceActionType::Button)
263 Вызывает AXIS_UI_COMMAND(SetLockedAxisY, EAxisList::Left, "{0}", "Fix {0} axis when adding new spline points.", EUserInterfaceActionType::RadioButton)
264 Вызывает AXIS_UI_COMMAND(SetLockedAxisZ, EAxisList::Up, "{0}", "Fix {0} axis when adding new spline points.", EUserInterfaceActionType::RadioButton)
265 Вызывает AXIS_UI_COMMAND(SetLockedAxisX, EAxisList::Forward, "{0}", "Fix {0} axis when adding new spline points.", EUserInterfaceActionType::RadioButton)
266 Операция — #undef AXIS_UI_COMMAND
269 Вызывает UI_COMMAND(StraightenToNext, "Straighten To Next Point", "Straighten selected points toward next sequential point", EUserInterfaceActionType::Button, FInputChord())
270 Вызывает UI_COMMAND(StraightenToPrevious, "Straighten To Previous Point", "Straighten selected points toward previous sequential point", EUserInterfaceActionType::Button, FInputChord())
271 Вызывает UI_COMMAND(SetLockedAxisNone, "None", "New spline point axis is not fixed.", EUserInterfaceActionType::RadioButton, FInputChord())
272 Вызывает UI_COMMAND(VisualizeRollAndScale, "Visualize Roll and Scale", "Whether the visualization should show roll and scale on this spline.", EUserInterfaceActionType::ToggleButton, FInputChord())
273 Вызывает UI_COMMAND(DiscontinuousSpline, "Allow Discontinuous Splines", "Whether the visualization allows Arrive and Leave tangents to be set separately.", EUserInterfaceActionType::ToggleButton, FInputChord())
274 Вызывает UI_COMMAND(ToggleClosedLoop, "Closed Loop", "Toggle the Closed Loop setting of the spline", EUserInterfaceActionType::ToggleButton, FInputChord())
275 Вызывает UI_COMMAND(ResetToDefault, "Reset to Default", "Reset this spline to its archetype default.", EUserInterfaceActionType::Button, FInputChord())
276 Вызывает UI_COMMAND(AddAttributeKey, "Add Attribute Here", "Add a new attribute value at the cursor location.", EUserInterfaceActionType::Button, FInputChord())
277 Вызывает UI_COMMAND(DeleteAttributeKey, "Delete Attribute", "Delete the currently selected attribute.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1014670"></a>

## FSplineComponentVisualizer::FSplineComponentVisualizer

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 401 · function

```
FSplineComponentVisualizer::FSplineComponentVisualizer()
```

AST с фрагментами · строки 401–439

```
402 Инициализирует — : FComponentVisualizer() , bAllowDuplication(true) , bDuplicatingSplineKey(false) , bUpdatingAddSegment(false) , DuplicateDelay(0) , DuplicateDelayAccumulatedDrag(FVector::ZeroVector) , DuplicateCacheSplitSegmentParam(0.0f) , AddKeyLockedAxis(EAxis::None) , bIsSnappingToActor(false) , SnapToActorMode(ESplineComponentSnapMode::Snap)
413 Вызывает FSplineComponentVisualizerCommands::Register()
415 Записывает в SplineComponentVisualizerActions значение MakeShareable(new FUICommandList)
417 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SplineCurvesProperty = nullptr;
419 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
426 Записывает в SelectionState значение NewObject<USplineComponentVisualizerSelectionState>(GetTransientPackage(), TEXT("SelectionState"), RF_Transactional)
428 Вызывает IModularFeatures::Get().RegisterModularFeature(ISplineDetailsProvider::GetModularFeatureName(), this)
430 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddLambda([this](UObject* Object, const class FTransactionObjectEvent& Transaction) { if (Object == SelectionState && Transaction.GetEventType() == ETransactionObjectEventType::UndoRedo) { // Because the set of elements to draw is a function of a spline and a selection, // changing the selection invalidates all caches, not just the cached elements for any particular spline. PDICache.Empty(); } })
```

<a id="sym-1014671"></a>

## FSplineComponentVisualizer::FSplineComponentVisualizer::__anoneb4c35250102

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 431 · function

```
FSplineComponentVisualizer::FSplineComponentVisualizer::__anoneb4c35250102(UObject* Object, const class FTransactionObjectEvent& Transaction)
```

Лямбда AST · строки 431–438

```
430 Захват лямбды — [this]
432 Если (Object == SelectionState && Transaction.GetEventType() == ETransactionObjectEventType::UndoRedo)
436   Вызывает PDICache.Empty()
```

<a id="sym-1014672"></a>

## FSplineComponentVisualizer::OnRegister

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 441 · function

```
void FSplineComponentVisualizer::OnRegister()
```

AST · строки 441–670

```
443 Объявляет — const auto& Commands = FSplineComponentVisualizerCommands::Get();
445 Вызывает SplineComponentVisualizerActions->MapAction( Commands.DeleteKey, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnDeleteKey), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanDeleteKey))
450 Вызывает SplineComponentVisualizerActions->MapAction( Commands.DuplicateKey, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnDuplicateKey), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsKeySelectionValid))
455 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AddKey, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnAddKeyToSegment), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanAddKeyToSegment))
460 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SelectAll, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSelectAllSplinePoints), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanSelectSplinePoints))
465 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SelectNextSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSelectPrevNextSplinePoint, true, false), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanSelectSplinePoints))
470 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SelectPrevSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSelectPrevNextSplinePoint, false, false), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanSelectSplinePoints))
475 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AddNextSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSelectPrevNextSplinePoint, true, true), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanSelectSplinePoints))
480 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AddPrevSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSelectPrevNextSplinePoint, false, true), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanSelectSplinePoints))
485 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ResetToUnclampedTangent, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnResetToAutomaticTangent, CIM_CurveAuto), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanResetToAutomaticTangent, CIM_CurveAuto))
490 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ResetToClampedTangent, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnResetToAutomaticTangent, CIM_CurveAutoClamped), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanResetToAutomaticTangent, CIM_CurveAutoClamped))
495 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetKeyToCurve, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSetKeyType, CIM_CurveAuto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsKeyTypeSet, CIM_CurveAuto))
501 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetKeyToLinear, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSetKeyType, CIM_Linear), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsKeyTypeSet, CIM_Linear))
507 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetKeyToConstant, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSetKeyType, CIM_Constant), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsKeyTypeSet, CIM_Constant))
513 Вызывает SplineComponentVisualizerActions->MapAction( Commands.FocusViewportToSelection, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY") ) ) )
518 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapKeyToNearestSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint, ESplineComponentSnapMode::Snap), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
523 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AlignKeyToNearestSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint, ESplineComponentSnapMode::AlignToTangent), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
528 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AlignKeyPerpendicularToNearestSplinePoint, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint, ESplineComponentSnapMode::AlignPerpendicularToTangent), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
533 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapKeyToActor, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToActor, ESplineComponentSnapMode::Snap), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
538 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AlignKeyToActor, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToActor, ESplineComponentSnapMode::AlignToTangent), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
543 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AlignKeyPerpendicularToActor, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapKeyToActor, ESplineComponentSnapMode::AlignPerpendicularToTangent), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
548 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ToggleSnapTangentAdjustments, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnToggleSnapTangentAdjustment), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsSnapTangentAdjustment))
554 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapAllToSelectedX, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapAllToAxis, EAxis::X), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
559 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapAllToSelectedY, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapAllToAxis, EAxis::Y), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
564 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapAllToSelectedZ, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapAllToAxis, EAxis::Z), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsSingleKeySelected))
569 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapToLastSelectedX, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapSelectedToAxis, EAxis::X), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::AreMultipleKeysSelected))
574 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapToLastSelectedY, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapSelectedToAxis, EAxis::Y), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::AreMultipleKeysSelected))
579 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SnapToLastSelectedZ, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSnapSelectedToAxis, EAxis::Z), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::AreMultipleKeysSelected))
584 Вызывает SplineComponentVisualizerActions->MapAction( Commands.StraightenToNext, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnStraightenKey, 1), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsKeySelectionValid))
589 Вызывает SplineComponentVisualizerActions->MapAction( Commands.StraightenToPrevious, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnStraightenKey, -1), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::IsKeySelectionValid))
594 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetLockedAxisNone, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnLockAxis, EAxis::None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsLockAxisSet, EAxis::None))
600 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetLockedAxisX, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnLockAxis, EAxis::X), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsLockAxisSet, EAxis::X))
606 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetLockedAxisY, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnLockAxis, EAxis::Y), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsLockAxisSet, EAxis::Y))
612 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetLockedAxisZ, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnLockAxis, EAxis::Z), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsLockAxisSet, EAxis::Z))
618 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeRollAndScale, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSetVisualizeRollAndScale), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsVisualizingRollAndScale))
624 Вызывает SplineComponentVisualizerActions->MapAction( Commands.DiscontinuousSpline, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnSetDiscontinuousSpline), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsDiscontinuousSpline))
630 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ToggleClosedLoop, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnToggleClosedLoop), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSplineComponentVisualizer::IsClosedLoop))
636 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ResetToDefault, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnResetToDefault), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanResetToDefault))
641 Вызывает SplineComponentVisualizerActions->MapAction( Commands.AddAttributeKey, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnAddAttributeKey), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanAddAttributeKey))
646 Вызывает SplineComponentVisualizerActions->MapAction( Commands.DeleteAttributeKey, FExecuteAction::CreateSP(this, &FSplineComponentVisualizer::OnDeleteAttributeKey), FCanExecuteAction::CreateSP(this, &FSplineComponentVisualizer::CanDeleteAttributeKey))
651 Объявляет — bool bAlign = false;
652 Объявляет — bool bUseLineTrace = false;
653 Объявляет — bool bUseBounds = false;
654 Объявляет — bool bUsePivot = false;
655 Вызывает SplineComponentVisualizerActions->MapAction( FLevelEditorCommands::Get().SnapToFloor, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::SnapToFloor_Clicked, bAlign, bUseLineTrace, bUseBounds, bUsePivot), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ActorSelected_CanExecute) )
661 Записывает в bAlign значение true
662 Записывает в bUseLineTrace значение false
663 Записывает в bUseBounds значение false
664 Записывает в bUsePivot значение false
665 Вызывает SplineComponentVisualizerActions->MapAction( FLevelEditorCommands::Get().AlignToFloor, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::SnapToFloor_Clicked, bAlign, bUseLineTrace, bUseBounds, bUsePivot), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ActorSelected_CanExecute) )
```

<a id="sym-1014673"></a>

## FSplineComponentVisualizer::ShouldShowForSelectedSubcomponents

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 672 · function

```
bool FSplineComponentVisualizer::ShouldShowForSelectedSubcomponents(const UActorComponent * Component)
```

AST · строки 672–680

```
674 Если (const USplineComponent* SplineComp = Cast<const USplineComponent>(Component))
676   Возвращает SplineComp->bDrawDebug
679 Возвращает false
```

<a id="sym-1014674"></a>

## FSplineComponentVisualizer::~FSplineComponentVisualizer

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 682 · function

```
FSplineComponentVisualizer::~FSplineComponentVisualizer()
```

AST · строки 682–689

```
684 Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
685 Вызывает OnObjectTransactedHandle.Reset()
687 Вызывает IModularFeatures::Get().UnregisterModularFeature(ISplineDetailsProvider::GetModularFeatureName(), this)
688 Вызывает FSplineComponentVisualizerCommands::Unregister()
```

<a id="sym-1014675"></a>

## FSplineComponentVisualizer::AddReferencedObjects

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 691 · function

```
void FSplineComponentVisualizer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 691–697

```
693 Если (SelectionState)
695   Вызывает Collector.AddReferencedObject(SelectionState)
```

<a id="sym-1014676"></a>

## FSplineComponentVisualizer::DirtyPDICache

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 699 · function

```
void FSplineComponentVisualizer::DirtyPDICache(const USplineComponent * SplineComp)
```

AST · строки 699–703

```
701 Объявляет — FPDICache& ComponentPDICache = PDICache.FindOrAdd(SplineComp);
702 Записывает в ComponentPDICache.bDirty значение true
```

<a id="sym-1014677"></a>

## FSplineComponentVisualizer::UpdatePDICache

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 705 · function

```
void FSplineComponentVisualizer::UpdatePDICache(const USplineComponent * SplineComp)
```

AST · строки 705–986

```
707 Объявляет — FPDICache& ComponentPDICache = PDICache.FindOrAdd(SplineComp);
709 Если (!(SplineComponentVisualizerLocals::GRebuildPDICacheEveryFrame || ComponentPDICache.bDirty))
711   Завершает вызов без значения
714 Объявляет — FPDICache::FLineBatch LineBatch;
715 Объявляет — FPDICache::FPointBatch PointBatch;
716 Вызывает ComponentPDICache.Reset()
718 Объявляет — const FInterpCurveVector& SplineInfo = SplineComp->GetSplinePointsPosition();
719 Объявляет — const USplineComponent* EditedSplineComp = GetEditedSplineComponent();
721 Объявляет — const bool bIsSplineEditable = !SplineComp->bModifiedByConstructionScript;
723 Объявляет — constexpr FColor ReadOnlyColor = FColor(255, 0, 255, 255);
724 Объявляет — const FColor NormalColor = bIsSplineEditable ? FColor(SplineComp->EditorUnselectedSplineSegmentColor.ToFColor(true)) : ReadOnlyColor;
725 Объявляет — const FColor SelectedColor = bIsSplineEditable ? FColor(SplineComp->EditorSelectedSplineSegmentColor.ToFColor(true)) : ReadOnlyColor;
726 Объявляет — const FColor TangentColor = bIsSplineEditable ? FColor(SplineComp->EditorTangentColor.ToFColor(true)) : ReadOnlyColor;
727 Объявляет — const float GrabHandleSize = 10.0f + (bIsSplineEditable ? GetDefault<ULevelEditorViewportSettings>()->SelectedSplinePointSizeAdjustment : 0.0f);
730 Если (SplineComp == EditedSplineComp)
732   Вызывает check(SelectionState)
734   Если (SplineComp->GetNumberOfSplinePoints() == 0 && SelectionState->GetSelectedKeys().Num() > 0)
736     Вызывает ChangeSelectionState(INDEX_NONE, false)
738   Иначе
740     Перебор — for (const TSet<int32> SelectedKeysCopy = SelectionState->GetSelectedKeys(); int32 SelectedKey : SelectedKeysCopy)
743       Вызывает check(SelectedKey >= 0)
744       Если (SelectedKey >= SplineComp->GetNumberOfSplinePoints())
747         Вызывает ChangeSelectionState(SelectedKey, true)
748         Переходит к следующей итерации — continue;
751       Если (SplineInfo.Points[SelectedKey].IsCurveKey())
753         Объявляет — const float TangentHandleSize = 8.0f + (bIsSplineEditable ? GetDefault<ULevelEditorViewportSettings>()->SplineTangentHandleSizeAdjustment : 0.0f);
754         Объявляет — const float TangentScale = GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale;
756         Объявляет — const FVector Location = SplineComp->GetLocationAtSplinePoint(SelectedKey, ESplineCoordinateSpace::World);
757         Объявляет — const FVector LeaveTangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedKey, ESplineCoordinateSpace::World) * TangentScale;
758         Объявляет — const FVector ArriveTangent = SplineComp->GetArriveTangentAtSplinePoint(SelectedKey, ESplineCoordinateSpace::World) * TangentScale;
761         Объявляет — const bool bTangentSelected = (SelectedKey == SelectionState->GetSelectedTangentHandle());
762         Объявляет — const ESelectedTangentHandle SelectedTangentHandleType = SelectionState->GetSelectedTangentHandleType();
763         Объявляет — const bool bArriveSelected = bTangentSelected && (SelectedTangentHandleType == ESelectedTangentHandle::Arrive);
764         Объявляет — const bool bLeaveSelected = bTangentSelected && (SelectedTangentHandleType == ESelectedTangentHandle::Leave);
765         Объявляет — FColor ArriveColor = bArriveSelected ? SelectedColor : TangentColor;
766         Объявляет — FColor LeaveColor = bLeaveSelected ? SelectedColor : TangentColor;
768         Вызывает LineBatch.Elements.Reset(2)
769         Вызывает LineBatch.Elements.Emplace(Location, Location - ArriveTangent, ArriveColor, SDPG_Foreground)
770         Вызывает LineBatch.Elements.Emplace(Location, Location + LeaveTangent, LeaveColor, SDPG_Foreground)
771         Вызывает ComponentPDICache.AddBatch(MoveTemp(LineBatch))
773         Вызывает PointBatch.Elements.Reset(1)
774         Если (bIsSplineEditable)
776           Записывает в PointBatch.AllocHitProxyFunc значение [SplineComp, SelectedKey]() { return new HSplineTangentHandleProxy(SplineComp, SelectedKey, false); }
779         Вызывает PointBatch.Elements.Emplace(Location + LeaveTangent, LeaveColor, TangentHandleSize, SDPG_Foreground)
780         Вызывает ComponentPDICache.AddBatch(MoveTemp(PointBatch))
782         Вызывает PointBatch.Elements.Reset(1)
783         Если (bIsSplineEditable)
785           Записывает в PointBatch.AllocHitProxyFunc значение [SplineComp, SelectedKey]() { return new HSplineTangentHandleProxy(SplineComp, SelectedKey, true); }
788         Вызывает PointBatch.Elements.Emplace(Location - ArriveTangent, ArriveColor, TangentHandleSize, SDPG_Foreground)
789         Вызывает ComponentPDICache.AddBatch(MoveTemp(PointBatch))
795 Объявляет — const bool bShouldVisualizeScale = SplineComp->bShouldVisualizeScale;
796 Объявляет — const float DefaultScale = SplineComp->ScaleVisualizationWidth;
798 Объявляет — FVector OldKeyPos(0);
799 Объявляет — FVector OldKeyRightVector(0);
800 Объявляет — FVector OldKeyScale(0);
802 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
804 Объявляет — const int32 NumPoints = SplineInfo.Points.Num();
805 Объявляет — const int32 NumSegments = SplineInfo.bIsLooped ? NumPoints : NumPoints - 1;
806 Цикл — for (int32 KeyIdx = 0; KeyIdx < NumSegments + 1; KeyIdx++)
808   Объявляет — const FVector NewKeyPos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
809   Объявляет — const FVector NewKeyRightVector = SplineComp->GetRightVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
810   Объявляет — const FVector NewKeyUpVector = SplineComp->GetUpVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
811   Объявляет — const FVector NewKeyScale = SplineComp->GetScaleAtSplinePoint(KeyIdx) * DefaultScale;
813   Объявляет — const FColor KeyColor = (SplineComp == EditedSplineComp && SelectedKeys.Contains(KeyIdx)) ? SelectedColor : NormalColor;
816   Если (KeyIdx < NumPoints)
818     Если (bShouldVisualizeScale)
820       Объявляет — constexpr int32 ArcPoints = 20;
822       Вызывает LineBatch.Elements.Reset(3 + ArcPoints)
823       Вызывает LineBatch.Elements.Emplace(NewKeyPos, NewKeyPos - NewKeyRightVector * NewKeyScale.Y, KeyColor, SDPG_Foreground)
824       Вызывает LineBatch.Elements.Emplace(NewKeyPos, NewKeyPos + NewKeyRightVector * NewKeyScale.Y, KeyColor, SDPG_Foreground)
825       Вызывает LineBatch.Elements.Emplace(NewKeyPos, NewKeyPos + NewKeyUpVector * NewKeyScale.Z, KeyColor, SDPG_Foreground)
826       Объявляет — FVector OldArcPos = NewKeyPos + NewKeyRightVector * NewKeyScale.Y;
827       Цикл — for (int32 ArcIndex = 1; ArcIndex <= ArcPoints; ArcIndex++)
829         Объявляет — float Sin;
830         Объявляет — float Cos;
831         Вызывает FMath::SinCos(&Sin, &Cos, static_cast<float>(ArcIndex) * PI / static_cast<float>(ArcPoints))
832         Объявляет — const FVector NewArcPos = NewKeyPos + Cos * NewKeyRightVector * NewKeyScale.Y + Sin * NewKeyUpVector * NewKeyScale.Z;
833         Вызывает LineBatch.Elements.Emplace(OldArcPos, NewArcPos, KeyColor, SDPG_Foreground)
834         Записывает в OldArcPos значение NewArcPos
836       Вызывает ComponentPDICache.AddBatch(MoveTemp(LineBatch))
839     Вызывает PointBatch.Elements.Reset(1)
840     Если (bIsSplineEditable)
842       Записывает в PointBatch.AllocHitProxyFunc значение [SplineComp, KeyIdx]() { return new HSplineKeyProxy(SplineComp, KeyIdx); }
845     Вызывает PointBatch.Elements.Emplace(NewKeyPos, KeyColor, GrabHandleSize, SDPG_Foreground)
846     Вызывает ComponentPDICache.AddBatch(MoveTemp(PointBatch))
850   Если (KeyIdx > 0)
852     Объявляет — UE::Geometry::FInterval1f SegmentParameterRange(SplineComp->GetInputKeyValueAtSplinePoint(KeyIdx - 1), SplineComp->GetInputKeyValueAtSplinePoint(KeyIdx));
855     Вызывает LineBatch.Elements.Reset()
857     Объявляет — const FColor LineColor = NormalColor;
858     Если (bIsSplineEditable)
860       Записывает в LineBatch.AllocHitProxyFunc значение [SplineComp, KeyIdx]() { return new HSplineSegmentProxy(SplineComp, KeyIdx - 1); }
864     Объявляет — const float SegmentLineThickness = GetDefault<ULevelEditorViewportSettings>()->SplineLineThicknessAdjustment;
865     Объявляет — constexpr int32 NumStepsPerSegment = 21;
868     Если (SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant)
870       Объявляет — FVector OldPos = OldKeyPos;
872       Объявляет — const FVector SegmentVector = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World) - OldKeyPos;
873       Объявляет — const float SegmentLength = static_cast<float>(SegmentVector.Length());
874       Объявляет — const FVector SegmentDirection = SegmentVector.GetSafeNormal();
875       Объявляет — const float StepLength = SegmentLength / NumStepsPerSegment;
876       Объявляет — const FVector SegmentStep = SegmentDirection * StepLength;
878       Цикл — for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++)
880         Объявляет — const FVector NewPos = OldPos + SegmentStep;
882         Если (StepIdx % 2 == 1)
884           Вызывает LineBatch.Elements.Emplace(OldPos, NewPos, LineColor, SDPG_World, SegmentLineThickness)
887         Записывает в OldPos значение NewPos
890     Иначе
893       Объявляет — const bool bIsEdited = (SplineComp == EditedSplineComp);
894       Объявляет — const bool bKeyIdxLooped = (SplineInfo.bIsLooped && KeyIdx == NumPoints);
895       Объявляет — const int32 BeginIdx = bKeyIdxLooped ? 0 : KeyIdx;
896       Объявляет — const int32 EndIdx = KeyIdx - 1;
897       Объявляет — const bool bBeginSelected = SelectedKeys.Contains(BeginIdx);
898       Объявляет — const bool bEndSelected = SelectedKeys.Contains(EndIdx);
899       Объявляет — const FColor BeginColor = bIsEdited && bBeginSelected ? SelectedColor : NormalColor;
900       Объявляет — const FColor EndColor = bIsEdited && bEndSelected ? SelectedColor : NormalColor;
903       Объявляет — FVector OldPos = OldKeyPos;
904       Объявляет — FVector OldRightVector = OldKeyRightVector;
905       Объявляет — FVector OldScale = OldKeyScale;
908       Объявляет — constexpr float PartialGradientProportion = 0.75f;
909       Объявляет — constexpr int32 PartialNumSteps = static_cast<int32>(NumStepsPerSegment * PartialGradientProportion);
911       Цикл — for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++)
913         Объявляет — const float StepRatio = static_cast<float>(StepIdx) / NumStepsPerSegment;
914         Объявляет — const float Key = SegmentParameterRange.Interpolate(StepRatio);
915         Объявляет — const FVector NewPos = SplineComp->GetLocationAtSplineInputKey(Key, ESplineCoordinateSpace::World);
916         Объявляет — const FVector NewRightVector = SplineComp->GetRightVectorAtSplineInputKey(Key, ESplineCoordinateSpace::World);
917         Объявляет — const FVector NewScale = SplineComp->GetScaleAtSplineInputKey(Key) * DefaultScale;
920         Объявляет — FColor StepColor;
921         Если (bBeginSelected == bEndSelected)
923           Записывает в StepColor значение BeginColor
925         Иначе
925           Если (bBeginSelected && StepIdx > (NumStepsPerSegment - PartialNumSteps))
927             Объявляет — const float LerpRatio = (1.0f - StepRatio) / PartialGradientProportion;
928             Записывает в StepColor значение FMath::Lerp(BeginColor.ReinterpretAsLinear(), EndColor.ReinterpretAsLinear(), LerpRatio).ToFColor(false)
930           Иначе
930             Если (bEndSelected && StepIdx <= PartialNumSteps)
932               Объявляет — const float LerpRatio = 1.0f - (StepRatio / PartialGradientProportion);
933               Записывает в StepColor значение FMath::Lerp(BeginColor.ReinterpretAsLinear(), EndColor.ReinterpretAsLinear(), LerpRatio).ToFColor(false)
935             Иначе
937               Записывает в StepColor значение NormalColor
940         Вызывает LineBatch.Elements.Emplace(OldPos, NewPos, StepColor, SDPG_Foreground, SegmentLineThickness)
941         Если (bShouldVisualizeScale)
943           Вызывает LineBatch.Elements.Emplace(OldPos - OldRightVector * OldScale.Y, NewPos - NewRightVector * NewScale.Y, LineColor, SDPG_Foreground)
944           Вызывает LineBatch.Elements.Emplace(OldPos + OldRightVector * OldScale.Y, NewPos + NewRightVector * NewScale.Y, LineColor, SDPG_Foreground)
946           Ветка препроцессора — #if VISUALIZE_SPLINE_UPVECTORS
947             Объявляет — const FVector NewUpVector = SplineComp->GetUpVectorAtSplineInputKey(Key, ESplineCoordinateSpace::World);
948             Вызывает LineBatch.Elements.Emplace(NewPos, NewPos + NewUpVector * SplineComp->ScaleVisualizationWidth * 0.5f, LineColor, SDPG_Foreground)
949             Вызывает LineBatch.Elements.Emplace(NewPos, NewPos + NewRightVector * SplineComp->ScaleVisualizationWidth * 0.5f, LineColor, SDPG_Foreground)
953         Записывает в OldPos значение NewPos
954         Записывает в OldRightVector значение NewRightVector
955         Записывает в OldScale значение NewScale
959     Вызывает ComponentPDICache.AddBatch(MoveTemp(LineBatch))
962   Записывает в OldKeyPos значение NewKeyPos
963   Записывает в OldKeyRightVector значение NewKeyRightVector
964   Записывает в OldKeyScale значение NewKeyScale
968 Если (FName SelectedAttributeName = SelectionState->GetSelectedAttributeName(); SelectedAttributeName != NAME_None)
970   Цикл — for (int Idx = 0; Idx < SplineComp->GetNumberOfPropertyValues(SelectedAttributeName); ++Idx)
972     Вызывает PointBatch.Elements.Reset(1)
974     Записывает в PointBatch.AllocHitProxyFunc значение [SplineComp, Idx]() { return new HSplineAttributeKeyProxy(SplineComp, Idx); }
977     Объявляет — float Parameter = SplineComp->GetFloatPropertyInputKeyAtIndex(Idx, SelectedAttributeName);
978     Объявляет — FVector PositionOnCurve = SplineComp->GetLocationAtSplineInputKey(Parameter, ESplineCoordinateSpace::World);
979     Вызывает PointBatch.Elements.Emplace(PositionOnCurve, FColor::Red, GrabHandleSize, SDPG_Foreground)
981     Вызывает ComponentPDICache.AddBatch(MoveTemp(PointBatch))
985 Записывает в ComponentPDICache.bDirty значение false
```

<a id="sym-1014678"></a>

## FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250202

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 777 · function

```
FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250202()
```

Лямбда AST · строки 777–777

```
776 Захват лямбды — [SplineComp, SelectedKey]
777 Возвращает new HSplineTangentHandleProxy(SplineComp, SelectedKey, false)
```

<a id="sym-1014679"></a>

## FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250302

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 786 · function

```
FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250302()
```

Лямбда AST · строки 786–786

```
785 Захват лямбды — [SplineComp, SelectedKey]
786 Возвращает new HSplineTangentHandleProxy(SplineComp, SelectedKey, true)
```

<a id="sym-1014680"></a>

## FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250402

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 843 · function

```
FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250402()
```

Лямбда AST · строки 843–843

```
842 Захват лямбды — [SplineComp, KeyIdx]
843 Возвращает new HSplineKeyProxy(SplineComp, KeyIdx)
```

<a id="sym-1014681"></a>

## FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250502

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 861 · function

```
FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250502()
```

Лямбда AST · строки 861–861

```
860 Захват лямбды — [SplineComp, KeyIdx]
861 Возвращает new HSplineSegmentProxy(SplineComp, KeyIdx - 1)
```

<a id="sym-1014682"></a>

## FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250602

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 975 · function

```
FSplineComponentVisualizer::UpdatePDICache::__anoneb4c35250602()
```

Лямбда AST · строки 975–975

```
974 Захват лямбды — [SplineComp, Idx]
975 Возвращает new HSplineAttributeKeyProxy(SplineComp, Idx)
```

<a id="sym-1014683"></a>

## FSplineComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 988 · function

```
void FSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 988–1031

```
992 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SplineComponentVisualizer_DrawVisualization)
994 Если (const USplineComponent* SplineComp = Cast<const USplineComponent>(Component))
996   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
998     Завершает вызов без значения
1002   Если (!PDICache.Find(SplineComp))
1005     Объявляет — USplineComponent* MutableSplineComponent = const_cast<USplineComponent*>(SplineComp);
1009     Объявляет — auto InvalidateCacheFunc = [this, MutableSplineComponent]() { DirtyPDICache(MutableSplineComponent); };
1012     Вызывает MutableSplineComponent->TransformUpdated.RemoveAll(this)
1013     Вызывает MutableSplineComponent->GetOnSplineChanged().RemoveAll(this)
1014     Вызывает MutableSplineComponent->GetOnSplineUpdated().RemoveAll(this)
1015     Вызывает MutableSplineComponent->GetOnSplineDisplayChanged().RemoveAll(this)
1017     Вызывает MutableSplineComponent->TransformUpdated.AddSPLambda(this, [InvalidateCacheFunc](USceneComponent*, EUpdateTransformFlags, ETeleportType) { InvalidateCacheFunc(); })
1018     Вызывает MutableSplineComponent->GetOnSplineChanged().AddSPLambda(this, InvalidateCacheFunc)
1019     Вызывает MutableSplineComponent->GetOnSplineUpdated().AddSPLambda(this, InvalidateCacheFunc)
1020     Вызывает MutableSplineComponent->GetOnSplineDisplayChanged().AddSPLambda(this, InvalidateCacheFunc)
1024   Вызывает UpdatePDICache(SplineComp)
1026   Если (const FPDICache* ComponentCache = PDICache.Find(SplineComp))
1028     Вызывает ComponentCache->Draw(PDI)
```

<a id="sym-1014684"></a>

## FSplineComponentVisualizer::DrawVisualization::__anoneb4c35250702

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1009 · function

```
FSplineComponentVisualizer::DrawVisualization::__anoneb4c35250702()
```

Лямбда AST · строки 1009–1009

```
1009 Захват лямбды — [this, MutableSplineComponent]
1009 Вызывает DirtyPDICache(MutableSplineComponent)
```

<a id="sym-1014685"></a>

## FSplineComponentVisualizer::DrawVisualization::__anoneb4c35250802

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1017 · function

```
FSplineComponentVisualizer::DrawVisualization::__anoneb4c35250802(USceneComponent*, EUpdateTransformFlags, ETeleportType)
```

Лямбда AST · строки 1017–1017

```
1017 Захват лямбды — [InvalidateCacheFunc]
1017 Вызывает InvalidateCacheFunc()
```

<a id="sym-1014686"></a>

## FSplineComponentVisualizer::DrawVisualizationHUD

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1033 · function

```
void FSplineComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1033–1084

```
1035 Если (const USplineComponent* SplineComp = Cast<const USplineComponent>(Component))
1037   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1039     Завершает вызов без значения
1042   Объявляет — const bool bIsSplineEditable = !SplineComp->bModifiedByConstructionScript;
1043   Объявляет — const USplineComponent* EditedSplineComp = GetEditedSplineComponent();
1045   Если (SplineComp == EditedSplineComp)
1047     Объявляет — const FIntRect CanvasRect = Canvas->GetViewRect();
1049     Объявляет — auto DrawText = [&](const FText& SnapHelpText, float YOffset = 50.f) { int32 XL; int32 YL; StringSize(GEngine->GetLargeFont(), XL, YL, *SnapHelpText.ToString()); const float DrawPositionX = FMath::FloorToFloat(static_cast<float>(CanvasRect.Min.X) + static_cast<float>(CanvasRect.Width() - XL) * 0.5f); const float DrawPositionY = static_cast<float>(CanvasRect.Min.Y) + YOffset; Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *SnapHelpText.ToString(), GEngine->GetLargeFont(), FLinearColor::Yellow); };
1059     Если (bIsSnappingToActor)
1061       Объявляет — static const FText SnapToActorHelp = LOCTEXT("SplinePointSnapToActorMessage", "Snap to Actor: Use Ctrl-LMB to select actor to use as target.");
1062       Объявляет — static const FText AlignToActorHelp = LOCTEXT("SplinePointAlignToActorMessage", "Snap Align to Actor: Use Ctrl-LMB to select actor to use as target.");
1063       Объявляет — static const FText AlignPerpToActorHelp = LOCTEXT("SplinePointAlignPerpToActorMessage", "Snap Align Perpendicular to Actor: Use Ctrl-LMB to select actor to use as target.");
1065       Если (SnapToActorMode == ESplineComponentSnapMode::Snap)
1067         Вызывает DrawText(SnapToActorHelp)
1069       Иначе
1069         Если (SnapToActorMode == ESplineComponentSnapMode::AlignToTangent)
1071           Вызывает DrawText(AlignToActorHelp)
1073         Иначе
1075           Вызывает DrawText(AlignPerpToActorHelp)
1079   Иначе
1081     Вызывает ResetTempModes()
```

<a id="sym-1014687"></a>

## FSplineComponentVisualizer::DrawVisualizationHUD::__anoneb4c35250902

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1050 · function

```
FSplineComponentVisualizer::DrawVisualizationHUD::__anoneb4c35250902(const FText& SnapHelpText, float YOffset = 50.f)
```

Лямбда AST · строки 1050–1057

```
1049 Захват лямбды — [&]
1051 Объявляет — int32 XL;
1052 Объявляет — int32 YL;
1053 Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *SnapHelpText.ToString())
1054 Объявляет — const float DrawPositionX = FMath::FloorToFloat(static_cast<float>(CanvasRect.Min.X) + static_cast<float>(CanvasRect.Width() - XL) * 0.5f);
1055 Объявляет — const float DrawPositionY = static_cast<float>(CanvasRect.Min.Y) + YOffset;
1056 Вызывает Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *SnapHelpText.ToString(), GEngine->GetLargeFont(), FLinearColor::Yellow)
```

<a id="sym-1014688"></a>

## FSplineComponentVisualizer::ChangeSelectionState

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1086 · function

```
void FSplineComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld)
```

AST · строки 1086–1156

```
1088 Вызывает check(SelectionState)
1089 Вызывает SelectionState->Modify()
1091 Если (Index != INDEX_NONE)
1094   Вызывает SelectionState->SetSelectedAttribute(INDEX_NONE, SelectionState->GetSelectedAttributeName())
1097 Объявляет — TSet<int32>& SelectedKeys = SelectionState->ModifySelectedKeys();
1098 Если (Index == INDEX_NONE)
1100   Вызывает SelectedKeys.Empty()
1101   Вызывает SelectionState->SetLastKeyIndexSelected(INDEX_NONE)
1103 Иначе
1103   Если (!bIsCtrlHeld)
1105     Вызывает SelectedKeys.Empty()
1106     Вызывает SelectedKeys.Add(Index)
1107     Вызывает SelectionState->SetLastKeyIndexSelected(Index)
1109   Иначе
1112     Если (SelectedKeys.Contains(Index))
1115       Вызывает SelectedKeys.Remove(Index)
1117       Если (SelectionState->GetLastKeyIndexSelected() == Index)
1119         Если (SelectedKeys.Num() == 0)
1122           Вызывает SelectionState->SetLastKeyIndexSelected(INDEX_NONE)
1124         Иначе
1127           Вызывает SelectionState->SetLastKeyIndexSelected(*SelectedKeys.CreateConstIterator())
1131     Иначе
1134       Вызывает SelectedKeys.Add(Index)
1135       Вызывает SelectionState->SetLastKeyIndexSelected(Index)
1139 Если (SplineGeneratorPanel.IsValid())
1141   Вызывает SplineGeneratorPanel->OnSelectionUpdated()
1144 Если (Index != INDEX_NONE)
1146   Если (!DeselectedInEditorDelegateHandle.IsValid())
1148     Записывает в DeselectedInEditorDelegateHandle значение GetEditedSplineComponent()->OnDeselectedInEditor.AddRaw(this, &FSplineComponentVisualizer::OnDeselectedInEditor)
1152 Если (const USplineComponent* SplineComp = GetEditedSplineComponent())
1154   Вызывает DirtyPDICache(SplineComp)
```

<a id="sym-1014689"></a>

## FSplineComponentVisualizer::UpdateSelectedSplineComponent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1159 · function

```
const USplineComponent * FSplineComponentVisualizer::UpdateSelectedSplineComponent(HComponentVisProxy * VisProxy)
```

AST · строки 1159–1187

```
1161 Вызывает check(SelectionState)
1163 Объявляет — const USplineComponent* SplineComp = CastChecked<const USplineComponent>(VisProxy->Component.Get());
1165 Вызывает DirtyPDICache(SplineComp)
1167 Объявляет — AActor* OldSplineOwningActor = SelectionState->GetSplinePropertyPath().GetParentOwningActor();
1168 Объявляет — FComponentPropertyPath NewSplinePropertyPath(SplineComp);
1169 Вызывает SelectionState->SetSplinePropertyPath(NewSplinePropertyPath)
1170 Объявляет — AActor* NewSplineOwningActor = NewSplinePropertyPath.GetParentOwningActor();
1172 Если (NewSplinePropertyPath.IsValid())
1174   Если (OldSplineOwningActor != NewSplineOwningActor)
1177     Вызывает ChangeSelectionState(INDEX_NONE, false)
1178     Вызывает SelectionState->ClearSelectedSegmentIndex()
1179     Вызывает SelectionState->ClearSelectedTangentHandle()
1182   Возвращает SplineComp
1185 Вызывает SelectionState->SetSplinePropertyPath(FComponentPropertyPath())
1186 Возвращает nullptr
```

<a id="sym-1014690"></a>

## FSplineComponentVisualizer::VisProxyHandleClick

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1189 · function

```
bool FSplineComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 1189–1372

```
1191 Вызывает ResetTempModes()
1193 Объявляет — bool bVisProxyClickHandled = false;
1195 Если (VisProxy && VisProxy->Component.IsValid())
1197   Вызывает check(SelectionState)
1199   Если (const USplineComponent* SplineComp = CastChecked<const USplineComponent>(VisProxy->Component.Get()); !SplineComp || (SplineComp && !SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp)))
1203     Возвращает false
1206   Если (VisProxy->IsA(HSplineKeyProxy::StaticGetType()))
1209     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSplinePoint", "Select Spline Point"));
1211     Вызывает SelectionState->Modify()
1213     Вызывает ResetTempModes()
1215     Если (const USplineComponent* SplineComp = UpdateSelectedSplineComponent(VisProxy))
1217       Объявляет — HSplineKeyProxy* KeyProxy = (HSplineKeyProxy*)VisProxy;
1220       Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1221       Если (Click.GetKey() != EKeys::RightMouseButton || !SelectedKeys.Contains(KeyProxy->KeyIndex))
1223         Вызывает ChangeSelectionState(KeyProxy->KeyIndex, InViewportClient->IsCtrlPressed())
1225       Вызывает SelectionState->ClearSelectedSegmentIndex()
1226       Вызывает SelectionState->ClearSelectedTangentHandle()
1228       Если (SelectionState->GetLastKeyIndexSelected() == INDEX_NONE)
1230         Вызывает SelectionState->SetSplinePropertyPath(FComponentPropertyPath())
1231         Возвращает false
1234       Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
1236       Записывает в bVisProxyClickHandled значение true
1239   Иначе
1239     Если (VisProxy->IsA(HSplineSegmentProxy::StaticGetType()))
1242       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSplineSegment", "Select Spline Segment"));
1244       Вызывает SelectionState->Modify()
1246       Вызывает ResetTempModes()
1248       Если (const USplineComponent* SplineComp = UpdateSelectedSplineComponent(VisProxy))
1252         Объявляет — const int32 NumSubdivisions = 16;
1254         Объявляет — HSplineSegmentProxy* SegmentProxy = (HSplineSegmentProxy*)VisProxy;
1257         Вызывает ChangeSelectionState(SegmentProxy->SegmentIndex, false)
1258         Вызывает SelectionState->SetSelectedSegmentIndex(SegmentProxy->SegmentIndex)
1259         Вызывает SelectionState->ClearSelectedTangentHandle()
1261         Если (SelectionState->GetLastKeyIndexSelected() == INDEX_NONE)
1263           Вызывает SelectionState->SetSplinePropertyPath(FComponentPropertyPath())
1264           Возвращает false
1267         Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
1269         Объявляет — int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
1270         Объявляет — float SubsegmentStartKey = static_cast<float>(SelectedSegmentIndex);
1271         Объявляет — FVector SubsegmentStart = SplineComp->GetLocationAtSplineInputKey(SubsegmentStartKey, ESplineCoordinateSpace::World);
1273         Объявляет — double ClosestDistance = TNumericLimits<double>::Max();
1274         Объявляет — FVector BestLocation = SubsegmentStart;
1276         Цикл — for (int32 Step = 1; Step < NumSubdivisions; Step++)
1278           Объявляет — const float SubsegmentEndKey = static_cast<float>(SelectedSegmentIndex) + static_cast<float>(Step) / static_cast<float>(NumSubdivisions);
1279           Объявляет — const FVector SubsegmentEnd = SplineComp->GetLocationAtSplineInputKey(SubsegmentEndKey, ESplineCoordinateSpace::World);
1281           Объявляет — FVector SplineClosest;
1282           Объявляет — FVector RayClosest;
1283           Вызывает FMath::SegmentDistToSegmentSafe(SubsegmentStart, SubsegmentEnd, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * 50000.0f, SplineClosest, RayClosest)
1285           Объявляет — const double Distance = FVector::DistSquared(SplineClosest, RayClosest);
1286           Если (Distance < ClosestDistance)
1288             Записывает в ClosestDistance значение Distance
1289             Записывает в BestLocation значение SplineClosest
1292           Записывает в SubsegmentStartKey значение SubsegmentEndKey
1293           Записывает в SubsegmentStart значение SubsegmentEnd
1296         Вызывает SelectionState->SetSelectedSplinePosition(BestLocation)
1298         Записывает в bVisProxyClickHandled значение true
1301     Иначе
1301       Если (VisProxy->IsA(HSplineTangentHandleProxy::StaticGetType()))
1304         Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSplineSegment", "Select Spline Segment"));
1306         Вызывает SelectionState->Modify()
1308         Вызывает ResetTempModes()
1310         Если (const USplineComponent* SplineComp = UpdateSelectedSplineComponent(VisProxy))
1314           Объявляет — HSplineTangentHandleProxy* KeyProxy = (HSplineTangentHandleProxy*)VisProxy;
1320           Объявляет — TSet<int32> SelectedKeysCopy(SelectionState->GetSelectedKeys());
1321           Вызывает ChangeSelectionState(KeyProxy->KeyIndex, false)
1322           Объявляет — TSet<int32>& SelectedKeys = SelectionState->ModifySelectedKeys();
1323           Перебор — for (int32 KeyIndex : SelectedKeysCopy)
1325             Если (KeyIndex != KeyProxy->KeyIndex)
1327               Вызывает SelectedKeys.Add(KeyIndex)
1331           Вызывает SelectionState->ClearSelectedSegmentIndex()
1332           Вызывает SelectionState->SetSelectedTangentHandle(KeyProxy->KeyIndex)
1333           Вызывает SelectionState->SetSelectedTangentHandleType(KeyProxy->bArriveTangent ? ESelectedTangentHandle::Arrive : ESelectedTangentHandle::Leave)
1334           Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetSelectedTangentHandle(), ESplineCoordinateSpace::World))
1336           Записывает в bVisProxyClickHandled значение true
1339       Иначе
1339         Если (VisProxy->IsA(HSplineAttributeKeyProxy::StaticGetType()))
1342           Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectAttributeValue", "Select Attribute Value"));
1344           Вызывает SelectionState->Modify()
1346           Вызывает ResetTempModes()
1348           Если (const USplineComponent* SplineComp = UpdateSelectedSplineComponent(VisProxy))
1350             Объявляет — HSplineAttributeKeyProxy* AttributeKeyProxy = static_cast<HSplineAttributeKeyProxy*>(VisProxy);
1352             Вызывает SelectionState->SetSelectedAttribute(AttributeKeyProxy->KeyIndex, SelectionState->GetSelectedAttributeName())
1353             Объявляет — const float InputKey = SplineComp->GetFloatPropertyInputKeyAtIndex(AttributeKeyProxy->KeyIndex, SelectionState->GetSelectedAttributeName());
1354             Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplineInputKey(InputKey, ESplineCoordinateSpace::World))
1356             Записывает в bVisProxyClickHandled значение true
1361 Если (bVisProxyClickHandled)
1363   Если (const USplineComponent* SplineComp = GetEditedSplineComponent())
1365     Вызывает DirtyPDICache(SplineComp)
1368   Вызывает GEditor->RedrawLevelEditingViewports(true)
1371 Возвращает bVisProxyClickHandled
```

<a id="sym-1014691"></a>

## FSplineComponentVisualizer::SetEditedSplineComponent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1374 · function

```
void FSplineComponentVisualizer::SetEditedSplineComponent(const USplineComponent * InSplineComponent)
```

AST · строки 1374–1384

```
1376 Вызывает check(SelectionState)
1377 Вызывает SelectionState->Modify()
1378 Вызывает SelectionState->Reset()
1380 Объявляет — FComponentPropertyPath SplinePropertyPath(InSplineComponent);
1381 Вызывает SelectionState->SetSplinePropertyPath(SplinePropertyPath)
1383 Вызывает DirtyPDICache(InSplineComponent)
```

<a id="sym-1014692"></a>

## FSplineComponentVisualizer::GetEditedSplineComponent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1386 · function

```
USplineComponent * FSplineComponentVisualizer::GetEditedSplineComponent() const
```

AST · строки 1386–1390

```
1388 Вызывает check(SelectionState)
1389 Возвращает Cast<USplineComponent>(SelectionState->GetSplinePropertyPath().GetComponent())
```

<a id="sym-1014693"></a>

## FSplineComponentVisualizer::GetEditedComponent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1392 · function

```
UActorComponent * FSplineComponentVisualizer::GetEditedComponent() const
```

AST · строки 1392–1395

```
1394 Возвращает Cast<UActorComponent>(GetEditedSplineComponent())
```

<a id="sym-1014694"></a>

## FSplineComponentVisualizer::GetWidgetLocation

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1397 · function

```
bool FSplineComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

AST · строки 1397–1467

```
1399 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1400 Если (SplineComp != nullptr)
1402   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1404     Возвращает false
1407   Вызывает check(SelectionState)
1409   Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1411   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1412   Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
1413   Объявляет — int32 SelectedAttributeIndex = SelectionState->GetSelectedAttributeIndex();
1415   Объявляет — int32 SelectedTangentHandle = SelectionState->GetSelectedTangentHandle();
1416   Объявляет — ESelectedTangentHandle SelectedTangentHandleType = SelectionState->GetSelectedTangentHandleType();
1417   Если (SelectedTangentHandle != INDEX_NONE)
1420     Вызывает check(SelectedTangentHandle < NumPoints)
1421     Объявляет — const auto& Point = SplineComp->GetLocationAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local);
1423     Вызывает check(SelectedTangentHandleType != ESelectedTangentHandle::None)
1424     Объявляет — const float TangentScale = GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale;
1426     Если (SelectedTangentHandleType == ESelectedTangentHandle::Leave)
1428       Объявляет — const FVector Tangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local);
1429       Записывает в OutLocation значение SplineComp->GetComponentTransform().TransformPosition(Point + Tangent * TangentScale)
1431     Иначе
1431       Если (SelectedTangentHandleType == ESelectedTangentHandle::Arrive)
1433         Объявляет — const FVector Tangent = SplineComp->GetArriveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local);
1434         Записывает в OutLocation значение SplineComp->GetComponentTransform().TransformPosition(Point - Tangent * TangentScale)
1437     Возвращает true
1439   Иначе
1439     Если (SelectedAttributeIndex != INDEX_NONE)
1442       Если (SelectedAttributeIndex >= 0 && SelectedAttributeIndex < SplineComp->GetNumberOfPropertyValues(SelectionState->GetSelectedAttributeName()))
1444         Объявляет — const float Param = SplineComp->GetFloatPropertyInputKeyAtIndex(SelectedAttributeIndex, SelectionState->GetSelectedAttributeName());
1445         Записывает в OutLocation значение SplineComp->GetLocationAtSplineInputKey(Param, ESplineCoordinateSpace::World)
1446         Возвращает true
1449     Иначе
1449       Если (LastKeyIndexSelected != INDEX_NONE)
1452         Вызывает check(LastKeyIndexSelected >= 0)
1453         Если (LastKeyIndexSelected < NumPoints)
1455           Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
1456           Записывает в OutLocation значение SplineComp->GetLocationAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World)
1457           Если (!DuplicateDelayAccumulatedDrag.IsZero())
1459             Обновляет OutLocation операцией += с DuplicateDelayAccumulatedDrag
1461           Возвращает true
1466 Возвращает false
```

<a id="sym-1014695"></a>

## FSplineComponentVisualizer::GetCustomInputCoordinateSystem

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1470 · function

```
bool FSplineComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

AST · строки 1470–1489

```
1472 Если (ViewportClient->GetWidgetCoordSystemSpace() == COORD_Local || ViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
1474   Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1475   Если (SplineComp != nullptr)
1477     Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1479       Возвращает false
1482     Вызывает check(SelectionState)
1483     Записывает в OutMatrix значение FRotationMatrix::Make(SelectionState->GetCachedRotation())
1484     Возвращает true
1488 Возвращает false
```

<a id="sym-1014696"></a>

## FSplineComponentVisualizer::IsVisualizingArchetype

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1492 · function

```
bool FSplineComponentVisualizer::IsVisualizingArchetype() const
```

AST · строки 1492–1496

```
1494 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1495 Возвращает (SplineComp && SplineComp->GetOwner() && FActorEditorUtils::IsAPreviewOrInactiveActor(SplineComp->GetOwner()))
```

<a id="sym-1014697"></a>

## FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1498 · function

```
bool FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange(const USplineComponent * Comp) const
```

AST · строки 1498–1504

```
1500 Объявляет — const int32 NumPoints = Comp->GetSplinePointsPosition().Points.Num();
1501 Вызывает check(SelectionState)
1502 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1503 Возвращает Algo::AnyOf(SelectedKeys, [NumPoints](int32 Index) { return Index >= NumPoints; })
```

<a id="sym-1014698"></a>

## FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange::__anoneb4c35250a02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1503 · function

```
FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange::__anoneb4c35250a02(int32 Index)
```

Лямбда AST · строки 1503–1503

```
1503 Захват лямбды — [NumPoints]
1503 Возвращает Index >= NumPoints
```

<a id="sym-1014699"></a>

## FSplineComponentVisualizer::IsSingleKeySelected

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1506 · function

```
bool FSplineComponentVisualizer::IsSingleKeySelected() const
```

AST · строки 1506–1515

```
1508 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1509 Вызывает check(SelectionState)
1510 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1511 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
1512 Возвращает (SplineComp != nullptr && SelectedKeys.Num() == 1 && LastKeyIndexSelected != INDEX_NONE)
```

<a id="sym-1014700"></a>

## FSplineComponentVisualizer::AreMultipleKeysSelected

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1517 · function

```
bool FSplineComponentVisualizer::AreMultipleKeysSelected() const
```

AST · строки 1517–1526

```
1519 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1520 Вызывает check(SelectionState)
1521 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1522 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
1523 Возвращает (SplineComp != nullptr && SelectedKeys.Num() > 1 && LastKeyIndexSelected != INDEX_NONE)
```

<a id="sym-1014701"></a>

## FSplineComponentVisualizer::AreKeysSelected

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1528 · function

```
bool FSplineComponentVisualizer::AreKeysSelected() const
```

AST · строки 1528–1531

```
1530 Возвращает (IsSingleKeySelected() || AreMultipleKeysSelected())
```

<a id="sym-1014702"></a>

## FSplineComponentVisualizer::HandleInputDelta

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1533 · function

```
bool FSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslateIn,FRotator & DeltaRotate,FVector & DeltaScale)
```

AST · строки 1533–1658

```
1535 Объявляет — using namespace SplineComponentVisualizerLocals;
1537 Вызывает ResetTempModes()
1539 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1540 Если (!SplineComp || !SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1542   Возвращает false
1545 Объявляет — bool bInputHandled = false;
1547 Если (IsAnySelectedKeyIndexOutOfRange(SplineComp))
1550   Вызывает EndEditing()
1551   Возвращает false
1554 Вызывает check(SelectionState)
1558 Объявляет — FVector DeltaTranslate = DeltaTranslateIn;
1564 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
1565 Объявляет — const float SnapOffsetExtent = (ViewportSettings->SnapToSurface.bEnabled) ? (ViewportSettings->SnapToSurface.SnapOffsetExtent) : (0.0f);
1566 Если (ViewportSettings->SnapToSurface.bEnabled && ViewportClient->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Translate && (ViewportClient->GetCurrentWidgetAxis() == EAxisList::Screen || ViewportClient->GetCurrentWidgetAxis() == EAxisList::XYZ) && !ViewportClient->IsOrtho())
1571   Объявляет — FHitResult HitResult;
1572   Если (RaycastWorld(SplineComp->GetWorld(), ViewportClient, Viewport, HitResult))
1574     Объявляет — FVector3d NewGizmoLocation = HitResult.ImpactPoint + ViewportSettings->SnapToSurface.SnapOffsetExtent * HitResult.ImpactNormal;
1575     Записывает в DeltaTranslate значение NewGizmoLocation - ViewportClient->GetWidgetLocation()
1579 Если (SelectionState->GetSelectedAttributeIndex() != INDEX_NONE)
1581   Записывает в bInputHandled значение TransformSelectedAttribute(EPropertyChangeType::Interactive, DeltaTranslate)
1583 Иначе
1583   Если (SelectionState->GetSelectedTangentHandle() != INDEX_NONE)
1586     Записывает в bInputHandled значение TransformSelectedTangent(EPropertyChangeType::Interactive, DeltaTranslate)
1588   Иначе
1588     Если (ViewportClient->IsAltPressed())
1590       Если (ViewportClient->GetWidgetMode() == UE::Widget::WM_Translate && ViewportClient->GetCurrentWidgetAxis() != EAxisList::None && SelectionState->GetSelectedKeys().Num() == 1)
1592         Объявляет — static const int MaxDuplicationDelay = 3;
1594         Объявляет — FVector Drag = DeltaTranslate;
1596         Если (bAllowDuplication)
1598           Объявляет — float SmallestGridSize = 1.0f;
1599           Объявляет — const TArray<float>& PosGridSizes = GEditor->GetCurrentPositionGridArray();
1600           Если (PosGridSizes.IsValidIndex(0))
1602             Записывает в SmallestGridSize значение PosGridSizes[0]
1606           Если (DuplicateDelay >= MaxDuplicationDelay || GEditor->GetGridSize() > SmallestGridSize)
1608             Обновляет Drag операцией += с DuplicateDelayAccumulatedDrag
1609             Записывает в DuplicateDelayAccumulatedDrag значение FVector::ZeroVector
1611             Записывает в bAllowDuplication значение false
1612             Записывает в bDuplicatingSplineKey значение true
1614             Вызывает DuplicateKeyForAltDrag(Drag)
1616           Иначе
1618             Операция — DuplicateDelay++
1619             Обновляет DuplicateDelayAccumulatedDrag операцией += с DeltaTranslate
1622         Иначе
1624           Вызывает UpdateDuplicateKeyForAltDrag(Drag)
1627         Записывает в bInputHandled значение true
1630     Иначе
1632       Объявляет — const bool bHasLastKey = SelectionState->GetLastKeyIndexSelected() != INDEX_NONE;
1633       Объявляет — const bool bHasSelectedKeys = SelectionState->GetSelectedKeys().Num() > 0;
1634       Если (bHasLastKey && bHasSelectedKeys)
1637         Записывает в bInputHandled значение TransformSelectedKeys(EPropertyChangeType::Interactive, DeltaTranslate, DeltaRotate, DeltaScale)
1639       Иначе
1639         Если (bHasLastKey != bHasSelectedKeys)
1642           Вызывает UE_LOG(LogSplineComponentVisualizer, Log, TEXT("Stale selection drift at TransformSelectedKeys gate -- clearing"))
1643           Вызывает ChangeSelectionState(INDEX_NONE, false)
1647 Если (bInputHandled)
1649   Если (AActor* OwnerActor = SplineComp->GetOwner())
1651     Вызывает OwnerActor->PostEditMove(false)
1654   Вызывает DirtyPDICache(SplineComp)
1657 Возвращает bInputHandled
```

<a id="sym-1014703"></a>

## FSplineComponentVisualizer::TransformSelectedTangent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1660 · function

```
bool FSplineComponentVisualizer::TransformSelectedTangent(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate)
```

AST · строки 1660–1708

```
1662 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1663 Если (SplineComp != nullptr)
1665   Вызывает check(SelectionState)
1666   Объявляет — int32 SelectedTangentHandle;
1667   Объявляет — ESelectedTangentHandle SelectedTangentHandleType;
1668   Вызывает SelectionState->GetVerifiedSelectedTangentHandle(SplineComp->GetNumberOfSplinePoints(), SelectedTangentHandle, SelectedTangentHandleType)
1670   Если (!InDeltaTranslate.IsZero())
1672     Вызывает SplineComp->Modify()
1674     Объявляет — const float TangentScale = GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale;
1676     Если (SplineComp->bAllowDiscontinuousSpline)
1678       Если (SelectedTangentHandleType == ESelectedTangentHandle::Leave)
1680         Объявляет — const FVector ArriveTangent = SplineComp->GetArriveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local);
1681         Объявляет — const FVector LeaveTangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local) + SplineComp->GetComponentTransform().InverseTransformVector(InDeltaTranslate) / TangentScale;
1682         Вызывает SplineComp->SetTangentsAtSplinePoint(SelectedTangentHandle, ArriveTangent, LeaveTangent, ESplineCoordinateSpace::Local, false)
1684       Иначе
1686         Объявляет — const FVector ArriveTangent = SplineComp->GetArriveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local) + SplineComp->GetComponentTransform().InverseTransformVector(-InDeltaTranslate) / TangentScale;
1687         Объявляет — const FVector LeaveTangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local);
1688         Вызывает SplineComp->SetTangentsAtSplinePoint(SelectedTangentHandle, ArriveTangent, LeaveTangent, ESplineCoordinateSpace::Local, false)
1691     Иначе
1693       Объявляет — const FVector Delta = (SelectedTangentHandleType == ESelectedTangentHandle::Leave) ? InDeltaTranslate : -InDeltaTranslate;
1694       Объявляет — const FVector Tangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedTangentHandle, ESplineCoordinateSpace::Local) + SplineComp->GetComponentTransform().InverseTransformVector(Delta) / TangentScale;
1695       Вызывает SplineComp->SetTangentAtSplinePoint(SelectedTangentHandle, Tangent, ESplineCoordinateSpace::Local, false)
1699   Вызывает SplineComp->UpdateSpline()
1700   Записывает в SplineComp->bSplineHasBeenEdited значение true
1702   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, InPropertyChangeType)
1704   Возвращает true
1707 Возвращает false
```

<a id="sym-1014704"></a>

## FSplineComponentVisualizer::TransformSelectedKeys

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1710 · function

```
bool FSplineComponentVisualizer::TransformSelectedKeys(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate,const FRotator & InDeltaRotate,const FVector & InDeltaScale)
```

AST · строки 1710–1786

```
1712 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1713 Если (SplineComp != nullptr)
1715   Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
1717   Вызывает check(SelectionState)
1718   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
1719   Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(NumPoints);
1720   Вызывает check(SelectedKeys.Num() > 0)
1721   Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
1723   Вызывает SplineComp->Modify()
1725   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
1727     Вызывает check(SelectedKeyIndex >= 0)
1728     Вызывает check(SelectedKeyIndex < NumPoints)
1730     Если (!InDeltaTranslate.IsZero())
1732       Объявляет — const FVector NewPosition = SplineComp->GetLocationAtSplinePoint(SelectedKeyIndex, ESplineCoordinateSpace::World) + InDeltaTranslate;
1733       Вызывает SplineComp->SetLocationAtSplinePoint(SelectedKeyIndex, NewPosition, ESplineCoordinateSpace::World, false)
1736     Если (!InDeltaRotate.IsZero())
1741       Объявляет — FQuat NewRot = SplineComp->GetQuaternionAtSplinePoint(SelectedKeyIndex, ESplineCoordinateSpace::World);
1742       Записывает в NewRot значение InDeltaRotate.Quaternion() * NewRot
1743       Вызывает SplineComp->SetQuaternionAtSplinePoint(SelectedKeyIndex, NewRot, ESplineCoordinateSpace::World, false)
1746     Если (InDeltaScale.X != 0.0f)
1748       Объявляет — const FVector NewTangent = SplineComp->GetLeaveTangentAtSplinePoint(SelectedKeyIndex, ESplineCoordinateSpace::Local) * (1.f + InDeltaScale.X);
1749       Вызывает SplineComp->SetTangentsAtSplinePoint(SelectedKeyIndex, NewTangent, NewTangent, ESplineCoordinateSpace::Local, false)
1752     Если (InDeltaScale.Y != 0.0f)
1755       Объявляет — FVector NewScale = SplineComp->GetScaleAtSplinePoint(SelectedKeyIndex);
1756       Обновляет NewScale.Y операцией *= с (1.f + InDeltaScale.Y)
1757       Вызывает SplineComp->SetScaleAtSplinePoint(SelectedKeyIndex, NewScale, false)
1760     Если (InDeltaScale.Z != 0.0f)
1763       Объявляет — FVector NewScale = SplineComp->GetScaleAtSplinePoint(SelectedKeyIndex);
1764       Обновляет NewScale.Z операцией *= с (1.f + InDeltaScale.Z)
1765       Вызывает SplineComp->SetScaleAtSplinePoint(SelectedKeyIndex, NewScale, false)
1769   Вызывает SplineComp->UpdateSpline()
1770   Записывает в SplineComp->bSplineHasBeenEdited значение true
1772   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, InPropertyChangeType)
1774   Если (!InDeltaRotate.IsZero())
1776     Вызывает SelectionState->Modify()
1777     Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World))
1780   Вызывает GEditor->RedrawLevelEditingViewports(true)
1782   Возвращает true
1785 Возвращает false
```

<a id="sym-1014705"></a>

## FSplineComponentVisualizer::TransformSelectedAttribute

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1788 · function

```
bool FSplineComponentVisualizer::TransformSelectedAttribute(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate)
```

AST · строки 1788–1829

```
1790 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1791 Если (SplineComp != nullptr)
1793   Вызывает check(SelectionState)
1794   Объявляет — const int32 SelectedAttributeIndex = SelectionState->GetSelectedAttributeIndex();
1795   Объявляет — const FName SelectedAttributeName = SelectionState->GetSelectedAttributeName();
1796   Вызывает check(SelectedAttributeIndex != INDEX_NONE)
1797   Вызывает check(SelectedAttributeName != NAME_None)
1799   Вызывает SplineComp->Modify()
1800   Если (AActor* Owner = SplineComp->GetOwner())
1802     Вызывает Owner->Modify()
1805   Объявляет — const float CurrentParam = SplineComp->GetFloatPropertyInputKeyAtIndex(SelectedAttributeIndex, SelectedAttributeName);
1806   Объявляет — const FVector CurrentPosition = SplineComp->GetLocationAtSplineInputKey(CurrentParam, ESplineCoordinateSpace::World);
1807   Объявляет — const FVector NewPosition = CurrentPosition + InDeltaTranslate;
1809   Объявляет — const float NewParam = SplineComp->FindInputKeyClosestToWorldLocation(NewPosition);
1810   Объявляет — const int32 NewIndex = SplineComp->SetFloatPropertyInputKeyAtIndex(SelectedAttributeIndex, NewParam, SelectedAttributeName);
1812   Если (NewIndex != SelectedAttributeIndex)
1815     Вызывает SelectionState->SetSelectedAttribute(NewIndex, SelectionState->GetSelectedAttributeName())
1816     Вызывает GEditor->RedrawAllViewports()
1819   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplineInputKey(NewParam, ESplineCoordinateSpace::World))
1821   Записывает в SplineComp->bSplineHasBeenEdited значение true
1822   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, InPropertyChangeType)
1823   Вызывает GEditor->RedrawLevelEditingViewports(true)
1825   Возвращает true
1828 Возвращает false
```

<a id="sym-1014706"></a>

## FSplineComponentVisualizer::HandleInputKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1831 · function

```
bool FSplineComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1831–1890

```
1833 Объявляет — bool bHandled = false;
1835 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1836 Если (SplineComp)
1838   Если (IsAnySelectedKeyIndexOutOfRange(SplineComp))
1841     Вызывает EndEditing()
1842     Возвращает false
1845   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1847     Возвращает false
1851 Если (Key == EKeys::LeftMouseButton && Event == IE_Released)
1853   Если (SplineComp != nullptr)
1855     Вызывает check(SelectionState)
1859     Если (int32 AttributeIndex = SelectionState->GetSelectedAttributeIndex(); AttributeIndex != INDEX_NONE)
1861       Объявляет — const float Param = SplineComp->GetFloatPropertyInputKeyAtIndex(AttributeIndex, SelectionState->GetSelectedAttributeName());
1863       Вызывает SelectionState->Modify()
1864       Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplineInputKey(Param, ESplineCoordinateSpace::World))
1866     Иначе
1868       Объявляет — int32 Index = SelectionState->GetSelectedTangentHandle();
1869       Если (Index == INDEX_NONE)
1872         Записывает в Index значение SelectionState->GetLastKeyIndexSelected()
1875       Вызывает SelectionState->Modify()
1876       Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(Index, ESplineCoordinateSpace::World))
1881   Вызывает ResetAllowDuplication()
1884 Если (Event == IE_Pressed)
1886   Записывает в bHandled значение SplineComponentVisualizerActions->ProcessCommandBindings(Key, FSlateApplication::Get().GetModifierKeys(), false)
1889 Возвращает bHandled
```

<a id="sym-1014707"></a>

## FSplineComponentVisualizer::HandleModifiedClick

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1892 · function

```
bool FSplineComponentVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 1892–1976

```
1894 Если (const USplineComponent* SplineComp = GetEditedSplineComponent(); SplineComp && !SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1897   Возвращает false
1900 Если (Click.IsControlDown())
1902   Объявляет — ESplineComponentSnapMode SnapMode;
1904   Если (GetSnapToActorMode(SnapMode))
1906     Вызывает ResetTempModes()
1908     Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
1910       Объявляет — HActor* ActorProxy = static_cast<HActor*>(HitProxy);
1911       Вызывает SnapKeyToActor(ActorProxy->Actor, SnapMode)
1914     Возвращает true
1919 Вызывает ResetTempModes()
1975 Возвращает false
```

<a id="sym-1014708"></a>

## FSplineComponentVisualizer::HandleBoxSelect

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 1979 · function

```
bool FSplineComponentVisualizer::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1979–2026

```
1981 Объявляет — const FScopedTransaction Transaction(LOCTEXT("HandleBoxSelect", "Box Select Spline Points"));
1983 Вызывает check(SelectionState)
1984 Вызывает SelectionState->Modify()
1986 Вызывает ResetTempModes()
1988 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
1989 Если (SplineComp != nullptr)
1991   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
1993     Возвращает false
1996   Объявляет — bool bSelectionChanged = false;
1997   Объявляет — bool bAppendToSelection = InViewportClient->IsShiftPressed();
1999   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2000   Объявляет — int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2003   Цикл — for (int32 KeyIdx = 0; KeyIdx < NumPoints; KeyIdx++)
2005     Объявляет — const FVector Pos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2007     Если (InBox.IsInside(Pos))
2009       Если (!bAppendToSelection || !SelectedKeys.Contains(KeyIdx))
2011         Вызывает ChangeSelectionState(KeyIdx, bAppendToSelection)
2012         Записывает в bAppendToSelection значение true
2013         Записывает в bSelectionChanged значение true
2018   Если (bSelectionChanged)
2020     Вызывает SelectionState->ClearSelectedSegmentIndex()
2021     Вызывает SelectionState->ClearSelectedTangentHandle()
2025 Возвращает true
```

<a id="sym-1014709"></a>

## FSplineComponentVisualizer::HandleFrustumSelect

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2028 · function

```
bool FSplineComponentVisualizer::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 2028–2077

```
2030 Объявляет — const FScopedTransaction Transaction(LOCTEXT("HandleFrustumSelect", "Frustum Select Spline Points"));
2032 Вызывает check(SelectionState)
2033 Вызывает SelectionState->Modify()
2035 Вызывает ResetTempModes()
2037 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2038 Если (SplineComp != nullptr)
2040   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
2042     Возвращает false
2045   Объявляет — bool bSelectionChanged = false;
2046   Объявляет — bool bAppendToSelection = InViewportClient->IsShiftPressed();
2048   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2049   Объявляет — int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2052   Цикл — for (int32 KeyIdx = 0; KeyIdx < NumPoints; KeyIdx++)
2054     Объявляет — const FVector Pos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2056     Если (InFrustum.IntersectPoint(Pos))
2058       Если (!bAppendToSelection || !SelectedKeys.Contains(KeyIdx))
2060         Вызывает ChangeSelectionState(KeyIdx, bAppendToSelection)
2061         Записывает в bAppendToSelection значение true
2062         Записывает в bSelectionChanged значение true
2067   Если (bSelectionChanged)
2069     Вызывает SelectionState->ClearSelectedSegmentIndex()
2070     Вызывает SelectionState->ClearSelectedTangentHandle()
2073   Возвращает true
2076 Возвращает false
```

<a id="sym-1014710"></a>

## FSplineComponentVisualizer::HasFocusOnSelectionBoundingBox

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2079 · function

```
bool FSplineComponentVisualizer::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox)
```

AST · строки 2079–2111

```
2081 Вызывает OutBoundingBox.Init()
2083 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
2085   Если (!SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
2087     Возвращает false
2090   Вызывает check(SelectionState)
2091   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2092   Если (SelectedKeys.Num() > 0)
2095     Перебор — for (int32 KeyIdx : SelectedKeys)
2097       Вызывает check(KeyIdx >= 0)
2098       Вызывает check(KeyIdx < SplineComp->GetNumberOfSplinePoints())
2100       Объявляет — const FVector Pos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2102       Обновляет OutBoundingBox операцией += с Pos
2105     Записывает в OutBoundingBox значение OutBoundingBox.ExpandBy(50.f)
2106     Возвращает true
2110 Возвращает false
```

<a id="sym-1014711"></a>

## FSplineComponentVisualizer::HandleSnapTo

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2113 · function

```
bool FSplineComponentVisualizer::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

AST · строки 2113–2209

```
2115 Вызывает ResetTempModes()
2118 Если (bInUsePivot || bInUseBounds || InDestination)
2120   Возвращает false
2125 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2127 Если (SplineComp != nullptr)
2129   Вызывает check(SelectionState)
2130   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2131   Если (SelectedKeys.Num() > 0)
2133     Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2134     Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2136     Вызывает SplineComp->Modify()
2138     Объявляет — int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2140     Объявляет — bool bMovedKey = false;
2143     Перебор — for (int32 KeyIdx : SelectedKeys)
2145       Вызывает check(KeyIdx >= 0)
2146       Вызывает check(KeyIdx < NumPoints)
2148       Объявляет — FVector Direction = FVector(0.f, 0.f, -1.f);
2153       Объявляет — FHitResult Hit(1.0f);
2154       Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(MoveSplineKeyToTrace), true);
2157       Объявляет — const FVector CurrentWorldPos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2159       Если (SplineComp->GetWorld()->LineTraceSingleByChannel(Hit, CurrentWorldPos, CurrentWorldPos + Direction * WORLD_MAX, ECC_WorldStatic, Params))
2161         Вызывает SplineComp->SetLocationAtSplinePoint(KeyIdx, Hit.Location, ESplineCoordinateSpace::World, false)
2163         Если (bInAlign)
2166           Объявляет — FVector WorldUpVector = SplineComp->GetUpVectorAtSplineInputKey((float)KeyIdx, ESplineCoordinateSpace::World);
2167           Объявляет — FQuat DeltaRotate = FQuat::FindBetweenNormals(WorldUpVector, Hit.Normal);
2170           Объявляет — FVector NewTangent = SplineComp->GetLeaveTangentAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2171           Записывает в NewTangent значение DeltaRotate.RotateVector(NewTangent)
2172           Вызывает SplineComp->SetTangentAtSplinePoint(KeyIdx, NewTangent, ESplineCoordinateSpace::World, false)
2175           Объявляет — FQuat NewRot = SplineComp->GetRotationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World).Quaternion();
2176           Записывает в NewRot значение DeltaRotate * NewRot
2177           Вызывает SplineComp->SetRotationAtSplinePoint(KeyIdx, NewRot.Rotator(), ESplineCoordinateSpace::World, false)
2180         Записывает в bMovedKey значение true
2184     Если (bMovedKey)
2186       Вызывает SplineComp->UpdateSpline()
2187       Записывает в SplineComp->bSplineHasBeenEdited значение true
2189       Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
2190       Если (AActor* Owner = SplineComp->GetOwner())
2192         Вызывает Owner->PostEditMove(true)
2195       Если (bInAlign)
2197         Вызывает SelectionState->Modify()
2198         Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World))
2201       Вызывает GEditor->RedrawLevelEditingViewports(true)
2204     Возвращает true
2208 Возвращает false
```

<a id="sym-1014712"></a>

## FSplineComponentVisualizer::TrackingStopped

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2211 · function

```
void FSplineComponentVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

AST · строки 2211–2223

```
2213 Если (bInDidMove)
2216   Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2217   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ValueSet)
2218   Если (AActor* Owner = SplineComp->GetOwner())
2220     Вызывает Owner->PostEditMove(true)
```

<a id="sym-1014713"></a>

## FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2225 · function

```
void FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint(ESplineComponentSnapMode InSnapMode)
```

AST · строки 2225–2365

```
2227 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SnapToNearestSplinePoint", "Snap To Nearest Spline Point"));
2229 Вызывает ResetTempModes()
2231 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2232 Вызывает check(SplineComp != nullptr)
2233 Вызывает check(SelectionState)
2234 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2235 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
2236 Вызывает check(LastKeyIndexSelected != INDEX_NONE)
2237 Вызывает check(LastKeyIndexSelected >= 0)
2238 Вызывает check(LastKeyIndexSelected < SplineComp->GetNumberOfSplinePoints())
2239 Вызывает check(SelectedKeys.Num() == 1)
2240 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2242 Объявляет — const FVector WorldPos = SplineComp->GetLocationAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World);
2244 Объявляет — double NearestDistanceSquared = 0.0f;
2245 Объявляет — USplineComponent* NearestSplineComp = nullptr;
2246 Объявляет — int32 NearestKeyIndex = INDEX_NONE;
2248 Объявляет — static const double SnapTol = 5000.0f;
2249 Объявляет — double SnapTolSquared = SnapTol * SnapTol;
2251 Объявляет — auto UpdateNearestKey = [WorldPos, SnapTolSquared, &NearestDistanceSquared, &NearestSplineComp, &NearestKeyIndex](USplineComponent* InSplineComp, int InKeyIdx) { const FVector TestKeyWorldPos = InSplineComp->GetLocationAtSplinePoint(InKeyIdx, ESplineCoordinateSpace::World); double TestDistanceSquared = FVector::DistSquared(TestKeyWorldPos, WorldPos); if (TestDistanceSquared < SnapTolSquared && (NearestKeyIndex == INDEX_NONE || TestDistanceSquared < NearestDistanceSquared)) { NearestDistanceSquared = TestDistanceSquared; NearestSplineComp = InSplineComp; NearestKeyIndex = InKeyIdx; } };
2266 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2269 Объявляет — TSet<int32> IgnoreIndices;
2270 Вызывает IgnoreIndices.Add(LastKeyIndexSelected)
2271 Объявляет — int32 PrevIndex = LastKeyIndexSelected - 1;
2272 Объявляет — int32 NextIndex = LastKeyIndexSelected + 1;
2274 Если (PrevIndex >= 0)
2276   Вызывает IgnoreIndices.Add(PrevIndex)
2278 Иначе
2278   Если (SplineComp->IsClosedLoop())
2280     Вызывает IgnoreIndices.Add(NumPoints - 1)
2283 Если (NextIndex < NumPoints)
2285   Вызывает IgnoreIndices.Add(NextIndex)
2287 Иначе
2287   Если (SplineComp->IsClosedLoop())
2289     Вызывает IgnoreIndices.Add(0)
2292 Цикл — for (int32 KeyIdx = 0; KeyIdx < NumPoints; KeyIdx++)
2294   Если (!IgnoreIndices.Contains(KeyIdx))
2296     Вызывает UpdateNearestKey(SplineComp, KeyIdx)
2302 Объявляет — auto IsValidAndVisible = [](const USplineComponent* Comp) { return (Comp && !Comp->IsBeingDestroyed() && Comp->IsVisibleInEditor() && Comp->GetOwner() && IsValid(Comp->GetOwner()) && !Comp->GetOwner()->IsHiddenEd()); };
2310 Цикл — for (TObjectIterator<USplineComponent> SplineIt; SplineIt; ++SplineIt)
2312   Объявляет — USplineComponent* TestComponent = *SplineIt;
2315   Если (TestComponent && TestComponent != SplineComp && IsValidAndVisible(TestComponent) && !FMath::IsNearlyZero(TestComponent->Bounds.SphereRadius))
2318     Объявляет — FBox TestComponentBoundingBox = TestComponent->Bounds.GetBox().ExpandBy(FVector(SnapTol, SnapTol, SnapTol));
2320     Если (TestComponentBoundingBox.IsInsideOrOn(WorldPos))
2322       Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2323       Цикл — for (int32 KeyIdx = 0; KeyIdx < NumPoints; KeyIdx++)
2325         Вызывает UpdateNearestKey(TestComponent, KeyIdx)
2331 Если (!NearestSplineComp || NearestKeyIndex == INDEX_NONE)
2333   Вызывает UE_LOGF(LogSplineComponentVisualizer, Warning, "No nearest spline point found.")
2334   Завершает вызов без значения
2338 Объявляет — const FVector NearestWorldPos = SplineComp->GetLocationAtSplinePoint(NearestKeyIndex, ESplineCoordinateSpace::World);
2339 Объявляет — FVector NearestWorldUpVector(0.0f, 0.0f, 1.0f);
2340 Объявляет — FVector NearestWorldTangent(0.0f, 1.0f, 0.0f);
2341 Объявляет — FVector NearestWorldScale(1.0f, 1.0f, 1.0f);
2342 Объявляет — USplineMetadata* NearestSplineMetadata = nullptr;
2344 Если (InSnapMode == ESplineComponentSnapMode::AlignToTangent || InSnapMode == ESplineComponentSnapMode::AlignPerpendicularToTangent)
2347   Записывает в NearestWorldTangent значение SplineComp->GetArriveTangentAtSplinePoint(NearestKeyIndex, ESplineCoordinateSpace::World)
2350   Записывает в NearestWorldUpVector значение NearestSplineComp->GetUpVectorAtSplinePoint(NearestKeyIndex, ESplineCoordinateSpace::World)
2353   Если (InSnapMode == ESplineComponentSnapMode::AlignToTangent)
2355     Объявляет — const FVector NearestScale = SplineComp->GetScaleAtSplinePoint(NearestKeyIndex);
2356     Записывает в NearestWorldScale значение SplineComp->GetComponentTransform().GetScale3D() * NearestScale
2360   Объявляет — USplineMetadata* SplineMetadata = SplineComp->GetSplinePointsMetadata();
2361   Записывает в NearestSplineMetadata значение SplineMetadata ? NearestSplineComp->GetSplinePointsMetadata() : nullptr
2364 Вызывает SnapKeyToTransform(InSnapMode, NearestWorldPos, NearestWorldUpVector, NearestWorldTangent, NearestWorldScale, NearestSplineMetadata, NearestKeyIndex)
```

<a id="sym-1014714"></a>

## FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint::__anoneb4c35250b02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2252 · function

```
FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint::__anoneb4c35250b02(USplineComponent* InSplineComp, int InKeyIdx)
```

Лямбда AST · строки 2252–2262

```
2251 Захват лямбды — [WorldPos, SnapTolSquared, &NearestDistanceSquared, &NearestSplineComp, &NearestKeyIndex]
2253 Объявляет — const FVector TestKeyWorldPos = InSplineComp->GetLocationAtSplinePoint(InKeyIdx, ESplineCoordinateSpace::World);
2254 Объявляет — double TestDistanceSquared = FVector::DistSquared(TestKeyWorldPos, WorldPos);
2256 Если (TestDistanceSquared < SnapTolSquared && (NearestKeyIndex == INDEX_NONE || TestDistanceSquared < NearestDistanceSquared))
2258   Записывает в NearestDistanceSquared значение TestDistanceSquared
2259   Записывает в NearestSplineComp значение InSplineComp
2260   Записывает в NearestKeyIndex значение InKeyIdx
```

<a id="sym-1014715"></a>

## FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint::__anoneb4c35250c02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2303 · function

```
FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint::__anoneb4c35250c02(const USplineComponent* Comp)
```

Лямбда AST · строки 2303–2306

```
2302 Захват лямбды — []
2304 Возвращает (Comp && !Comp->IsBeingDestroyed() && Comp->IsVisibleInEditor() && Comp->GetOwner() && IsValid(Comp->GetOwner()) && !Comp->GetOwner()->IsHiddenEd())
```

<a id="sym-1014716"></a>

## FSplineComponentVisualizer::OnSnapKeyToActor

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2367 · function

```
void FSplineComponentVisualizer::OnSnapKeyToActor(const ESplineComponentSnapMode InSnapMode)
```

AST · строки 2367–2371

```
2369 Вызывает ResetTempModes()
2370 Вызывает SetSnapToActorMode(true, InSnapMode)
```

<a id="sym-1014717"></a>

## FSplineComponentVisualizer::SnapKeyToActor

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2373 · function

```
void FSplineComponentVisualizer::SnapKeyToActor(const AActor * InActor,const ESplineComponentSnapMode InSnapMode)
```

AST · строки 2373–2386

```
2375 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SnapToActor", "Snap To Actor"));
2377 Если (InActor && IsSingleKeySelected())
2379   Объявляет — const FVector ActorLocation = InActor->GetActorLocation();
2380   Объявляет — const FVector ActorUpVector = InActor->GetActorUpVector();
2381   Объявляет — const FVector ActorForwardVector = InActor->GetActorForwardVector();
2382   Объявляет — const FVector UniformScale(1.0f, 1.0f, 1.0f);
2384   Вызывает SnapKeyToTransform(InSnapMode, ActorLocation, ActorUpVector, ActorForwardVector, UniformScale)
```

<a id="sym-1014718"></a>

## FSplineComponentVisualizer::SnapKeyToTransform

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2388 · function

```
void FSplineComponentVisualizer::SnapKeyToTransform(const ESplineComponentSnapMode InSnapMode,const FVector & InWorldPos,const FVector & InWorldUpVector,const FVector & InWorldForwardVector,const FVector & InScale,const USplineMetadata * InCopySplineMetadata,const int32 InCopySplineMetadataKey)
```

AST · строки 2388–2487

```
2396 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2397 Вызывает check(SplineComp != nullptr)
2398 Вызывает check(SelectionState)
2399 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2400 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2401 Вызывает check(SelectedKeys.Num() == 1)
2402 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2404 Вызывает SplineComp->Modify()
2405 Если (AActor* Owner = SplineComp->GetOwner())
2407   Вызывает Owner->Modify()
2411 Вызывает SplineComp->SetLocationAtSplinePoint(LastKeyIndexSelected, InWorldPos, ESplineCoordinateSpace::World, false)
2413 Если (InSnapMode == ESplineComponentSnapMode::AlignToTangent || InSnapMode == ESplineComponentSnapMode::AlignPerpendicularToTangent)
2416   Объявляет — const FVector WorldUpVector = InWorldUpVector.GetSafeNormal();
2417   Объявляет — const FVector WorldForwardVector = InWorldForwardVector.GetSafeNormal();
2420   Объявляет — FVector NewTangent = WorldForwardVector;
2422   Если (InSnapMode == ESplineComponentSnapMode::AlignPerpendicularToTangent)
2425     Объявляет — const FQuat DeltaRotate(WorldUpVector, UE_HALF_PI);
2426     Записывает в NewTangent значение DeltaRotate.RotateVector(NewTangent)
2429   Объявляет — const FVector Tangent = SplineComp->GetArriveTangentAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World);
2432   Объявляет — double CurrentAngle = FMath::Acos(FVector::DotProduct(Tangent, NewTangent) / Tangent.Size());
2433   Если (CurrentAngle > UE_HALF_PI)
2435     Записывает в NewTangent значение SplineComp->GetComponentTransform().GetRotation().Inverse().RotateVector(NewTangent * -1.0f) * Tangent.Size()
2437   Иначе
2439     Записывает в NewTangent значение SplineComp->GetComponentTransform().GetRotation().Inverse().RotateVector(NewTangent) * Tangent.Size()
2443   Вызывает SplineComp->SetTangentAtSplinePoint(LastKeyIndexSelected, NewTangent, ESplineCoordinateSpace::Local, false)
2446   Объявляет — const FQuat Rot = FQuat::FindBetweenNormals(FVector(0.0f, 0.0f, 1.0f), WorldUpVector);
2447   Вызывает SplineComp->SetRotationAtSplinePoint(LastKeyIndexSelected, Rot.Rotator(), ESplineCoordinateSpace::World, false)
2450   Если (InSnapMode == ESplineComponentSnapMode::AlignToTangent)
2452     Объявляет — const FVector SplineCompScale = SplineComp->GetComponentTransform().GetScale3D();
2453     Объявляет — FVector NewScale;
2454     Записывает в NewScale.X значение FMath::IsNearlyZero(SplineCompScale.X) ? InScale.X : InScale.X / SplineCompScale.X
2455     Записывает в NewScale.Y значение FMath::IsNearlyZero(SplineCompScale.Y) ? InScale.Y : InScale.Y / SplineCompScale.Y
2456     Записывает в NewScale.Z значение FMath::IsNearlyZero(SplineCompScale.Z) ? InScale.Z : InScale.Z / SplineCompScale.Z
2457     Вызывает SplineComp->SetScaleAtSplinePoint(LastKeyIndexSelected, NewScale, false)
2463 Если (InCopySplineMetadata)
2465   Если (USplineMetadata* SplineMetadata = SplineComp->GetSplinePointsMetadata())
2467     Вызывает SplineMetadata->CopyPoint(InCopySplineMetadata, InCopySplineMetadataKey, LastKeyIndexSelected)
2471 Вызывает SplineComp->UpdateSpline()
2472 Записывает в SplineComp->bSplineHasBeenEdited значение true
2474 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
2475 Если (AActor* Owner = SplineComp->GetOwner())
2477   Вызывает Owner->PostEditMove(true)
2480 Если (InSnapMode == ESplineComponentSnapMode::AlignToTangent || InSnapMode == ESplineComponentSnapMode::AlignPerpendicularToTangent)
2482   Вызывает SelectionState->Modify()
2483   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World))
2486 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014719"></a>

## FSplineComponentVisualizer::OnSnapAllToAxis

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2489 · function

```
void FSplineComponentVisualizer::OnSnapAllToAxis(EAxis::Type InAxis)
```

AST · строки 2489–2514

```
2491 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SnapAllToSelectedAxis", "Snap All To Selected Axis"));
2493 Вызывает ResetTempModes()
2495 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2496 Вызывает check(SplineComp != nullptr)
2497 Вызывает check(SelectionState)
2498 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2499 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2500 Вызывает check(SelectedKeys.Num() == 1)
2501 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2502 Вызывает check(InAxis == EAxis::X || InAxis == EAxis::Y || InAxis == EAxis::Z)
2504 Объявляет — TArray<int32> SnapKeys;
2505 Цикл — for (int32 KeyIdx = 0; KeyIdx < SplineComp->GetNumberOfSplinePoints(); KeyIdx++)
2507   Если (KeyIdx != LastKeyIndexSelected)
2509     Вызывает SnapKeys.Add(KeyIdx)
2513 Вызывает SnapKeysToLastSelectedAxisPosition(InAxis, SnapKeys)
```

<a id="sym-1014720"></a>

## FSplineComponentVisualizer::OnSnapSelectedToAxis

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2516 · function

```
void FSplineComponentVisualizer::OnSnapSelectedToAxis(EAxis::Type InAxis)
```

AST · строки 2516–2539

```
2518 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SnapSelectedToLastAxis", "Snap Selected To Axis"));
2520 Вызывает ResetTempModes()
2522 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2523 Вызывает check(SelectionState)
2524 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2525 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2526 Вызывает check(SplineComp != nullptr)
2527 Вызывает check(SelectedKeys.Num() > 1)
2529 Объявляет — TArray<int32> SnapKeys;
2530 Перебор — for (int32 KeyIdx : SelectedKeys)
2532   Если (KeyIdx != LastKeyIndexSelected)
2534     Вызывает SnapKeys.Add(KeyIdx)
2538 Вызывает SnapKeysToLastSelectedAxisPosition(InAxis, SnapKeys)
```

<a id="sym-1014721"></a>

## FSplineComponentVisualizer::OnStraightenKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2541 · function

```
void FSplineComponentVisualizer::OnStraightenKey(int32 Direction)
```

AST · строки 2541–2573

```
2543 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Straighten To Previous", "Straighten Points Toward Previous"));
2545 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2546 Вызывает check(SplineComp != nullptr)
2547 Вызывает check(SelectionState)
2548 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2549 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2551 Перебор — for (int32 CurrentKey : SelectedKeys)
2553   Объявляет — int32 ToKey = CurrentKey + Direction;
2554   Если (ToKey != INDEX_NONE && ToKey < SplineComp->GetNumberOfSplinePoints())
2556     Вызывает StraightenKey(CurrentKey, ToKey)
2560 Вызывает SplineComp->UpdateSpline()
2561 Записывает в SplineComp->bSplineHasBeenEdited значение true
2563 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
2564 Если (AActor* OwnerActor = SplineComp->GetOwner())
2566   Вызывает OwnerActor->PostEditMove(true)
2569 Вызывает SelectionState->Modify()
2570 Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World))
2572 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014722"></a>

## FSplineComponentVisualizer::StraightenKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2575 · function

```
void FSplineComponentVisualizer::StraightenKey(int32 KeyToStraighten,int32 KeyToStraightenToward)
```

AST · строки 2575–2588

```
2577 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2578 Вызывает check(SplineComp != nullptr)
2580 Объявляет — const FVector::FReal TangentLength = SplineComp->GetTangentAtSplinePoint(KeyToStraighten, ESplineCoordinateSpace::Local).Length();
2581 Объявляет — FVector StraightenLocation = SplineComp->GetLocationAtSplinePoint(KeyToStraighten, ESplineCoordinateSpace::Local);
2582 Объявляет — FVector TowardLocation = SplineComp->GetLocationAtSplinePoint(KeyToStraightenToward, ESplineCoordinateSpace::Local);
2583 Объявляет — FVector Direction = TowardLocation - StraightenLocation;
2584 Вызывает Direction.Normalize()
2586 Объявляет — FVector NewTangent = Direction * TangentLength * (KeyToStraighten > KeyToStraightenToward ? 1 : -1);
2587 Вызывает SplineComp->SetTangentAtSplinePoint(KeyToStraighten, -NewTangent, ESplineCoordinateSpace::Local)
```

<a id="sym-1014723"></a>

## FSplineComponentVisualizer::OnToggleSnapTangentAdjustment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2590 · function

```
void FSplineComponentVisualizer::OnToggleSnapTangentAdjustment()
```

AST · строки 2590–2608

```
2592 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2593 Вызывает check(SplineComp != nullptr)
2595 Вызывает SplineComp->Modify()
2596 Если (AActor* Owner = SplineComp->GetOwner())
2598   Вызывает Owner->Modify()
2601 Записывает в SplineComp->bAdjustTangentsOnSnap значение !SplineComp->bAdjustTangentsOnSnap
2603 Объявляет — TArray<FProperty*> Properties = SplineProperties;
2604 Вызывает Properties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USplineComponent, bAdjustTangentsOnSnap)))
2605 Вызывает NotifyPropertiesModified(SplineComp, Properties)
2607 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014724"></a>

## FSplineComponentVisualizer::IsSnapTangentAdjustment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2610 · function

```
bool FSplineComponentVisualizer::IsSnapTangentAdjustment() const
```

AST · строки 2610–2614

```
2612 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2613 Возвращает SplineComp ? SplineComp->bAdjustTangentsOnSnap : false
```

<a id="sym-1014725"></a>

## FSplineComponentVisualizer::SnapKeysToLastSelectedAxisPosition

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2616 · function

```
void FSplineComponentVisualizer::SnapKeysToLastSelectedAxisPosition(const EAxis::Type InAxis,TArray<int32> InSnapKeys)
```

AST · строки 2616–2674

```
2618 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2619 Вызывает check(SplineComp != nullptr)
2620 Вызывает check(SelectionState)
2621 Вызывает check(InAxis == EAxis::X || InAxis == EAxis::Y || InAxis == EAxis::Z)
2622 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2624 Вызывает SplineComp->Modify()
2625 Если (AActor* Owner = SplineComp->GetOwner())
2627   Вызывает Owner->Modify()
2630 Объявляет — const FVector WorldPos = SplineComp->GetLocationAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World);
2632 Перебор — for (int32 KeyIdx : InSnapKeys)
2634   Если (KeyIdx >= 0 && KeyIdx < SplineComp->GetNumberOfSplinePoints())
2637     Объявляет — FVector NewWorldPos = SplineComp->GetLocationAtSplinePoint(KeyIdx, ESplineCoordinateSpace::World);
2638     Если (InAxis == EAxis::X)
2640       Записывает в NewWorldPos.X значение WorldPos.X
2642     Иначе
2642       Если (InAxis == EAxis::Y)
2644         Записывает в NewWorldPos.Y значение WorldPos.Y
2646       Иначе
2648         Записывает в NewWorldPos.Z значение WorldPos.Z
2651     Вызывает SplineComp->SetLocationAtSplinePoint(KeyIdx, NewWorldPos, ESplineCoordinateSpace::World)
2654     Если (SplineComp->bAdjustTangentsOnSnap)
2656       Вызывает SplineComp->SetSplinePointType(KeyIdx, ConvertInterpCurveModeToSplinePointType(CIM_CurveAuto))
2661 Вызывает SplineComp->UpdateSpline()
2662 Записывает в SplineComp->bSplineHasBeenEdited значение true
2664 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
2665 Если (AActor* Owner = SplineComp->GetOwner())
2667   Вызывает Owner->PostEditMove(true)
2670 Вызывает SelectionState->Modify()
2671 Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World))
2673 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014726"></a>

## FSplineComponentVisualizer::EndEditing

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2676 · function

```
void FSplineComponentVisualizer::EndEditing()
```

AST · строки 2676–2694

```
2679 Если (!GIsTransacting)
2681   Вызывает check(SelectionState)
2682   Вызывает SelectionState->Modify()
2684   Если (USplineComponent* SplineComp = GetEditedSplineComponent())
2686     Вызывает ChangeSelectionState(INDEX_NONE, false)
2687     Вызывает SelectionState->ClearSelectedSegmentIndex()
2688     Вызывает SelectionState->ClearSelectedTangentHandle()
2690   Вызывает SelectionState->SetSplinePropertyPath(FComponentPropertyPath())
2692   Вызывает ResetTempModes()
```

<a id="sym-1014727"></a>

## FSplineComponentVisualizer::ResetTempModes

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2696 · function

```
void FSplineComponentVisualizer::ResetTempModes()
```

Передаёт управление SetSnapToActorMode с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2696–2699

```
2698 Вызывает SetSnapToActorMode(false)
```

<a id="sym-1014728"></a>

## FSplineComponentVisualizer::SetSnapToActorMode

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2701 · function

```
void FSplineComponentVisualizer::SetSnapToActorMode(const bool bInIsSnappingToActor,const ESplineComponentSnapMode InSnapMode)
```

AST · строки 2701–2705

```
2703 Записывает в bIsSnappingToActor значение bInIsSnappingToActor
2704 Записывает в SnapToActorMode значение InSnapMode
```

<a id="sym-1014729"></a>

## FSplineComponentVisualizer::GetSnapToActorMode

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2707 · function

```
bool FSplineComponentVisualizer::GetSnapToActorMode(ESplineComponentSnapMode & OutSnapMode) const
```

AST · строки 2707–2711

```
2709 Записывает в OutSnapMode значение SnapToActorMode
2710 Возвращает bIsSnappingToActor
```

<a id="sym-1014730"></a>

## FSplineComponentVisualizer::OnDuplicateKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2713 · function

```
void FSplineComponentVisualizer::OnDuplicateKey()
```

AST · строки 2713–2800

```
2715 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateSplinePoint", "Duplicate Spline Point"));
2717 Вызывает ResetTempModes()
2719 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2720 Вызывает check(SplineComp != nullptr)
2721 Вызывает check(SelectionState)
2722 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2723 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2724 Вызывает check(SelectionState->GetSelectedKeys().Num() > 0)
2725 Вызывает check(SelectionState->GetSelectedKeys().Contains(LastKeyIndexSelected))
2727 Вызывает SplineComp->Modify()
2728 Если (AActor* Owner = SplineComp->GetOwner())
2730   Вызывает Owner->Modify()
2734 Объявляет — TArray<int32> SelectedKeysSorted;
2735 Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
2737   Вызывает SelectedKeysSorted.Add(SelectedKeyIndex)
2739 Вызывает SelectedKeysSorted.Sort([](int32 A, int32 B) { return A > B; })
2742 Перебор — for (int32 SelectedKeyIndex : SelectedKeysSorted)
2744   Вызывает check(SelectedKeyIndex >= 0)
2745   Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
2747   Объявляет — const int32 InsertIndex = SelectedKeyIndex + 1;
2749   Объявляет — FSplinePoint NewPoint = SplineComp->GetSplinePointAt(SelectedKeyIndex, ESplineCoordinateSpace::Local);
2750   Вызывает SplineComp->AddSplinePointAtIndex(NewPoint.Position, InsertIndex, ESplineCoordinateSpace::Local, false)
2751   Вызывает SplineComp->SetScaleAtSplinePoint(InsertIndex, NewPoint.Scale, false)
2752   Вызывает SplineComp->SetQuaternionAtSplinePoint(InsertIndex, NewPoint.Rotation.Quaternion(), ESplineCoordinateSpace::Local, false)
2753   Вызывает SplineComp->SetTangentsAtSplinePoint(InsertIndex, NewPoint.ArriveTangent, NewPoint.LeaveTangent, ESplineCoordinateSpace::Local, false)
2754   Вызывает SplineComp->SetSplinePointType(InsertIndex, NewPoint.Type, false)
2758   Если (USplineMetadata* Metadata = SplineComp->GetSplinePointsMetadata())
2760     Вызывает Metadata->CopyPoint(Metadata, SelectedKeyIndex, InsertIndex)
2764 Вызывает SelectionState->Modify()
2767 Объявляет — TSet<int32>& NewSelectedKeys = SelectionState->ModifySelectedKeys();
2768 Вызывает NewSelectedKeys.Empty()
2769 Объявляет — int32 Offset = SelectedKeysSorted.Num();
2770 Перебор — for (int32 SelectedKeyIndex : SelectedKeysSorted)
2772   Вызывает NewSelectedKeys.Add(SelectedKeyIndex + Offset)
2774   Если (SelectionState->GetLastKeyIndexSelected() == SelectedKeyIndex)
2776     Вызывает SelectionState->SetLastKeyIndexSelected(SelectionState->GetLastKeyIndexSelected() + Offset)
2779   Операция — Offset--
2783 Вызывает SelectionState->ClearSelectedTangentHandle()
2785 Вызывает SplineComp->UpdateSpline()
2786 Записывает в SplineComp->bSplineHasBeenEdited значение true
2788 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
2789 Если (AActor* Owner = SplineComp->GetOwner())
2791   Вызывает Owner->PostEditMove(true)
2794 Если (NewSelectedKeys.Num() == 1)
2796   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
2799 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014731"></a>

## FSplineComponentVisualizer::OnDuplicateKey::__anoneb4c35250d02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2739 · function

```
FSplineComponentVisualizer::OnDuplicateKey::__anoneb4c35250d02(int32 A, int32 B)
```

Лямбда AST · строки 2739–2739

```
2739 Захват лямбды — []
2739 Возвращает A > B
```

<a id="sym-1014732"></a>

## FSplineComponentVisualizer::CanAddKeyToSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2802 · function

```
bool FSplineComponentVisualizer::CanAddKeyToSegment() const
```

AST · строки 2802–2813

```
2804 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2805 Если (SplineComp == nullptr)
2807   Возвращает false
2810 Вызывает check(SelectionState)
2811 Объявляет — int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
2812 Возвращает (SelectedSegmentIndex != INDEX_NONE && SelectedSegmentIndex >=0 && SelectedSegmentIndex < SplineComp->GetNumberOfSplineSegments())
```

<a id="sym-1014733"></a>

## FSplineComponentVisualizer::OnAddKeyToSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2815 · function

```
void FSplineComponentVisualizer::OnAddKeyToSegment()
```

AST · строки 2815–2836

```
2817 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSplinePoint", "Add Spline Point"));
2819 Вызывает ResetTempModes()
2821 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2822 Вызывает check(SplineComp != nullptr)
2823 Вызывает check(SelectionState)
2824 Вызывает check(SelectionState->GetSelectedTangentHandle() == INDEX_NONE)
2825 Вызывает check(SelectionState->GetSelectedTangentHandleType() == ESelectedTangentHandle::None)
2827 Вызывает SelectionState->Modify()
2829 Вызывает SplineComp->UpdateSpline()
2831 Вызывает SplitSegment(SelectionState->GetSelectedSplinePosition(), SelectionState->GetSelectedSegmentIndex())
2833 Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
2834 Вызывает SelectionState->SetSelectedSplinePosition(FVector::ZeroVector)
2835 Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
```

<a id="sym-1014734"></a>

## FSplineComponentVisualizer::DuplicateKeyForAltDrag

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2838 · function

```
bool FSplineComponentVisualizer::DuplicateKeyForAltDrag(const FVector & InDrag)
```

AST · строки 2838–2936

```
2840 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2841 Вызывает check(SplineComp != nullptr)
2842 Вызывает check(SelectionState)
2843 Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
2844 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2845 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(NumPoints);
2846 Вызывает check(SelectedKeys.Num() == 1)
2847 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2849 Вызывает SplineComp->UpdateSpline()
2853 Объявляет — static const double Angle60 = 1.0472;
2859 Объявляет — int32 CurrentIndex = LastKeyIndexSelected;
2860 Объявляет — const FVector CurrentKeyWorldPos = SplineComp->GetLocationAtSplinePoint(CurrentIndex, ESplineCoordinateSpace::World);
2863 Объявляет — bool bHasPrevKey = SplineComp->IsClosedLoop() || CurrentIndex > 0;
2864 Объявляет — double PrevAngle = 0.0f;
2865 Если (bHasPrevKey)
2868   Объявляет — int32 PrevKeyIndex = (CurrentIndex > 0 ? CurrentIndex - 1 : NumPoints - 1);
2869   Объявляет — FVector PrevKeyWorldPos = SplineComp->GetLocationAtSplinePoint(PrevKeyIndex, ESplineCoordinateSpace::World);
2870   Объявляет — FVector SegmentDirection = PrevKeyWorldPos - CurrentKeyWorldPos;
2871   Если (!SegmentDirection.IsZero())
2873     Записывает в PrevAngle значение FMath::Acos(FVector::DotProduct(InDrag, SegmentDirection) / (InDrag.Size() * SegmentDirection.Size()))
2875   Иначе
2877     Записывает в PrevAngle значение Angle60
2881 Объявляет — bool bHasNextKey = SplineComp->IsClosedLoop() || CurrentIndex + 1 < NumPoints;
2882 Объявляет — double NextAngle = 0.0f;
2883 Если (bHasNextKey)
2886   Объявляет — int32 NextKeyIndex = (CurrentIndex + 1 < NumPoints ? CurrentIndex + 1 : 0);
2887   Объявляет — FVector NextKeyWorldPos = SplineComp->GetLocationAtSplinePoint(NextKeyIndex, ESplineCoordinateSpace::World);
2888   Объявляет — FVector SegmentDirection = NextKeyWorldPos - CurrentKeyWorldPos;
2889   Если (!SegmentDirection.IsZero())
2891     Записывает в NextAngle значение FMath::Acos(FVector::DotProduct(InDrag, SegmentDirection) / (InDrag.Size() * SegmentDirection.Size()))
2893   Иначе
2895     Записывает в NextAngle значение Angle60
2900 Объявляет — int32 SegmentIndex = CurrentIndex;
2902 Если ((bHasPrevKey && bHasNextKey && PrevAngle < NextAngle) || (bHasPrevKey && !bHasNextKey && PrevAngle < Angle60) || (!bHasPrevKey && bHasNextKey && NextAngle >= Angle60))
2906   Операция — SegmentIndex--
2910 Объявляет — const int32 NumSegments = SplineComp->GetNumberOfSplineSegments();
2911 Если (SplineComp->IsClosedLoop() && SegmentIndex < 0)
2913   Записывает в SegmentIndex значение NumSegments - 1
2916 Объявляет — FVector WorldPos = CurrentKeyWorldPos + InDrag;
2919 Если (SegmentIndex >= 0 && SegmentIndex < NumSegments)
2921   Объявляет — bool bCopyFromSegmentBeginIndex = (LastKeyIndexSelected == SegmentIndex);
2922   Вызывает SplitSegment(WorldPos, SegmentIndex, bCopyFromSegmentBeginIndex)
2925 Иначе
2927   Вызывает AddSegment(WorldPos, (SegmentIndex > 0))
2928   Записывает в bUpdatingAddSegment значение true
2932 Вызывает SelectionState->Modify()
2933 Вызывает SelectionState->ClearSelectedTangentHandle()
2935 Возвращает true
```

<a id="sym-1014735"></a>

## FSplineComponentVisualizer::UpdateDuplicateKeyForAltDrag

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2938 · function

```
bool FSplineComponentVisualizer::UpdateDuplicateKeyForAltDrag(const FVector & InDrag)
```

AST · строки 2938–2950

```
2940 Если (bUpdatingAddSegment)
2942   Вызывает UpdateAddSegment(InDrag)
2944 Иначе
2946   Вызывает UpdateSplitSegment(InDrag)
2949 Возвращает true
```

<a id="sym-1014736"></a>

## FSplineComponentVisualizer::FindNearest

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2952 · function

```
float FSplineComponentVisualizer::FindNearest(const FVector & InLocalPos,int32 InSegmentIndex,FVector & OutSplinePos,FVector & OutSplineTangent) const
```

AST · строки 2952–2966

```
2954 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2955 Вызывает check(SplineComp != nullptr)
2956 Вызывает check(InSegmentIndex != INDEX_NONE)
2957 Вызывает check(InSegmentIndex >= 0)
2958 Вызывает check(InSegmentIndex < SplineComp->GetNumberOfSplineSegments())
2960 Объявляет — FVector WorldPos = SplineComp->GetComponentTransform().InverseTransformPosition(InLocalPos);
2961 Объявляет — float t = SplineComp->FindInputKeyOnSegmentClosestToWorldLocation(WorldPos, InSegmentIndex);
2962 Записывает в OutSplinePos значение SplineComp->GetLocationAtSplineInputKey(t, ESplineCoordinateSpace::Local)
2963 Записывает в OutSplineTangent значение SplineComp->GetTangentAtSplineInputKey(t, ESplineCoordinateSpace::Local)
2965 Возвращает t
```

<a id="sym-1014737"></a>

## FSplineComponentVisualizer::SplitSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 2968 · function

```
void FSplineComponentVisualizer::SplitSegment(const FVector & InWorldPos,int32 InSegmentIndex,bool bCopyFromSegmentBeginIndex)
```

AST · строки 2968–3049

```
2970 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
2971 Вызывает check(SplineComp != nullptr)
2972 Вызывает check(SelectionState)
2973 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
2974 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
2975 Вызывает check(SelectedKeys.Num() == 1)
2976 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
2977 Вызывает check(InSegmentIndex != INDEX_NONE)
2978 Вызывает check(InSegmentIndex >= 0)
2979 Вызывает check(InSegmentIndex < SplineComp->GetNumberOfSplineSegments())
2981 Вызывает SplineComp->Modify()
2982 Если (AActor* Owner = SplineComp->GetOwner())
2984   Вызывает Owner->Modify()
2988 Объявляет — FVector LocalPos = SplineComp->GetComponentTransform().InverseTransformPosition(InWorldPos);
2990 Объявляет — FVector SplinePos, SplineTangent;
2991 Объявляет — float SplineParam = FindNearest(LocalPos, InSegmentIndex, SplinePos, SplineTangent);
2992 Объявляет — float t = SplineParam - static_cast<float>(InSegmentIndex);
2994 Если (bDuplicatingSplineKey)
2996   Записывает в DuplicateCacheSplitSegmentParam значение t
2999 Объявляет — int32 SegmentBeginIndex = InSegmentIndex;
3000 Объявляет — int32 SegmentSplitIndex = InSegmentIndex + 1;
3001 Объявляет — int32 SegmentEndIndex = SegmentSplitIndex;
3002 Если (SplineComp->IsClosedLoop() && SegmentEndIndex >= SplineComp->GetNumberOfSplinePoints())
3004   Записывает в SegmentEndIndex значение 0
3008 Объявляет — FVector NewScale;
3009 Объявляет — FVector PrevScale = SplineComp->GetScaleAtSplinePoint(SegmentBeginIndex);
3010 Объявляет — FVector NextScale = SplineComp->GetScaleAtSplinePoint(SegmentEndIndex);
3011 Записывает в NewScale значение FMath::LerpStable(PrevScale, NextScale, t)
3014 Объявляет — FQuat NewRot;
3015 Объявляет — FQuat PrevRot = SplineComp->GetRotationAtSplinePoint(SegmentBeginIndex, ESplineCoordinateSpace::Local).Quaternion();
3016 Объявляет — FQuat NextRot = SplineComp->GetRotationAtSplinePoint(SegmentEndIndex, ESplineCoordinateSpace::Local).Quaternion();
3017 Записывает в NewRot значение FMath::Lerp(PrevRot, NextRot, t)
3020 Объявляет — int32 SourceIndex = bCopyFromSegmentBeginIndex ? SegmentBeginIndex : SegmentEndIndex;
3021 Объявляет — ESplinePointType::Type SourceSplinePointType = SplineComp->GetSplinePointType(SourceIndex);
3023 Объявляет — ESplinePointType::Type NewSplinePointType = SourceSplinePointType == ESplinePointType::CurveCustomTangent ? ESplinePointType::Curve : SourceSplinePointType;
3024 Вызывает SplineComp->AddSplinePointAtIndex(LocalPos, SegmentSplitIndex, ESplineCoordinateSpace::Local, false)
3025 Вызывает SplineComp->SetQuaternionAtSplinePoint(SegmentSplitIndex, NewRot, ESplineCoordinateSpace::Local, false)
3026 Вызывает SplineComp->SetScaleAtSplinePoint(SegmentSplitIndex, NewScale, false)
3027 Вызывает SplineComp->SetSplinePointType(SegmentSplitIndex, NewSplinePointType, false)
3030 Если (USplineMetadata* SplineMetadata = SplineComp->GetSplinePointsMetadata())
3032   Вызывает SplineMetadata->UpdatePoint(SegmentSplitIndex, t, SplineComp->IsClosedLoop())
3036 Вызывает ChangeSelectionState(SegmentSplitIndex, false)
3038 Вызывает SplineComp->UpdateSpline()
3039 Записывает в SplineComp->bSplineHasBeenEdited значение true
3041 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
3042 Если (AActor* Owner = SplineComp->GetOwner())
3044   Вызывает Owner->PostEditMove(true)
3048 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014738"></a>

## FSplineComponentVisualizer::UpdateSplitSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3051 · function

```
void FSplineComponentVisualizer::UpdateSplitSegment(const FVector & InDrag)
```

AST · строки 3051–3140

```
3053 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateSplitSegment", "Update Split Segment"));
3055 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3056 Вызывает check(SplineComp != nullptr)
3057 Вызывает check(SelectionState)
3058 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3059 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
3060 Вызывает check(LastKeyIndexSelected != INDEX_NONE)
3061 Вызывает check(SelectedKeys.Num() == 1)
3062 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
3065 Вызывает check(LastKeyIndexSelected > 0)
3066 Вызывает check(LastKeyIndexSelected < SplineComp->GetNumberOfSplineSegments())
3068 Вызывает SplineComp->Modify()
3069 Если (AActor* Owner = SplineComp->GetOwner())
3071   Вызывает Owner->Modify()
3074 Объявляет — int32 SegmentStartIndex = LastKeyIndexSelected - 1;
3075 Объявляет — int32 SegmentSplitIndex = LastKeyIndexSelected;
3076 Объявляет — int32 SegmentEndIndex = LastKeyIndexSelected + 1;
3079 Если (SplineComp->IsClosedLoop() && SegmentEndIndex >= SplineComp->GetNumberOfSplineSegments())
3081   Записывает в SegmentEndIndex значение 0
3085 Объявляет — const FVector CurrentWorldPos = SplineComp->GetLocationAtSplinePoint(SegmentSplitIndex, ESplineCoordinateSpace::World);
3088 Объявляет — const FVector NewWorldPos = CurrentWorldPos + InDrag;
3091 Объявляет — FVector LocalPos = SplineComp->GetComponentTransform().InverseTransformPosition(NewWorldPos);
3093 Объявляет — FVector SplinePos0, SplinePos1;
3094 Объявляет — FVector SplineTangent0, SplineTangent1;
3095 Объявляет — float t = 0.0f;
3096 Объявляет — float SplineParam0 = FindNearest(LocalPos, SegmentStartIndex, SplinePos0, SplineTangent0);
3097 Объявляет — float t0 = SplineParam0 - static_cast<float>(SegmentStartIndex);
3098 Объявляет — float SplineParam1 = FindNearest(LocalPos, SegmentSplitIndex, SplinePos1, SplineTangent1);
3099 Объявляет — float t1 = SplineParam1 - static_cast<float>(SegmentSplitIndex);
3102 Если (FVector::Distance(LocalPos, SplinePos0) < FVector::Distance(LocalPos, SplinePos1))
3104   Записывает в t значение DuplicateCacheSplitSegmentParam * t0
3106 Иначе
3108   Записывает в t значение DuplicateCacheSplitSegmentParam + (1 - DuplicateCacheSplitSegmentParam) * t1
3110 Записывает в DuplicateCacheSplitSegmentParam значение t
3113 Вызывает SplineComp->SetLocationAtSplinePoint(SegmentSplitIndex, LocalPos, ESplineCoordinateSpace::Local, false)
3116 Объявляет — const FVector PrevScale = SplineComp->GetScaleAtSplinePoint(SegmentStartIndex);
3117 Объявляет — const FVector NextScale = SplineComp->GetScaleAtSplinePoint(SegmentEndIndex);
3118 Вызывает SplineComp->SetScaleAtSplinePoint(SegmentSplitIndex, FMath::LerpStable(PrevScale, NextScale, t), false)
3121 Объявляет — ESplinePointType::Type SplinePointType = SplineComp->GetSplinePointType(SegmentSplitIndex);
3122 Объявляет — FQuat PrevRot = SplineComp->GetRotationAtSplinePoint(SegmentStartIndex, ESplineCoordinateSpace::Local).Quaternion();
3123 Объявляет — FQuat NextRot = SplineComp->GetRotationAtSplinePoint(SegmentEndIndex, ESplineCoordinateSpace::Local).Quaternion();
3124 Вызывает SplineComp->SetRotationAtSplinePoint(SegmentSplitIndex, FMath::Lerp(PrevRot, NextRot, t).Rotator(), ESplineCoordinateSpace::Local, false)
3125 Вызывает SplineComp->SetSplinePointType(SegmentSplitIndex, SplinePointType, false)
3128 Если (USplineMetadata* SplineMetadata = SplineComp->GetSplinePointsMetadata())
3130   Вызывает SplineMetadata->UpdatePoint(SegmentSplitIndex, t, SplineComp->IsClosedLoop())
3133 Вызывает SplineComp->UpdateSpline()
3134 Записывает в SplineComp->bSplineHasBeenEdited значение true
3137 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::Interactive)
3139 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014739"></a>

## FSplineComponentVisualizer::AddSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3142 · function

```
void FSplineComponentVisualizer::AddSegment(const FVector & InWorldPos,bool bAppend)
```

AST · строки 3142–3190

```
3144 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3145 Вызывает check(SplineComp != nullptr)
3147 Вызывает SplineComp->Modify()
3148 Если (AActor* Owner = SplineComp->GetOwner())
3150   Вызывает Owner->Modify()
3153 Объявляет — int32 KeyIdx = 0;
3154 Объявляет — int32 NewKeyIdx = 0;
3156 Если (bAppend)
3158   Записывает в NewKeyIdx значение SplineComp->GetNumberOfSplinePoints()
3159   Записывает в KeyIdx значение NewKeyIdx - 1
3163 Если (ConvertSplinePointTypeToInterpCurveMode(SplineComp->GetSplinePointType(KeyIdx)) == CIM_CurveUser)
3165   Вызывает SplineComp->SetSplinePointType(KeyIdx, ConvertInterpCurveModeToSplinePointType(CIM_CurveAuto), false)
3169 Объявляет — const FVector LocalPos = SplineComp->GetComponentTransform().InverseTransformPosition(InWorldPos);
3172 Объявляет — FQuat NewRot = SplineComp->GetQuaternionAtSplinePoint(KeyIdx, ESplineCoordinateSpace::Local);
3173 Объявляет — FVector NewScale = SplineComp->GetScaleAtSplinePoint(KeyIdx);
3174 Объявляет — ESplinePointType::Type NewType = SplineComp->GetSplinePointType(KeyIdx);
3176 Вызывает SplineComp->AddSplinePointAtIndex(LocalPos, NewKeyIdx, ESplineCoordinateSpace::Local, false)
3177 Вызывает SplineComp->SetQuaternionAtSplinePoint(NewKeyIdx, NewRot, ESplineCoordinateSpace::Local, false)
3178 Вызывает SplineComp->SetScaleAtSplinePoint(NewKeyIdx, NewScale, false)
3179 Вызывает SplineComp->SetSplinePointType(NewKeyIdx, NewType, false)
3182 Вызывает ChangeSelectionState(NewKeyIdx, false)
3184 Вызывает SplineComp->UpdateSpline()
3185 Записывает в SplineComp->bSplineHasBeenEdited значение true
3187 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
3189 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014740"></a>

## FSplineComponentVisualizer::UpdateAddSegment

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3192 · function

```
void FSplineComponentVisualizer::UpdateAddSegment(const FVector & InDrag)
```

AST · строки 3192–3223

```
3194 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3195 Вызывает check(SplineComp != nullptr)
3196 Вызывает check(SelectionState)
3197 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3198 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
3199 Вызывает check(SelectedKeys.Num() == 1)
3200 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
3202 Вызывает check(!SplineComp->IsClosedLoop())
3203 Вызывает check(LastKeyIndexSelected == 0 || LastKeyIndexSelected == SplineComp->GetNumberOfSplinePoints() - 1)
3205 Вызывает SplineComp->Modify()
3206 Если (AActor* Owner = SplineComp->GetOwner())
3208   Вызывает Owner->Modify()
3212 Объявляет — const FVector CurrentWorldPos = SplineComp->GetLocationAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World);
3213 Объявляет — const FVector NewWorldPos = CurrentWorldPos + InDrag;
3214 Вызывает SplineComp->SetLocationAtSplinePoint(LastKeyIndexSelected, NewWorldPos, ESplineCoordinateSpace::World)
3216 Вызывает SplineComp->UpdateSpline()
3217 Записывает в SplineComp->bSplineHasBeenEdited значение true
3220 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::Interactive)
3222 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014741"></a>

## FSplineComponentVisualizer::ResetAllowDuplication

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3225 · function

```
void FSplineComponentVisualizer::ResetAllowDuplication()
```

AST · строки 3225–3233

```
3227 Записывает в bAllowDuplication значение true
3228 Записывает в bDuplicatingSplineKey значение false
3229 Записывает в bUpdatingAddSegment значение false
3230 Записывает в DuplicateDelay значение 0
3231 Записывает в DuplicateDelayAccumulatedDrag значение FVector::ZeroVector
3232 Записывает в DuplicateCacheSplitSegmentParam значение 0.0f
```

<a id="sym-1014742"></a>

## FSplineComponentVisualizer::OnDeleteKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3235 · function

```
void FSplineComponentVisualizer::OnDeleteKey()
```

AST · строки 3235–3288

```
3237 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSplinePoint", "Delete Spline Point"));
3239 Вызывает ResetTempModes()
3241 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3242 Вызывает check(SplineComp != nullptr)
3243 Вызывает check(SelectionState)
3244 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3245 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(SplineComp->GetNumberOfSplinePoints());
3246 Вызывает check(SelectedKeys.Num() > 0)
3247 Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
3249 Вызывает SplineComp->Modify()
3250 Если (AActor* Owner = SplineComp->GetOwner())
3252   Вызывает Owner->Modify()
3256 Объявляет — TArray<int32> SelectedKeysSorted;
3257 Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3259   Вызывает SelectedKeysSorted.Add(SelectedKeyIndex)
3261 Вызывает SelectedKeysSorted.Sort([](int32 A, int32 B) { return A > B; })
3264 Перебор — for (int32 SelectedKeyIndex : SelectedKeysSorted)
3266   Вызывает SplineComp->RemoveSplinePoint(SelectedKeyIndex, false)
3270 Объявляет — const int32 LastKeyIndex = SelectedKeysSorted.Last();
3271 Вызывает ChangeSelectionState(LastKeyIndex > 1 ? LastKeyIndex - 1 : 0, false)
3272 Вызывает SelectionState->Modify()
3273 Вызывает SelectionState->ClearSelectedSegmentIndex()
3274 Вызывает SelectionState->ClearSelectedTangentHandle()
3276 Вызывает SplineComp->UpdateSpline()
3277 Записывает в SplineComp->bSplineHasBeenEdited значение true
3279 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
3280 Если (AActor* OwnerActor = SplineComp->GetOwner())
3282   Вызывает OwnerActor->PostEditMove(true)
3285 Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
3287 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014743"></a>

## FSplineComponentVisualizer::OnDeleteKey::__anoneb4c35250e02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3261 · function

```
FSplineComponentVisualizer::OnDeleteKey::__anoneb4c35250e02(int32 A, int32 B)
```

Лямбда AST · строки 3261–3261

```
3261 Захват лямбды — []
3261 Возвращает A > B
```

<a id="sym-1014744"></a>

## FSplineComponentVisualizer::CanDeleteKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3291 · function

```
bool FSplineComponentVisualizer::CanDeleteKey() const
```

AST · строки 3291–3300

```
3293 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3294 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3295 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
3296 Возвращает (SplineComp != nullptr && SelectedKeys.Num() > 0 && SelectedKeys.Num() != SplineComp->GetNumberOfSplinePoints() && LastKeyIndexSelected != INDEX_NONE)
```

<a id="sym-1014745"></a>

## FSplineComponentVisualizer::IsKeySelectionValid

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3303 · function

```
bool FSplineComponentVisualizer::IsKeySelectionValid() const
```

AST · строки 3303–3311

```
3305 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3306 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3307 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
3308 Возвращает (SplineComp != nullptr && SelectedKeys.Num() > 0 && LastKeyIndexSelected != INDEX_NONE)
```

<a id="sym-1014746"></a>

## FSplineComponentVisualizer::OnLockAxis

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3313 · function

```
void FSplineComponentVisualizer::OnLockAxis(EAxis::Type InAxis)
```

AST · строки 3313–3320

```
3315 Объявляет — const FScopedTransaction Transaction(LOCTEXT("LockAxis", "Lock Axis"));
3317 Вызывает ResetTempModes()
3319 Записывает в AddKeyLockedAxis значение InAxis
```

<a id="sym-1014747"></a>

## FSplineComponentVisualizer::IsLockAxisSet

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3322 · function

```
bool FSplineComponentVisualizer::IsLockAxisSet(EAxis::Type Index) const
```

AST · строки 3322–3325

```
3324 Возвращает (Index == AddKeyLockedAxis)
```

<a id="sym-1014748"></a>

## FSplineComponentVisualizer::OnResetToAutomaticTangent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3327 · function

```
void FSplineComponentVisualizer::OnResetToAutomaticTangent(EInterpCurveMode Mode)
```

AST · строки 3327–3365

```
3329 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetToAutomaticTangent", "Reset to Automatic Tangent"));
3331 Вызывает ResetTempModes()
3333 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3334 Если (SplineComp != nullptr)
3336   Вызывает check(SelectionState)
3338   Вызывает SplineComp->Modify()
3339   Если (AActor* Owner = SplineComp->GetOwner())
3341     Вызывает Owner->Modify()
3344   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3345   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3347     Если (SplineComponentVisualizerLocals::IsCurvePointType(SplineComp->GetSplinePointType(SelectedKeyIndex)))
3349       Вызывает SplineComp->SetSplinePointType(SelectedKeyIndex, ConvertInterpCurveModeToSplinePointType(Mode), false)
3353   Вызывает SplineComp->UpdateSpline()
3354   Записывает в SplineComp->bSplineHasBeenEdited значение true
3356   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
3357   Если (AActor* OwnerActor = SplineComp->GetOwner())
3359     Вызывает OwnerActor->PostEditMove(true)
3362   Вызывает SelectionState->Modify()
3363   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
```

<a id="sym-1014749"></a>

## FSplineComponentVisualizer::CanResetToAutomaticTangent

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3368 · function

```
bool FSplineComponentVisualizer::CanResetToAutomaticTangent(EInterpCurveMode Mode) const
```

AST · строки 3368–3385

```
3370 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3371 Если (SplineComp != nullptr && SelectionState != nullptr && SelectionState->GetLastKeyIndexSelected() != INDEX_NONE)
3373   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3374   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3376     Объявляет — ESplinePointType::Type CurrentMode = SplineComp->GetSplinePointType(SelectedKeyIndex);
3377     Если (SplineComponentVisualizerLocals::IsCurvePointType(CurrentMode) && ConvertSplinePointTypeToInterpCurveMode(CurrentMode) != Mode)
3379       Возвращает true
3384 Возвращает false
```

<a id="sym-1014750"></a>

## FSplineComponentVisualizer::OnSetKeyType

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3388 · function

```
void FSplineComponentVisualizer::OnSetKeyType(EInterpCurveMode Mode)
```

AST · строки 3388–3425

```
3390 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointType", "Set Spline Point Type"));
3392 Вызывает ResetTempModes()
3394 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3395 Если (SplineComp != nullptr)
3397   Вызывает check(SelectionState)
3399   Вызывает SplineComp->Modify()
3400   Если (AActor* Owner = SplineComp->GetOwner())
3402     Вызывает Owner->Modify()
3405   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3406   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3408     Вызывает check(SelectedKeyIndex >= 0)
3409     Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
3410     Вызывает SplineComp->SetSplinePointType(SelectedKeyIndex, ConvertInterpCurveModeToSplinePointType(Mode), false)
3413   Вызывает SplineComp->UpdateSpline()
3414   Записывает в SplineComp->bSplineHasBeenEdited значение true
3416   Вызывает NotifyPropertiesModified(SplineComp, SplineProperties)
3417   Если (AActor* OwnerActor = SplineComp->GetOwner())
3419     Вызывает OwnerActor->PostEditMove(true)
3422   Вызывает SelectionState->Modify()
3423   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
```

<a id="sym-1014751"></a>

## FSplineComponentVisualizer::IsKeyTypeSet

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3428 · function

```
bool FSplineComponentVisualizer::IsKeyTypeSet(EInterpCurveMode Mode) const
```

AST · строки 3428–3450

```
3430 Если (IsKeySelectionValid())
3432   Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3433   Вызывает check(SplineComp != nullptr)
3434   Вызывает check(SelectionState)
3436   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3437   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3439     Вызывает check(SelectedKeyIndex >= 0)
3440     Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
3441     Объявляет — const ESplinePointType::Type SelectedPointCurveType = SplineComp->GetSplinePointType(SelectedKeyIndex);
3442     Если ((Mode == CIM_CurveAuto && SplineComponentVisualizerLocals::IsCurvePointType(SelectedPointCurveType)) || SelectedPointCurveType == ConvertInterpCurveModeToSplinePointType(Mode))
3444       Возвращает true
3449 Возвращает false
```

<a id="sym-1014752"></a>

## FSplineComponentVisualizer::OnSetVisualizeRollAndScale

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3453 · function

```
void FSplineComponentVisualizer::OnSetVisualizeRollAndScale()
```

AST · строки 3453–3471

```
3455 Вызывает ResetTempModes()
3457 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3458 Вызывает check(SplineComp != nullptr)
3460 Вызывает SplineComp->Modify()
3461 Если (AActor* Owner = SplineComp->GetOwner())
3463   Вызывает Owner->Modify()
3466 Записывает в SplineComp->bShouldVisualizeScale значение !SplineComp->bShouldVisualizeScale
3468 Вызывает NotifyPropertyModified(SplineComp, FindFProperty<FProperty>(USplineComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USplineComponent, bShouldVisualizeScale)))
3470 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014753"></a>

## FSplineComponentVisualizer::IsVisualizingRollAndScale

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3474 · function

```
bool FSplineComponentVisualizer::IsVisualizingRollAndScale() const
```

AST · строки 3474–3479

```
3476 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3478 Возвращает SplineComp ? SplineComp->bShouldVisualizeScale : false
```

<a id="sym-1014754"></a>

## FSplineComponentVisualizer::OnSetDiscontinuousSpline

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3482 · function

```
void FSplineComponentVisualizer::OnSetDiscontinuousSpline()
```

AST · строки 3482–3511

```
3484 Вызывает ResetTempModes()
3486 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3487 Вызывает check(SplineComp != nullptr)
3489 Вызывает SplineComp->Modify()
3490 Если (AActor* Owner = SplineComp->GetOwner())
3492   Вызывает Owner->Modify()
3495 Записывает в SplineComp->bAllowDiscontinuousSpline значение !SplineComp->bAllowDiscontinuousSpline
3498 Если (!SplineComp->bAllowDiscontinuousSpline)
3500   Цикл — for (int Index = 0; Index < SplineComp->GetNumberOfSplinePoints(); Index++)
3502     Вызывает SplineComp->SetTangentAtSplinePoint(Index, SplineComp->GetLeaveTangentAtSplinePoint(Index, ESplineCoordinateSpace::Local), ESplineCoordinateSpace::Local, false)
3506 Объявляет — TArray<FProperty*> Properties = SplineProperties;
3507 Вызывает Properties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USplineComponent, bAllowDiscontinuousSpline)))
3508 Вызывает NotifyPropertiesModified(SplineComp, Properties)
3510 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014755"></a>

## FSplineComponentVisualizer::IsDiscontinuousSpline

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3514 · function

```
bool FSplineComponentVisualizer::IsDiscontinuousSpline() const
```

AST · строки 3514–3519

```
3516 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3518 Возвращает SplineComp ? SplineComp->bAllowDiscontinuousSpline : false
```

<a id="sym-1014756"></a>

## FSplineComponentVisualizer::OnToggleClosedLoop

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3522 · function

```
void FSplineComponentVisualizer::OnToggleClosedLoop()
```

AST · строки 3522–3542

```
3524 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleClosedLoop", "Toggle Closed Loop"));
3526 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3527 Вызывает check(SplineComp != nullptr)
3529 Вызывает SplineComp->Modify()
3530 Если (AActor* Owner = SplineComp->GetOwner())
3532   Вызывает Owner->Modify()
3535 Вызывает SplineComp->SetClosedLoop(!SplineComp->IsClosedLoop())
3537 Объявляет — TArray<FProperty*> Properties = SplineProperties;
3538 Вызывает Properties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USplineComponent, bClosedLoop)))
3539 Вызывает NotifyPropertiesModified(SplineComp, Properties)
3541 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014757"></a>

## FSplineComponentVisualizer::IsClosedLoop

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3544 · function

```
bool FSplineComponentVisualizer::IsClosedLoop() const
```

AST · строки 3544–3548

```
3546 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3547 Возвращает SplineComp ? SplineComp->IsClosedLoop() : false
```

<a id="sym-1014758"></a>

## FSplineComponentVisualizer::OnResetToDefault

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3550 · function

```
void FSplineComponentVisualizer::OnResetToDefault()
```

AST · строки 3550–3582

```
3552 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetToDefault", "Reset to Default"));
3554 Вызывает ResetTempModes()
3556 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3557 Вызывает check(SplineComp != nullptr)
3558 Вызывает check(SelectionState)
3560 Вызывает SplineComp->Modify()
3561 Вызывает SplineComp->ResetToDefault()
3563 Если (AActor* Owner = SplineComp->GetOwner())
3565   Вызывает Owner->Modify()
3568 Записывает в SplineComp->bSplineHasBeenEdited значение false
3571 Вызывает ChangeSelectionState(0, false)
3572 Вызывает SelectionState->Modify()
3573 Вызывает SelectionState->ClearSelectedSegmentIndex()
3574 Вызывает SelectionState->ClearSelectedTangentHandle()
3576 Если (AActor* Owner = SplineComp->GetOwner())
3578   Вызывает Owner->PostEditMove(true)
3581 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014759"></a>

## FSplineComponentVisualizer::CanResetToDefault

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3585 · function

```
bool FSplineComponentVisualizer::CanResetToDefault() const
```

AST · строки 3585–3596

```
3587 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3588 Если (SplineComp != nullptr)
3590   Возвращает SplineComp->CanResetToDefault()
3592 Иначе
3594   Возвращает false
```

<a id="sym-1014760"></a>

## FSplineComponentVisualizer::OnAddAttributeKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3598 · function

```
void FSplineComponentVisualizer::OnAddAttributeKey()
```

AST · строки 3598–3631

```
3600 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributePoint", "Add Attribute Point"));
3602 Вызывает ResetTempModes()
3604 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3605 Вызывает check(SplineComp != nullptr)
3606 Вызывает check(SelectionState)
3608 Вызывает SelectionState->Modify()
3610 Вызывает SplineComp->Modify()
3611 Если (AActor* Owner = SplineComp->GetOwner())
3613   Вызывает Owner->Modify()
3616 Объявляет — const float NearestParam = SplineComp->FindInputKeyClosestToWorldLocation(SelectionState->GetSelectedSplinePosition());
3617 Объявляет — const float CurrentValue = SplineComp->GetFloatPropertyAtSplineInputKey(NearestParam, SelectionState->GetSelectedAttributeName());
3618 Объявляет — const int32 NewAttributeIndex = SplineComp->AddFloatPropertyAtSplineInputKey(NearestParam, CurrentValue, SelectionState->GetSelectedAttributeName());
3621 Если (NewAttributeIndex != INDEX_NONE)
3623   Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
3624   Вызывает SelectionState->SetSelectedAttribute(NewAttributeIndex, SelectionState->GetSelectedAttributeName())
3625   Вызывает SelectionState->SetSelectedSplinePosition(FVector::ZeroVector)
3626   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplineInputKey(NearestParam, ESplineCoordinateSpace::World))
3629 Записывает в SplineComp->bSplineHasBeenEdited значение true
3630 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ArrayAdd)
```

<a id="sym-1014761"></a>

## FSplineComponentVisualizer::CanAddAttributeKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3633 · function

```
bool FSplineComponentVisualizer::CanAddAttributeKey() const
```

AST · строки 3633–3638

```
3635 Вызывает check (SelectionState)
3636 Объявляет — const USplineComponent* SplineComp = GetEditedSplineComponent();
3637 Возвращает SplineComp && SplineComp->SupportsAttributes() && SelectionState->GetSelectedAttributeIndex() == INDEX_NONE && SelectionState->GetSelectedAttributeName() != NAME_None
```

<a id="sym-1014762"></a>

## FSplineComponentVisualizer::OnDeleteAttributeKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3640 · function

```
void FSplineComponentVisualizer::OnDeleteAttributeKey()
```

AST · строки 3640–3680

```
3642 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveAttributePoint", "Remove Attribute Point"));
3644 Вызывает ResetTempModes()
3646 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3647 Вызывает check(SplineComp != nullptr)
3648 Вызывает check(SelectionState)
3650 Вызывает SelectionState->Modify()
3652 Вызывает SplineComp->Modify()
3653 Если (AActor* Owner = SplineComp->GetOwner())
3655   Вызывает Owner->Modify()
3658 Вызывает SplineComp->RemovePropertyAtIndex(SelectionState->GetSelectedAttributeIndex(), SelectionState->GetSelectedAttributeName())
3661 Если (const int32 NumAttributeValues = SplineComp->GetNumberOfPropertyValues(SelectionState->GetSelectedAttributeName()); NumAttributeValues < 1)
3664   Вызывает ChangeSelectionState(0, false)
3665   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
3667 Иначе
3670   Вызывает SelectionState->SetSelectedAttribute(FMath::Clamp(SelectionState->GetSelectedAttributeIndex(), 0, NumAttributeValues - 1), SelectionState->GetSelectedAttributeName())
3671   Объявляет — const float NewParam = SplineComp->GetFloatPropertyInputKeyAtIndex(SelectionState->GetSelectedAttributeIndex(), SelectionState->GetSelectedAttributeName());
3672   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplineInputKey(NewParam, ESplineCoordinateSpace::World))
3675 Записывает в SplineComp->bSplineHasBeenEdited значение true
3676 Вызывает NotifyPropertiesModified(SplineComp, SplineProperties, EPropertyChangeType::ArrayRemove)
3679 Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1014763"></a>

## FSplineComponentVisualizer::CanDeleteAttributeKey

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3682 · function

```
bool FSplineComponentVisualizer::CanDeleteAttributeKey() const
```

AST · строки 3682–3687

```
3684 Вызывает check (SelectionState)
3685 Объявляет — const USplineComponent* SplineComp = GetEditedSplineComponent();
3686 Возвращает SplineComp && SplineComp->SupportsAttributes() && SelectionState->GetSelectedAttributeIndex() != INDEX_NONE && SelectionState->GetSelectedAttributeName() != NAME_None
```

<a id="sym-1014764"></a>

## FSplineComponentVisualizer::HandleSelectFirstLastSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3689 · function

```
bool FSplineComponentVisualizer::HandleSelectFirstLastSplinePoint(USplineComponent * InSplineComponent,bool bFirstPoint)
```

AST · строки 3689–3706

```
3691 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectFirstSplinePoint", "Select First Spline Point"));
3693 Вызывает check(InSplineComponent)
3694 Вызывает check(SelectionState)
3696 Объявляет — bool bResetEditedSplineComponent = false;
3697 Если (GetEditedSplineComponent() != InSplineComponent)
3699   Вызывает SetEditedSplineComponent(InSplineComponent)
3700   Записывает в bResetEditedSplineComponent значение true
3703 Вызывает OnSelectFirstLastSplinePoint(bFirstPoint)
3705 Возвращает bResetEditedSplineComponent
```

<a id="sym-1014765"></a>

## FSplineComponentVisualizer::HandleSelectPrevNextSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3708 · function

```
void FSplineComponentVisualizer::HandleSelectPrevNextSplinePoint(bool bNext,bool bAddToSelection)
```

Передаёт управление OnSelectPrevNextSplinePoint с аргументами bNext, bAddToSelection. Сам вызов записан как отдельная инструкция.

AST · строки 3708–3711

```
3710 Вызывает OnSelectPrevNextSplinePoint(bNext, bAddToSelection)
```

<a id="sym-1014766"></a>

## FSplineComponentVisualizer::HandleSelectAllSplinePoints

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3713 · function

```
bool FSplineComponentVisualizer::HandleSelectAllSplinePoints(USplineComponent * InSplineComponent)
```

AST · строки 3713–3730

```
3715 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectAllSplinePoints", "Select All Spline Points"));
3717 Вызывает check(InSplineComponent)
3718 Вызывает check(SelectionState)
3720 Объявляет — bool bResetEditedSplineComponent = false;
3721 Если (GetEditedSplineComponent() != InSplineComponent)
3723   Вызывает SetEditedSplineComponent(InSplineComponent)
3724   Записывает в bResetEditedSplineComponent значение true
3727 Вызывает OnSelectAllSplinePoints()
3729 Возвращает bResetEditedSplineComponent
```

<a id="sym-1014767"></a>

## FSplineComponentVisualizer::OnSelectFirstLastSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3732 · function

```
void FSplineComponentVisualizer::OnSelectFirstLastSplinePoint(bool bFirstPoint)
```

AST · строки 3732–3746

```
3734 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectFirstSplinePoint", "Select First Spline Point"));
3736 Вызывает ResetTempModes()
3738 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
3740   Объявляет — const int32 NumSplinePoints = SplineComp->GetNumberOfSplinePoints();
3741   Если (NumSplinePoints > 0)
3743     Вызывает SelectSplinePoint(bFirstPoint ? 0 : NumSplinePoints - 1, false)
```

<a id="sym-1014768"></a>

## FSplineComponentVisualizer::OnSelectPrevNextSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3748 · function

```
void FSplineComponentVisualizer::OnSelectPrevNextSplinePoint(bool bNextPoint,bool bAddToSelection)
```

AST · строки 3748–3800

```
3750 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSplinePoint", "Select Spline Point"));
3752 Вызывает ResetTempModes()
3754 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
3756   Если (AreKeysSelected())
3758     Объявляет — const int32 NumSplinePoints = SplineComp->GetNumberOfSplinePoints();
3759     Вызывает check(SelectionState)
3760     Объявляет — const int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(NumSplinePoints);
3762     Объявляет — int32 SelectIndex = INDEX_NONE;
3763     Объявляет — const int32 Step = bNextPoint ? 1 : -1;
3764     Объявляет — auto WrapKeys = [&NumSplinePoints](int32 Key) { return (Key >= NumSplinePoints ? 0 : (Key < 0 ? NumSplinePoints - 1 : Key)); };
3766     Цикл — for (int32 Index = WrapKeys(LastKeyIndexSelected + Step); Index != LastKeyIndexSelected; Index = WrapKeys(Index + Step))
3768       Если (!bAddToSelection || !SelectionState->IsSplinePointSelected(Index))
3770         Записывает в SelectIndex значение Index
3771         Выходит из ближайшего цикла или switch — break;
3775     Если (SelectIndex != INDEX_NONE)
3777       Если (!bAddToSelection)
3779         Вызывает SelectSplinePoint(SelectIndex, false)
3781       Иначе
3784         Вызывает check(SelectionState)
3785         Вызывает SelectionState->Modify()
3787         Объявляет — TSet<int32>& SelectedKeys = SelectionState->ModifySelectedKeys();
3788         Вызывает SelectedKeys.Add(SelectIndex)
3790         Вызывает SelectionState->SetLastKeyIndexSelected(SelectIndex)
3791         Вызывает SelectionState->ClearSelectedSegmentIndex()
3792         Вызывает SelectionState->ClearSelectedTangentHandle()
3793         Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
3795         Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014769"></a>

## FSplineComponentVisualizer::OnSelectPrevNextSplinePoint::__anoneb4c35250f02

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3764 · function

```
FSplineComponentVisualizer::OnSelectPrevNextSplinePoint::__anoneb4c35250f02(int32 Key)
```

Лямбда AST · строки 3764–3764

```
3764 Захват лямбды — [&NumSplinePoints]
3764 Возвращает (Key >= NumSplinePoints ? 0 : (Key < 0 ? NumSplinePoints - 1 : Key))
```

<a id="sym-1014770"></a>

## FSplineComponentVisualizer::SetCachedRotation

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3802 · function

```
void FSplineComponentVisualizer::SetCachedRotation(const FQuat & NewRotation)
```

AST · строки 3802–3807

```
3804 Вызывает check(SelectionState)
3805 Вызывает SelectionState->Modify()
3806 Вызывает SelectionState->SetCachedRotation(NewRotation)
```

<a id="sym-1014771"></a>

## FSplineComponentVisualizer::SelectSplinePoint

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3809 · function

```
void FSplineComponentVisualizer::SelectSplinePoint(int32 SelectIndex,bool bAddToSelection)
```

AST · строки 3809–3832

```
3811 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSplinePoint", "Select Spline Point"));
3813 Вызывает ResetTempModes()
3815 Вызывает check(SelectionState)
3817 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
3819   Если (SelectIndex != INDEX_NONE)
3821     Вызывает SelectionState->Modify()
3823     Вызывает ChangeSelectionState(SelectIndex, bAddToSelection)
3825     Вызывает SelectionState->ClearSelectedSegmentIndex()
3826     Вызывает SelectionState->ClearSelectedTangentHandle()
3827     Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
3829     Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014772"></a>

## FSplineComponentVisualizer::OnSelectAllSplinePoints

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3834 · function

```
void FSplineComponentVisualizer::OnSelectAllSplinePoints()
```

AST · строки 3834–3863

```
3836 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectAllSplinePoints", "Select All Spline Points"));
3838 Вызывает ResetTempModes()
3840 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
3842   Объявляет — int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
3844   Вызывает check(SelectionState)
3845   Вызывает SelectionState->Modify()
3847   Объявляет — TSet<int32>& SelectedKeys = SelectionState->ModifySelectedKeys();
3848   Вызывает SelectedKeys.Empty()
3851   Цикл — for (int32 KeyIdx = 0; KeyIdx < NumPoints; KeyIdx++)
3853     Вызывает SelectedKeys.Add(KeyIdx)
3856   Вызывает SelectionState->SetLastKeyIndexSelected(NumPoints - 1)
3857   Вызывает SelectionState->ClearSelectedSegmentIndex()
3858   Вызывает SelectionState->ClearSelectedTangentHandle()
3859   Вызывает SelectionState->SetCachedRotation(SplineComp->GetQuaternionAtSplinePoint(SelectionState->GetLastKeyIndexSelected(), ESplineCoordinateSpace::World))
3861   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014773"></a>

## FSplineComponentVisualizer::CanSelectSplinePoints

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3865 · function

```
bool FSplineComponentVisualizer::CanSelectSplinePoints() const
```

AST · строки 3865–3869

```
3867 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3868 Возвращает (SplineComp != nullptr)
```

<a id="sym-1014774"></a>

## FSplineComponentVisualizer::GenerateContextMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3871 · function

```
TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateContextMenu() const
```

AST · строки 3871–3885

```
3873 Если (const USplineComponent* SplineComp = GetEditedSplineComponent(); SplineComp && !SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComp))
3876   Возвращает nullptr
3879 Объявляет — FMenuBuilder MenuBuilder(true, SplineComponentVisualizerActions);
3881 Вызывает GenerateContextMenuSections(MenuBuilder)
3883 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
3884 Возвращает MenuWidget
```

<a id="sym-1014775"></a>

## FSplineComponentVisualizer::GenerateContextMenuSections

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3887 · function

```
void FSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

AST · строки 3887–3980

```
3889 Вызывает InMenuBuilder.BeginSection("SplinePointEdit", LOCTEXT("SplinePoint", "Spline Point"))
3891 Объявляет — USplineComponent* SplineComp = GetEditedSplineComponent();
3892 Если (SplineComp != nullptr)
3894   Вызывает check(SelectionState)
3896   Если (SelectionState->GetSelectedSegmentIndex() != INDEX_NONE)
3898     Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AddKey)
3900   Иначе
3900     Если (SelectionState->GetLastKeyIndexSelected() != INDEX_NONE)
3902       Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().DeleteKey)
3903       Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().DuplicateKey)
3905       Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("SelectSplinePoints", "Select Spline Points"), LOCTEXT("SelectSplinePointsTooltip", "Select spline point."), FNewMenuDelegate::CreateSP(this, &FSplineComponentVisualizer::GenerateSelectSplinePointsSubMenu))
3910       Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("SplinePointType", "Spline Point Type"), LOCTEXT("SplinePointTypeTooltip", "Define the type of the spline point."), FNewMenuDelegate::CreateSP(this, &FSplineComponentVisualizer::GenerateSplinePointTypeSubMenu))
3916       Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
3917       Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
3919         Вызывает check(SelectedKeyIndex >= 0)
3920         Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
3921         Если (SplineComponentVisualizerLocals::IsCurvePointType(SplineComp->GetSplinePointType(SelectedKeyIndex)))
3923           Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("ResetToAutomaticTangent", "Reset to Automatic Tangent"), LOCTEXT("ResetToAutomaticTangentTooltip", "Reset the spline point tangent to an automatically generated value."), FNewMenuDelegate::CreateSP(this, &FSplineComponentVisualizer::GenerateTangentTypeSubMenu))
3927           Выходит из ближайшего цикла или switch — break;
3931       Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("SplineGenerate", "Spline Generation Panel"), LOCTEXT("SplineGenerateTooltip", "Opens up a spline generation panel to easily create basic shapes with splines"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<FSplineComponentVisualizer*>(this), &FSplineComponentVisualizer::CreateSplineGeneratorPanel), FCanExecuteAction::CreateLambda([] { return true; }) ) )
3942 Вызывает InMenuBuilder.EndSection()
3944 Вызывает InMenuBuilder.BeginSection("Transform")
3946 Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().FocusViewportToSelection)
3948 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("SplineSnapAlign", "Snap/Align"), LOCTEXT("SplineSnapAlignTooltip", "Snap align options."), FNewMenuDelegate::CreateSP(this, &FSplineComponentVisualizer::GenerateSnapAlignSubMenu))
3960 Вызывает InMenuBuilder.EndSection()
3962 Вызывает InMenuBuilder.BeginSection("Spline", LOCTEXT("Spline", "Spline"))
3964 Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().ToggleClosedLoop)
3965 Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().ResetToDefault)
3967 Вызывает InMenuBuilder.EndSection()
3969 Вызывает InMenuBuilder.BeginSection("Visualization", LOCTEXT("Visualization", "Visualization"))
3971 Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().VisualizeRollAndScale)
3972 Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().DiscontinuousSpline)
3974 Вызывает InMenuBuilder.EndSection()
3976 Если (SplineComp && SplineComp->SupportsAttributes())
3978   Вызывает GenerateAttributeMenuSection(InMenuBuilder)
```

<a id="sym-1014776"></a>

## FSplineComponentVisualizer::GenerateContextMenuSections::__anoneb4c35251002

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3937 · function

```
FSplineComponentVisualizer::GenerateContextMenuSections::__anoneb4c35251002
```

Лямбда AST · строки 3937–3937

```
3937 Захват лямбды — []
3937 Возвращает true
```

<a id="sym-1014777"></a>

## FSplineComponentVisualizer::GenerateSelectSplinePointsSubMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3982 · function

```
void FSplineComponentVisualizer::GenerateSelectSplinePointsSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 3982–3989

```
3984 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SelectAll)
3985 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SelectPrevSplinePoint)
3986 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SelectNextSplinePoint)
3987 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AddPrevSplinePoint)
3988 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AddNextSplinePoint)
```

<a id="sym-1014778"></a>

## FSplineComponentVisualizer::GenerateSplinePointTypeSubMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 3990 · function

```
void FSplineComponentVisualizer::GenerateSplinePointTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 3990–4008

```
3992 Если (const USplineComponent* SplineComp = GetEditedSplineComponent())
3994   Объявляет — const TArray<ESplinePointType::Type> EnabledSplinePointTypes = SplineComp->GetEnabledSplinePointTypes();
3995   Если (EnabledSplinePointTypes.Contains(ESplinePointType::Curve))
3997     Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetKeyToCurve)
3999   Если (EnabledSplinePointTypes.Contains(ESplinePointType::Linear))
4001     Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetKeyToLinear)
4003   Если (EnabledSplinePointTypes.Contains(ESplinePointType::Constant))
4005     Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetKeyToConstant)
```

<a id="sym-1014779"></a>

## FSplineComponentVisualizer::GenerateTangentTypeSubMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4010 · function

```
void FSplineComponentVisualizer::GenerateTangentTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 4010–4014

```
4012 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().ResetToUnclampedTangent)
4013 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().ResetToClampedTangent)
```

<a id="sym-1014780"></a>

## FSplineComponentVisualizer::GenerateSnapAlignSubMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4016 · function

```
void FSplineComponentVisualizer::GenerateSnapAlignSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 4016–4056

```
4018 Вызывает MenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().SnapToFloor)
4019 Вызывает MenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().AlignToFloor)
4020 Вызывает MenuBuilder.AddSeparator()
4021 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapKeyToNearestSplinePoint)
4022 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AlignKeyToNearestSplinePoint)
4023 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AlignKeyPerpendicularToNearestSplinePoint)
4024 Вызывает MenuBuilder.AddSeparator()
4025 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapKeyToActor)
4026 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AlignKeyToActor)
4027 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AlignKeyPerpendicularToActor)
4028 Вызывает MenuBuilder.AddSeparator()
4030 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
4032   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedY)
4033   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedZ)
4034   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedX)
4035   Вызывает MenuBuilder.AddSeparator()
4036   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedY)
4037   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedZ)
4038   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedX)
4040 Иначе
4042   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedX)
4043   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedY)
4044   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapAllToSelectedZ)
4045   Вызывает MenuBuilder.AddSeparator()
4046   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedX)
4047   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedY)
4048   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SnapToLastSelectedZ)
4051 Вызывает MenuBuilder.AddSeparator()
4052 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().StraightenToNext)
4053 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().StraightenToPrevious)
4054 Вызывает MenuBuilder.AddSeparator()
4055 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().ToggleSnapTangentAdjustments)
```

<a id="sym-1014781"></a>

## FSplineComponentVisualizer::GenerateLockAxisSubMenu

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4058 · function

```
void FSplineComponentVisualizer::GenerateLockAxisSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 4058–4073

```
4060 Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisNone)
4061 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
4063   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisY)
4064   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisZ)
4065   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisX)
4067 Иначе
4069   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisX)
4070   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisY)
4071   Вызывает MenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().SetLockedAxisZ)
```

<a id="sym-1014782"></a>

## FSplineComponentVisualizer::GenerateAttributeMenuSection

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4075 · function

```
void FSplineComponentVisualizer::GenerateAttributeMenuSection(FMenuBuilder & InMenuBuilder) const
```

AST · строки 4075–4095

```
4077 Вызывает InMenuBuilder.BeginSection("Attributes", LOCTEXT("Attributes", "Attributes"))
4079 Вызывает InMenuBuilder.AddWidget(GenerateChannelWidget().ToSharedRef(), FText::GetEmpty(), true)
4081 Если (SelectionState)
4083   Если (SelectionState->GetSelectedAttributeIndex() == INDEX_NONE)
4085     Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().AddAttributeKey)
4087   Иначе
4089     Вызывает InMenuBuilder.AddWidget(GenerateAttributeEditorWidget().ToSharedRef(), FText::GetEmpty(), true)
4090     Вызывает InMenuBuilder.AddMenuEntry(FSplineComponentVisualizerCommands::Get().DeleteAttributeKey)
4094 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1014783"></a>

## FSplineComponentVisualizer::GenerateChannelWidget

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4097 · function

```
TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateChannelWidget() const
```

AST · строки 4097–4114

```
4099 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.f, 5.f) .AutoHeight() [ GenerateChannelCreatorWidget().ToSharedRef() ] + SVerticalBox::Slot() .Padding(10.f, 1.f) .AutoHeight() [ GenerateChannelSelectorWidget().ToSharedRef() ]
```

<a id="sym-1014784"></a>

## FSplineComponentVisualizer::GenerateAttributeEditorWidget

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4116 · function

```
TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateAttributeEditorWidget() const
```

AST · строки 4116–4283

```
4119 Объявляет — float LowerBound = 0.f;
4120 Объявляет — float UpperBound = 0.f;
4121 Если (const USplineComponent* SplineComp = GetEditedSplineComponent())
4123   Записывает в UpperBound значение static_cast<float>(SplineComp->GetNumberOfSplineSegments())
4126 Объявляет — auto GetParameter = [this]() -> TOptional<float> { if (USplineComponent* LocalSplineComp = GetEditedSplineComponent()) { const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE; const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None; if (AttributeIndex != INDEX_NONE && AttributeName != NAME_None) { return LocalSplineComp->GetFloatPropertyInputKeyAtIndex(AttributeIndex, AttributeName); } } return TOptional<float>(); };
4142 Объявляет — auto SetParameter = [this, LowerBound, UpperBound](float NewParameter) { if (USplineComponent* LocalSplineComp = GetEditedSplineComponent()) { if (SelectionState) { const int32 AttributeIndex = SelectionState->GetSelectedAttributeIndex(); const FName AttributeName = SelectionState->GetSelectedAttributeName(); if (AttributeIndex != INDEX_NONE && AttributeName != NAME_None) { const FScopedTransaction Transaction(LOCTEXT("SetAttributeParameter", "Set Attribute Parameter")); LocalSplineComp->Modify(); if (AActor* Owner = LocalSplineComp->GetOwner()) { Owner->Modify(); } const float NewParam = FMath::Clamp(NewParameter, LowerBound, UpperBound); SelectionState->SetCachedRotation(LocalSplineComp->GetQuaternionAtSplineInputKey(NewParam, ESplineCoordinateSpace::World)); if (const int32 NewIndex = LocalSplineComp->SetFloatPropertyInputKeyAtIndex(AttributeIndex, NewParam, AttributeName); NewIndex != AttributeIndex) { SelectionState->SetSelectedAttribute(NewIndex, SelectionState->GetSelectedAttributeName()); } LocalSplineComp->bSplineHasBeenEdited = true; NotifyPropertiesModified(LocalSplineComp, SplineProperties, EPropertyChangeType::ValueSet); GEditor->RedrawAllViewports(); } } } };
4176 Объявляет — auto GetValue = [this]() -> TOptional<float> { if (USplineComponent* LocalSplineComp = GetEditedSplineComponent()) { const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE; const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None; if (AttributeIndex != INDEX_NONE && AttributeName != NAME_None) { return LocalSplineComp->GetFloatPropertyAtIndex(AttributeIndex, AttributeName); } } return TOptional<float>(); };
4192 Объявляет — auto SetValue = [this](float NewValue) { if (USplineComponent* LocalSplineComp = GetEditedSplineComponent()) { const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE; const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None; if (AttributeIndex != INDEX_NONE && AttributeName != NAME_None) { const FScopedTransaction Transaction(LOCTEXT("SetAttributeValue", "Set Attribute Value")); LocalSplineComp->Modify(); if (AActor* Owner = LocalSplineComp->GetOwner()) { Owner->Modify(); } LocalSplineComp->SetFloatPropertyAtIndex(AttributeIndex, NewValue, AttributeName); LocalSplineComp->bSplineHasBeenEdited = true; NotifyPropertiesModified(LocalSplineComp, SplineProperties, EPropertyChangeType::ValueSet); GEditor->RedrawAllViewports(); } } };
4218 Объявляет — TSharedPtr<SVerticalBox> AttributeEditor = SNew(SVerticalBox) // Parameter editor + SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(10.f, 1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Parameter: "))) .Justification(ETextJustify::Left) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 1.f) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(100.0f) .Value_Lambda(GetParameter) .OnValueChanged_Lambda(SetParameter) .AllowSpin(true) .MinValue(LowerBound) .MinSliderValue(LowerBound) .MaxValue(UpperBound) .MaxSliderValue(UpperBound) ] ] // Value editor + SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(10.f, 1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Value: "))) .Justification(ETextJustify::Left) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 1.f) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(100.0f) .Value_Lambda(GetValue) .OnValueChanged_Lambda(SetValue) .AllowSpin(true) ] ];
4282 Возвращает AttributeEditor
```

<a id="sym-1014785"></a>

## FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251102

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4127 · function

```
TOptional<float> FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251102()
```

Лямбда AST · строки 4127–4140

```
4126 Захват лямбды — [this]
4128 Если (USplineComponent* LocalSplineComp = GetEditedSplineComponent())
4130   Объявляет — const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE;
4131   Объявляет — const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None;
4133   Если (AttributeIndex != INDEX_NONE && AttributeName != NAME_None)
4135     Возвращает LocalSplineComp->GetFloatPropertyInputKeyAtIndex(AttributeIndex, AttributeName)
4139 Возвращает TOptional<float>()
```

<a id="sym-1014786"></a>

## FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251202

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4143 · function

```
FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251202(float NewParameter)
```

Лямбда AST · строки 4143–4174

```
4142 Захват лямбды — [this, LowerBound, UpperBound]
4144 Если (USplineComponent* LocalSplineComp = GetEditedSplineComponent())
4146   Если (SelectionState)
4148     Объявляет — const int32 AttributeIndex = SelectionState->GetSelectedAttributeIndex();
4149     Объявляет — const FName AttributeName = SelectionState->GetSelectedAttributeName();
4151     Если (AttributeIndex != INDEX_NONE && AttributeName != NAME_None)
4153       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetAttributeParameter", "Set Attribute Parameter"));
4155       Вызывает LocalSplineComp->Modify()
4156       Если (AActor* Owner = LocalSplineComp->GetOwner())
4158         Вызывает Owner->Modify()
4161       Объявляет — const float NewParam = FMath::Clamp(NewParameter, LowerBound, UpperBound);
4162       Вызывает SelectionState->SetCachedRotation(LocalSplineComp->GetQuaternionAtSplineInputKey(NewParam, ESplineCoordinateSpace::World))
4163       Если (const int32 NewIndex = LocalSplineComp->SetFloatPropertyInputKeyAtIndex(AttributeIndex, NewParam, AttributeName); NewIndex != AttributeIndex)
4165         Вызывает SelectionState->SetSelectedAttribute(NewIndex, SelectionState->GetSelectedAttributeName())
4168       Записывает в LocalSplineComp->bSplineHasBeenEdited значение true
4169       Вызывает NotifyPropertiesModified(LocalSplineComp, SplineProperties, EPropertyChangeType::ValueSet)
4170       Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1014787"></a>

## FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251302

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4177 · function

```
TOptional<float> FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251302()
```

Лямбда AST · строки 4177–4190

```
4176 Захват лямбды — [this]
4178 Если (USplineComponent* LocalSplineComp = GetEditedSplineComponent())
4180   Объявляет — const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE;
4181   Объявляет — const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None;
4183   Если (AttributeIndex != INDEX_NONE && AttributeName != NAME_None)
4185     Возвращает LocalSplineComp->GetFloatPropertyAtIndex(AttributeIndex, AttributeName)
4189 Возвращает TOptional<float>()
```

<a id="sym-1014788"></a>

## FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251402

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4193 · function

```
FSplineComponentVisualizer::GenerateAttributeEditorWidget::__anoneb4c35251402(float NewValue)
```

Лямбда AST · строки 4193–4216

```
4192 Захват лямбды — [this]
4194 Если (USplineComponent* LocalSplineComp = GetEditedSplineComponent())
4196   Объявляет — const int32 AttributeIndex = SelectionState ? SelectionState->GetSelectedAttributeIndex() : INDEX_NONE;
4197   Объявляет — const FName AttributeName = SelectionState ? SelectionState->GetSelectedAttributeName() : NAME_None;
4199   Если (AttributeIndex != INDEX_NONE && AttributeName != NAME_None)
4201     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetAttributeValue", "Set Attribute Value"));
4203     Вызывает LocalSplineComp->Modify()
4204     Если (AActor* Owner = LocalSplineComp->GetOwner())
4206       Вызывает Owner->Modify()
4209     Вызывает LocalSplineComp->SetFloatPropertyAtIndex(AttributeIndex, NewValue, AttributeName)
4211     Записывает в LocalSplineComp->bSplineHasBeenEdited значение true
4212     Вызывает NotifyPropertiesModified(LocalSplineComp, SplineProperties, EPropertyChangeType::ValueSet)
4213     Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1014789"></a>

## FSplineComponentVisualizer::GenerateChannelCreatorWidget

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4285 · function

```
TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateChannelCreatorWidget() const
```

AST · строки 4285–4336

```
4287 Объявляет — TSharedPtr<SEditableTextBox> ChannelNameBox = SNew(SEditableTextBox) .HintText(FText::FromString(TEXT("Attribute Name")));
4290 Объявляет — auto OnCreateChannelPressed = [this](FName Name) -> FReply { if (USplineComponent* SplineComp = GetEditedSplineComponent()) { SplineComp->CreateFloatPropertyChannel(Name); if (SelectionState) { SelectionState->SetSelectedAttribute(INDEX_NONE, Name); GEditor->RedrawAllViewports(); } } // Necessary for existing selector widget to show new channel option. UpdateSharedAttributeNames(); return FReply::Handled(); };
4309 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.f, 1.f) .FillWidth(1) [ ChannelNameBox.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(10.f, 1.f) .AutoWidth() [ SNew(SButton) .Text(FText::FromString(TEXT("Create"))) .OnClicked_Lambda([OnCreateChannelPressed, WeakChannelNameBox = ChannelNameBox.ToWeakPtr()]() { if (TSharedPtr<SEditableTextBox> StrongChannelNameBox = WeakChannelNameBox.Pin()) { FName ChannelName(*StrongChannelNameBox->GetText().ToString()); StrongChannelNameBox->SetText(FText::GetEmpty()); return OnCreateChannelPressed(ChannelName); } return FReply::Unhandled(); }) ]
```

<a id="sym-1014790"></a>

## FSplineComponentVisualizer::GenerateChannelCreatorWidget::__anoneb4c35251502

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4291 · function

```
FReply FSplineComponentVisualizer::GenerateChannelCreatorWidget::__anoneb4c35251502(FName Name)
```

Лямбда AST · строки 4291–4307

```
4290 Захват лямбды — [this]
4292 Если (USplineComponent* SplineComp = GetEditedSplineComponent())
4294   Вызывает SplineComp->CreateFloatPropertyChannel(Name)
4296   Если (SelectionState)
4298     Вызывает SelectionState->SetSelectedAttribute(INDEX_NONE, Name)
4299     Вызывает GEditor->RedrawAllViewports()
4304 Вызывает UpdateSharedAttributeNames()
4306 Возвращает FReply::Handled()
```

<a id="sym-1014791"></a>

## FSplineComponentVisualizer::GenerateChannelCreatorWidget::__anoneb4c35251602

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4325 · function

```
FSplineComponentVisualizer::GenerateChannelCreatorWidget::__anoneb4c35251602()
```

Лямбда AST · строки 4325–4334

```
4324 Захват лямбды — [OnCreateChannelPressed, WeakChannelNameBox = ChannelNameBox.ToWeakPtr()]
4326 Если (TSharedPtr<SEditableTextBox> StrongChannelNameBox = WeakChannelNameBox.Pin())
4328   Объявляет — FName ChannelName(*StrongChannelNameBox->GetText().ToString());
4329   Вызывает StrongChannelNameBox->SetText(FText::GetEmpty())
4330   Возвращает OnCreateChannelPressed(ChannelName)
4333 Возвращает FReply::Unhandled()
```

<a id="sym-1014792"></a>

## FSplineComponentVisualizer::GenerateChannelSelectorWidget

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4338 · function

```
TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateChannelSelectorWidget() const
```

AST · строки 4338–4414

```
4340 Объявляет — TSharedPtr<SComboButton> ComboButton = SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(SelectionState->GetSelectedAttributeName().ToString()); }) .Justification(ETextJustify::Center) ];
4351 Объявляет — TSharedPtr<SHorizontalBox> ChannelSelector = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.f, 1.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Selected Channel: "))) ] + SHorizontalBox::Slot() .Padding(10.f, 1.f) .FillWidth(1) .VAlign(VAlign_Center) [ ComboButton.ToSharedRef() ];
4370 Объявляет — auto OnAttributeSelected = [this, WeakCombo = ComboButton.ToWeakPtr()](const TSharedPtr<FName>& SelectedItem, ESelectInfo::Type) { SelectionState->SetSelectedAttribute(INDEX_NONE, SelectedItem ? *SelectedItem : NAME_None); for (TPair<TWeakObjectPtr<const USplineComponent>, FPDICache>& ComponentPDICache : PDICache) { ComponentPDICache.Value.bDirty = true; } if (TSharedPtr<SComboButton> PinnedComboButton = WeakCombo.Pin()) { PinnedComboButton->SetIsOpen(false); } // Necessary to cause attribute handles to be rendered before closing the context menu GEditor->RedrawAllViewports(); };
4388 Вызывает UpdateSharedAttributeNames()
4392 Вызывает ComboButton->SetMenuContent(SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SListView<TSharedPtr<FName>>) .SelectionMode(ESelectionMode::SingleToggle) .ListItemsSource(&SharedAttributeNames) .OnGenerateRow_Lambda([](TSharedPtr<FName> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<TSharedPtr<FName>>, OwnerTable) .Padding(1.f) [ SNew(STextBlock) .Text(FText::FromName(*Item)) .Justification(ETextJustify::Center) ]; }) .OnSelectionChanged_Lambda(OnAttributeSelected) ] )
4413 Возвращает ChannelSelector
```

<a id="sym-1014793"></a>

## FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251702

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4345 · function

```
FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251702()
```

Лямбда AST · строки 4345–4347

```
4344 Захват лямбды — [this]
4346 Возвращает FText::FromString(SelectionState->GetSelectedAttributeName().ToString())
```

<a id="sym-1014794"></a>

## FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251802

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4371 · function

```
FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251802(const TSharedPtr<FName>& SelectedItem, ESelectInfo::Type)
```

Лямбда AST · строки 4371–4386

```
4370 Захват лямбды — [this, WeakCombo = ComboButton.ToWeakPtr()]
4372 Вызывает SelectionState->SetSelectedAttribute(INDEX_NONE, SelectedItem ? *SelectedItem : NAME_None)
4374 Перебор — for (TPair<TWeakObjectPtr<const USplineComponent>, FPDICache>& ComponentPDICache : PDICache)
4376   Записывает в ComponentPDICache.Value.bDirty значение true
4379 Если (TSharedPtr<SComboButton> PinnedComboButton = WeakCombo.Pin())
4381   Вызывает PinnedComboButton->SetIsOpen(false)
4385 Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1014795"></a>

## FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251902

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4400 · function

```
FSplineComponentVisualizer::GenerateChannelSelectorWidget::__anoneb4c35251902(TSharedPtr<FName> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 4400–4408

```
4399 Захват лямбды — []
4401 Возвращает SNew(STableRow<TSharedPtr<FName>>, OwnerTable) .Padding(1.f) [ SNew(STextBlock) .Text(FText::FromName(*Item)) .Justification(ETextJustify::Center) ]
```

<a id="sym-1014796"></a>

## FSplineComponentVisualizer::CreateSplineGeneratorPanel

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4416 · function

```
void FSplineComponentVisualizer::CreateSplineGeneratorPanel()
```

AST · строки 4416–4452

```
4418 Вызывает SAssignNew(SplineGeneratorPanel, SSplineGeneratorPanel, SharedThis(this))
4420 Объявляет — TSharedPtr<SWindow> ExistingWindow = WeakExistingWindow.Pin();
4421 Если (!ExistingWindow.IsValid())
4423   Записывает в ExistingWindow значение SNew(SWindow) .ScreenPosition(FSlateApplication::Get().GetCursorPos()) .Title(LOCTEXT("SplineGenerationPanelTitle", "Spline Generation")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .SupportsMaximize(false) .SupportsMinimize(false)
4431   Вызывает ExistingWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(SplineGeneratorPanel.ToSharedRef(), &SSplineGeneratorPanel::OnWindowClosed))
4433   Объявляет — TSharedPtr<SWindow> RootWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
4435   Если (RootWindow.IsValid())
4437     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExistingWindow.ToSharedRef(), RootWindow.ToSharedRef())
4439   Иначе
4441     Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
4444   Вызывает ExistingWindow->BringToFront()
4445   Записывает в WeakExistingWindow значение ExistingWindow
4447 Иначе
4449   Вызывает ExistingWindow->BringToFront()
4451 Вызывает ExistingWindow->SetContent(SplineGeneratorPanel.ToSharedRef())
```

<a id="sym-1014797"></a>

## FSplineComponentVisualizer::OnDeselectedInEditor

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4454 · function

```
void FSplineComponentVisualizer::OnDeselectedInEditor(TObjectPtr<USplineComponent> SplineComponent)
```

AST · строки 4454–4478

```
4456 Если (SplineComponentVisualizerLocals::GIgnoreSpuriousDeselect && SplineComponent)
4460   Если (SplineComponent != GetEditedSplineComponent())
4462     Завершает вызов без значения
4466   Если (GEditor && GEditor->GetSelectedComponents()->IsSelected(SplineComponent))
4468     Завершает вызов без значения
4472 Если (DeselectedInEditorDelegateHandle.IsValid() && SplineComponent)
4474   Вызывает SplineComponent->OnDeselectedInEditor.Remove(DeselectedInEditorDelegateHandle)
4476 Вызывает DeselectedInEditorDelegateHandle.Reset()
4477 Вызывает EndEditing()
```

<a id="sym-1014798"></a>

## FSplineComponentVisualizer::ShouldUseForSpline

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4480 · function

```
bool FSplineComponentVisualizer::ShouldUseForSpline(const USplineComponent * SplineComponent) const
```

AST · строки 4480–4484

```
4483 Возвращает GUnrealEd->FindComponentVisualizer(SplineComponent->GetClass()).Get() == this && SplineComponentVisualizerLocals::IsEnabledForSpline(SplineComponent)
```

<a id="sym-1014799"></a>

## FSplineComponentVisualizer::IsEnabledForSpline

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4486 · function

```
bool FSplineComponentVisualizer::IsEnabledForSpline(const USplineComponent * InSplineComponent) const
```

AST · строки 4486–4496

```
4488 Объявляет — auto ModularFeatureName = ISplineComponentVisualizerSuppressor::GetModularFeatureName();
4490 Если (IModularFeatures::Get().IsModularFeatureAvailable(ModularFeatureName))
4492   Возвращает !IModularFeatures::Get().GetModularFeature<ISplineComponentVisualizerSuppressor>(ModularFeatureName).ShouldSuppress(InSplineComponent)
4495 Возвращает true
```

<a id="sym-1014800"></a>

## FSplineComponentVisualizer::ActivateVisualization

Source/Editor/ComponentVisualizers/Private/SplineComponentVisualizer.cpp, строка 4498 · function

```
void FSplineComponentVisualizer::ActivateVisualization()
```

AST · строки 4498–4502

```
4500 Объявляет — TSharedPtr<FComponentVisualizer> ComponentVis = StaticCastSharedPtr<FComponentVisualizer>(SharedThis(this).ToSharedPtr());
4501 Вызывает GUnrealEd->ComponentVisManager.SetActiveComponentVis(GCurrentLevelEditingViewportClient, ComponentVis)
```

<a id="sym-1014801"></a>

## USplineGeneratorBase::Init

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 56 · function

```
void USplineGeneratorBase::Init(TWeakPtr<FSplineComponentVisualizer> InWeakSplineVis)
```

AST · строки 56–69

```
58 Вызывает check(InWeakSplineVis.IsValid())
59 Записывает в WeakSplineVis значение InWeakSplineVis
61 Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineVis.Pin();
63 Записывает в SelectedSplineComponent значение MakeWeakObjectPtr(SplineVis->GetEditedSplineComponent())
65 Записывает в StartKey значение INDEX_NONE
66 Вызывает check(SplineVis->GetSelectedKeys().Num() == 1)
67 Записывает в StartKey значение *SplineVis->GetSelectedKeys().CreateConstIterator()
68 Записывает в CachedSplineCurves значение SelectedSplineComponent->GetSplineCurves()
```

<a id="sym-1014802"></a>

## USplineGeneratorBase::Reset

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 71 · function

```
void USplineGeneratorBase::Reset()
```

AST · строки 71–105

```
73 Если (!SelectedSplineComponent.IsValid())
75   Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineVis.Pin();
76   Вызывает check(SplineVis)
78   Записывает в SelectedSplineComponent значение MakeWeakObjectPtr(SplineVis->GetEditedSplineComponent())
81 Если (SelectedSplineComponent.IsValid())
83   Вызывает SelectedSplineComponent->Modify()
84   Если (AActor* Owner = SelectedSplineComponent->GetOwner())
86     Вызывает Owner->Modify()
89   Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
90   Записывает в CachedSplineCurves значение FSplineCurves()
92   Вызывает SelectedSplineComponent->UpdateSpline()
93   Записывает в SelectedSplineComponent->bSplineHasBeenEdited значение true
95   Объявляет — TArray<FProperty*> SplineProperties;
96   Перебор — for (const FName& Property : USplineComponent::GetSplinePropertyNames())
98     Вызывает SplineProperties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), Property))
101   Вызывает FComponentVisualizer::NotifyPropertiesModified(SelectedSplineComponent.Get(), SplineProperties)
103   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014803"></a>

## USplineGeneratorBase::PreviewCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 107 · function

```
void USplineGeneratorBase::PreviewCurve()
```

AST · строки 107–140

```
109 Если (!SelectedSplineComponent.IsValid())
111   Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineVis.Pin();
112   Вызывает check(SplineVis)
114   Записывает в SelectedSplineComponent значение MakeWeakObjectPtr(SplineVis->GetEditedSplineComponent())
117 Если (SelectedSplineComponent.IsValid())
119   Вызывает SelectedSplineComponent->Modify()
120   Если (AActor* Owner = SelectedSplineComponent->GetOwner())
122     Вызывает Owner->Modify()
125   Вызывает BuildCurve()
127   Вызывает SelectedSplineComponent->UpdateSpline()
128   Записывает в SelectedSplineComponent->bSplineHasBeenEdited значение true
130   Объявляет — TArray<FProperty*> SplineProperties;
131   Перебор — for (const FName& Property : USplineComponent::GetSplinePropertyNames())
133     Вызывает SplineProperties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), Property))
136   Вызывает FComponentVisualizer::NotifyPropertiesModified(SelectedSplineComponent.Get(), SplineProperties)
138   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014804"></a>

## USplineGeneratorBase::GetAddIndex

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 142 · function

```
int32 USplineGeneratorBase::GetAddIndex(int32 Index) const
```

AST · строки 142–157

```
144 Выбор ветви — switch (ShapeAddMode)
146   Ветка EShapeAddMode::AppendAfter
147     Возвращает SelectedSplineComponent->GetNumberOfSplinePoints()
148   Ветка EShapeAddMode::AppendBefore
149     Возвращает 0
150   Ветка EShapeAddMode::InsertAfter
151     Возвращает StartKey + Index + 1
152   Ветка EShapeAddMode::InsertBefore
153     Возвращает StartKey
156 Возвращает 0
```

<a id="sym-1014805"></a>

## USplineGeneratorBase::GetItrIndex

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 159 · function

```
int32 USplineGeneratorBase::GetItrIndex(int32 Index) const
```

AST · строки 159–174

```
161 Выбор ветви — switch (ShapeAddMode)
163   Ветка EShapeAddMode::AppendAfter
164     Возвращает SelectedSplineComponent->GetNumberOfSplinePoints() - GetNumPoints() + Index
165   Ветка EShapeAddMode::AppendBefore
166     Возвращает GetNumPoints() - Index - 1
167   Ветка EShapeAddMode::InsertAfter
168     Возвращает StartKey + Index + 1
169   Ветка EShapeAddMode::InsertBefore
170     Возвращает StartKey + GetNumPoints() - Index - 1
173 Возвращает 0
```

<a id="sym-1014806"></a>

## CalcTangentMultiplier

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 179 · function

```
double CalcTangentMultiplier(const float InRadius,const float InRotInc)
```

AST · строки 179–202

```
181 Объявляет — static constexpr double A = .5f;
182 Объявляет — static constexpr double A2 = A * A;
183 Объявляет — static constexpr double A3 = A2 * A;
186 Объявляет — const FVector T0 = FVector::ForwardVector;
187 Объявляет — const FVector T1 = T0.RotateAngleAxis(InRotInc, FVector::UpVector);
188 Объявляет — const FVector P0 = FVector::RightVector * InRadius;
189 Объявляет — const FVector P1 = P0.RotateAngleAxis(InRotInc, FVector::UpVector);
192 Объявляет — const FVector ActualVal = FMath::CubicInterp(P0, T0, P1, T1, A);
193 Объявляет — const FVector ExpectedVal = P0.RotateAngleAxis(InRotInc * A, FVector::UpVector);
194 Объявляет — const double Diff = (ActualVal.X - ExpectedVal.X);
197 Объявляет — static constexpr double C1 = (A3 - (2 * A2) + A), C2 = (A3 - A2);
198 Объявляет — const double PartialInterp = -1.f * ((C1 * T0.X) + (C2 * T1.X));
201 Возвращает FMath::IsNearlyZero(PartialInterp) ? 1.f : ((Diff / PartialInterp) + 1.f)
```

<a id="sym-1014807"></a>

## UCircleSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 204 · function

```
void UCircleSplineGenerator::BuildCurve()
```

AST · строки 204–244

```
207 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
210 Объявляет — const float BranchRightFlip = ((bKeepFirstKeyTangent && bBranchRight) ? 1.f : -1.f);
211 Объявляет — const float ReverseDirFlip = ((bReverseDir) ^ !(ShapeAddMode & (EShapeAddMode::AppendBefore | EShapeAddMode::InsertBefore)) ? -1.f : 1.f);
214 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
215 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
217 Объявляет — const FVector CenterDir = bKeepFirstKeyTangent ? (StartQuat.GetRightVector() * BranchRightFlip) : StartQuat.GetForwardVector();
218 Объявляет — const FVector CircleCenter = StartPoint + Radius * CenterDir;
219 Объявляет — const float RotIncrement = (360.f / float(NumberOfPoints)) * ReverseDirFlip * BranchRightFlip * -1.f;
222 Объявляет — FVector CircleItr = StartPoint;
223 Цикл — for (int32 Index = 0; Index < NumberOfPoints; Index++)
225   Объявляет — const FVector Diff = CircleItr - CircleCenter;
226   Записывает в CircleItr значение CircleCenter + Diff.RotateAngleAxis(RotIncrement, StartQuat.GetUpVector())
228   Вызывает SelectedSplineComponent->AddSplinePointAtIndex(CircleItr, GetAddIndex(Index), ESplineCoordinateSpace::Local)
231 Объявляет — float StartTangentFlip = BranchRightFlip * (bReverseDir ? 1.f : -1.f);
232 Объявляет — const FVector StartCircleTangent = (bKeepFirstKeyTangent ? StartQuat.GetForwardVector() : StartQuat.GetRightVector()) * StartTangentFlip;
234 Если (NumberOfPoints >= 2)
236   Объявляет — const double TangentMult = CalcTangentMultiplier(Radius, RotIncrement) * ReverseDirFlip * -1.f;
237   Цикл — for (int32 Index = NumberOfPoints - 1; Index >= -1; Index--)
239     Объявляет — const FVector Tangent = StartCircleTangent.RotateAngleAxis(RotIncrement * float(Index + 1), StartQuat.GetUpVector()).GetSafeNormal();
240     Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(GetItrIndex(Index), (FQuat::MakeFromEuler(FVector(0.f, 0.f, RotIncrement * float(Index + 1))) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
241     Вызывает SelectedSplineComponent->SetTangentAtSplinePoint(GetItrIndex(Index), Tangent * TangentMult, ESplineCoordinateSpace::Local)
```

<a id="sym-1014808"></a>

## UArcSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 246 · function

```
void UArcSplineGenerator::BuildCurve()
```

AST · строки 246–289

```
249 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
252 Записывает в Degrees значение FMath::Clamp(Degrees, 0.f, 180.f * float(NumberOfPoints))
254 Объявляет — const float BranchRightFlip = ((bKeepFirstKeyTangent && bBranchRight) ? 1.f : -1.f);
255 Объявляет — const float ReverseDirFlip = ((bReverseDir) ^ !(ShapeAddMode & (EShapeAddMode::AppendBefore | EShapeAddMode::InsertBefore)) ? -1.f : 1.f) * BranchRightFlip * -1.f;
257 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
258 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
260 Объявляет — const FVector CenterDir = bKeepFirstKeyTangent ? StartQuat.GetRightVector() * BranchRightFlip : StartQuat.GetForwardVector();
261 Объявляет — const FVector CircleCenter = StartPoint + Radius * CenterDir;
262 Объявляет — const float RotIncrement = (Degrees / float(NumberOfPoints)) * ReverseDirFlip;
265 Объявляет — FVector CircleItr = StartPoint;
266 Цикл — for (int32 Index = 0; Index < NumberOfPoints; Index++)
268   Объявляет — const FVector Diff = CircleItr - CircleCenter;
269   Записывает в CircleItr значение CircleCenter + Diff.RotateAngleAxis(RotIncrement, StartQuat.GetUpVector())
271   Вызывает SelectedSplineComponent->AddSplinePointAtIndex(CircleItr, GetAddIndex(Index), ESplineCoordinateSpace::Local)
274 Объявляет — float StartTangentFlip = (bReverseDir ? -1.f : 1.f);
275 Объявляет — const FVector StartCircleTangent = (bKeepFirstKeyTangent ? StartQuat.GetForwardVector() : StartQuat.GetRightVector()) * StartTangentFlip;
277 Если (NumberOfPoints >= 2)
279   Объявляет — const double TangentMult = CalcTangentMultiplier(Radius, RotIncrement) * ReverseDirFlip * -1.f;
281   Вызывает SelectedSplineComponent->SetTangentAtSplinePoint(GetItrIndex(-1), StartCircleTangent * TangentMult, ESplineCoordinateSpace::Local)
282   Цикл — for (int32 Index = 0; Index < NumberOfPoints; Index++)
284     Объявляет — const FVector Tangent = StartCircleTangent.RotateAngleAxis(RotIncrement * float(Index + 1), StartQuat.GetUpVector()).GetSafeNormal();
285     Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(GetItrIndex(Index), (FQuat::MakeFromEuler(FVector(0.f, 0.f, RotIncrement * float(Index + 1))) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
286     Вызывает SelectedSplineComponent->SetTangentAtSplinePoint(GetItrIndex(Index), Tangent * TangentMult, ESplineCoordinateSpace::Local)
```

<a id="sym-1014809"></a>

## UEllipseSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 291 · function

```
void UEllipseSplineGenerator::BuildCurve()
```

AST · строки 291–326

```
294 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
296 Объявляет — const float BranchRightFlip = ((bKeepFirstKeyTangent && bBranchRight) ? 1.f : -1.f);
297 Объявляет — const float ReverseDirFlip = (bReverseDir ^ !(ShapeAddMode & (EShapeAddMode::AppendBefore | EShapeAddMode::InsertBefore)) ? -1.f : 1.f) * BranchRightFlip * -1.f;
300 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
301 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
303 Объявляет — const FVector CenterDir = bKeepFirstKeyTangent ? StartQuat.GetRightVector() * BranchRightFlip : StartQuat.GetForwardVector();
304 Объявляет — const FVector CircleCenter = StartPoint + (bKeepFirstKeyTangent ? Length * .5f : Width * .5f) * CenterDir;
307 Объявляет — float CycleInc = (2 * PI / float(NumberOfPoints)) * ReverseDirFlip;
308 Объявляет — float CycleItr = CycleInc + (bKeepFirstKeyTangent ? PI * .5f : PI) * BranchRightFlip * -1.f;
309 Объявляет — const float TangentFlip = ReverseDirFlip * (!(ShapeAddMode & (EShapeAddMode::AppendBefore | EShapeAddMode::InsertBefore)) ? -1.f : 1.f) * -1.f;
311 Объявляет — const FVector StartCircleTangent = (bKeepFirstKeyTangent ? StartQuat.GetForwardVector() : StartQuat.GetRightVector()) * (bReverseDir ? -1.f : 1.f);
312 Объявляет — const FVector PrevStartTangent = SelectedSplineComponent->GetTangentAtSplinePoint(GetItrIndex(-1), ESplineCoordinateSpace::Local);
313 Вызывает SelectedSplineComponent->SetTangentAtSplinePoint(GetItrIndex(-1), StartCircleTangent * PrevStartTangent.Size(), ESplineCoordinateSpace::Local)
314 Цикл — for (int32 Index = 0; Index < NumberOfPoints; Index++, CycleItr += CycleInc)
316   Объявляет — const FVector EllipsePoint = CircleCenter + FVector(Width * .5f * FMath::Cos(CycleItr), Length * .5f * FMath::Sin(CycleItr), 0.f);
317   Объявляет — const FVector EllipseTangent = FVector(Width * .5f * -1.f * FMath::Sin(CycleItr), Length * .5f * FMath::Cos(CycleItr), 0.f).GetSafeNormal();
318   Объявляет — const FVector RotatedEllipsePoint = CircleCenter + StartQuat.Rotator().RotateVector(EllipsePoint - CircleCenter);
319   Объявляет — const FVector RotatedEllipseTangent = StartQuat.Rotator().RotateVector(EllipseTangent) * TangentFlip;
320   Объявляет — const int32 AddIdx = GetAddIndex(Index);
321   Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RotatedEllipsePoint, AddIdx, ESplineCoordinateSpace::Local)
322   Объявляет — const FVector PrevTangent = SelectedSplineComponent->GetTangentAtSplinePoint(AddIdx, ESplineCoordinateSpace::Local);
323   Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, CycleItr)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
324   Вызывает SelectedSplineComponent->SetTangentAtSplinePoint(AddIdx, RotatedEllipseTangent * PrevTangent.Size(), ESplineCoordinateSpace::Local)
```

<a id="sym-1014810"></a>

## USquareSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 328 · function

```
void USquareSplineGenerator::BuildCurve()
```

AST · строки 328–354

```
331 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
333 Объявляет — const bool bPrepend = !(ShapeAddMode & (EShapeAddMode::AppendAfter | EShapeAddMode::InsertAfter));
334 Объявляет — const float LengthFlip = bPrepend ? -1.f : 1.f;
337 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
338 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
340 Объявляет — const float RotDir = bBranchRight ? 90.f : -90.f;
342 Объявляет — FVector RectItr = StartPoint;
343 Объявляет — FVector DirItr = StartQuat.GetForwardVector();
345 Цикл — for (int32 Index = 0; Index < 4; Index++)
347   Обновляет RectItr операцией += с DirItr * Length * LengthFlip
348   Объявляет — const int32 AddIdx = GetAddIndex(Index);
349   Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RectItr, AddIdx, ESplineCoordinateSpace::Local)
350   Вызывает SelectedSplineComponent->SetSplinePointType(bPrepend ? AddIdx : AddIdx - 1, ConvertInterpCurveModeToSplinePointType(CIM_Linear))
351   Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, float(Index) * RotDir)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
352   Записывает в DirItr значение DirItr.RotateAngleAxis(RotDir, StartQuat.GetUpVector())
```

<a id="sym-1014811"></a>

## URectangleSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 356 · function

```
void URectangleSplineGenerator::BuildCurve()
```

AST · строки 356–416

```
359 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
361 Объявляет — const bool bPrepend = !(ShapeAddMode & (EShapeAddMode::AppendAfter | EShapeAddMode::InsertAfter));
362 Объявляет — const float LengthFlip = bPrepend ? -1.f : 1.f;
365 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
366 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
368 Объявляет — const float RotDir = bBranchRight ? 90.f : -90.f;
370 Объявляет — int32 Index = 0;
371 Объявляет — FVector RectItr = StartPoint;
372 Объявляет — FVector DirItr = StartQuat.GetForwardVector();
376 Объявляет — const int32 AddIdx = GetAddIndex(Index);
377 Обновляет RectItr операцией += с DirItr * Length * LengthFlip
378 Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RectItr, AddIdx, ESplineCoordinateSpace::Local)
379 Вызывает SelectedSplineComponent->SetSplinePointType(bPrepend ? AddIdx : AddIdx - 1, ConvertInterpCurveModeToSplinePointType(CIM_Linear))
380 Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, float(Index) * RotDir)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
381 Операция — Index++
386 Объявляет — const int32 AddIdx = GetAddIndex(Index);
387 Записывает в DirItr значение DirItr.RotateAngleAxis(RotDir, StartQuat.GetUpVector())
388 Обновляет RectItr операцией += с DirItr * Width * LengthFlip
389 Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RectItr, AddIdx, ESplineCoordinateSpace::Local)
390 Вызывает SelectedSplineComponent->SetSplinePointType(bPrepend ? AddIdx : AddIdx - 1, ConvertInterpCurveModeToSplinePointType(CIM_Linear))
391 Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, float(Index) * RotDir)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
392 Операция — Index++
397 Объявляет — const int32 AddIdx = GetAddIndex(Index);
398 Записывает в DirItr значение DirItr.RotateAngleAxis(RotDir, StartQuat.GetUpVector())
399 Обновляет RectItr операцией += с DirItr * Length * LengthFlip
400 Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RectItr, AddIdx, ESplineCoordinateSpace::Local)
401 Вызывает SelectedSplineComponent->SetSplinePointType(bPrepend ? AddIdx : AddIdx - 1, ConvertInterpCurveModeToSplinePointType(CIM_Linear))
402 Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, float(Index) * RotDir)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
403 Операция — Index++
408 Объявляет — const int32 AddIdx = GetAddIndex(Index);
409 Записывает в DirItr значение DirItr.RotateAngleAxis(RotDir, StartQuat.GetUpVector())
410 Обновляет RectItr операцией += с DirItr * Width * LengthFlip
411 Вызывает SelectedSplineComponent->AddSplinePointAtIndex(RectItr, AddIdx, ESplineCoordinateSpace::Local)
412 Вызывает SelectedSplineComponent->SetSplinePointType(bPrepend ? AddIdx : AddIdx - 1, ConvertInterpCurveModeToSplinePointType(CIM_Linear))
413 Вызывает SelectedSplineComponent->SetRotationAtSplinePoint(AddIdx, (FQuat::MakeFromEuler(FVector(0.f, 0.f, float(Index) * RotDir)) * StartQuat).Rotator(), ESplineCoordinateSpace::Local, false)
414 Операция — Index++
```

<a id="sym-1014812"></a>

## ULineSplineGenerator::BuildCurve

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 418 · function

```
void ULineSplineGenerator::BuildCurve()
```

AST · строки 418–464

```
421 Вызывает SelectedSplineComponent->SetSpline(CachedSplineCurves)
423 Объявляет — const bool bPrepend = !(ShapeAddMode & (EShapeAddMode::AppendAfter | EShapeAddMode::InsertAfter));
424 Объявляет — const double LengthFlip = bPrepend ? -1.f : 1.f;
427 Объявляет — const FVector StartPoint = SelectedSplineComponent->GetLocationAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
428 Объявляет — const FQuat StartQuat = SelectedSplineComponent->GetQuaternionAtSplinePoint(GetAddIndex(-1), ESplineCoordinateSpace::Local);
430 Объявляет — double LineInc = 0.0f;
431 Объявляет — FVector LineDir = FVector::ZeroVector;
433 Записывает в bEnableUpToNextPoint значение false
434 Объявляет — int32 NextIdx = 0;
435 Если (ShapeAddMode == EShapeAddMode::InsertAfter || ShapeAddMode == EShapeAddMode::InsertBefore)
437   Записывает в NextIdx значение !(ShapeAddMode & EShapeAddMode::InsertAfter) ? StartKey - 1 : StartKey + 1
438   Если (NextIdx >= 0 && NextIdx < SelectedSplineComponent->GetNumberOfSplinePoints())
440     Записывает в bEnableUpToNextPoint значение true
444 Если (bUpToNextPoint && bEnableUpToNextPoint)
446   Объявляет — const FVector NextPoint = SelectedSplineComponent->GetLocationAtSplinePoint(NextIdx, ESplineCoordinateSpace::Local);
447   Объявляет — const FVector Diff = NextPoint - StartPoint;
448   Записывает в Length значение Diff.Size()
449   Записывает в LineDir значение Diff.GetSafeNormal()
450   Записывает в LineInc значение Diff.Size() / double(NumberOfPoints + 1)
452 Иначе
454   Записывает в LineInc значение Length / double(NumberOfPoints)
455   Записывает в LineDir значение StartQuat.GetForwardVector() * LengthFlip
458 Цикл — for (int32 Index = 0; Index < NumberOfPoints; Index++)
460   Объявляет — const int32 AddIdx = GetAddIndex(Index);
461   Объявляет — const FVector NewPoint = StartPoint + (LineInc * double(Index + 1)) * LineDir;
462   Вызывает SelectedSplineComponent->AddSplinePointAtIndex(NewPoint, AddIdx, ESplineCoordinateSpace::Local)
```

<a id="sym-1014813"></a>

## AddGeneratorsToRegistry

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 466 · function

```
void AddGeneratorsToRegistry(TArray<UObject * > & InShapeGenRegistry)
```

AST · строки 466–480

```
468 Вызывает InShapeGenRegistry.Add(NewObject<UCircleSplineGenerator>())
469 Вызывает InShapeGenRegistry.Add(NewObject<UArcSplineGenerator>())
470 Вызывает InShapeGenRegistry.Add(NewObject<USquareSplineGenerator>())
471 Вызывает InShapeGenRegistry.Add(NewObject<UEllipseSplineGenerator>())
472 Вызывает InShapeGenRegistry.Add(NewObject<URectangleSplineGenerator>())
473 Вызывает InShapeGenRegistry.Add(NewObject<ULineSplineGenerator>())
475 Перебор — for (auto ShapeGen : InShapeGenRegistry)
477   Вызывает ShapeGen->ClearFlags(RF_Transactional)
478   Вызывает ShapeGen->AddToRoot()
```

<a id="sym-1014814"></a>

## SSplineGeneratorPanel::Construct

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 482 · function

```
void SSplineGeneratorPanel::Construct(const FArguments & InArgs,TWeakPtr<FSplineComponentVisualizer> InWeakSplineComponentVisualizer)
```

AST · строки 482–589

```
484 Записывает в WeakSplineComponentVisualizer значение InWeakSplineComponentVisualizer
485 Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineComponentVisualizer.Pin();
486 Вызывает check(SplineVis)
488 Вызывает AddGeneratorsToRegistry(ShapeGenRegistry)
490 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
491 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
494 Объявляет — FDetailsViewArgs DetailsViewArgs;
495 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
496 Записывает в DetailsViewArgs.bLockable значение false
497 Записывает в DetailsViewArgs.ViewIdentifier значение "SplineGenerationOptions"
498 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
499 Записывает в DetailsViewArgs.bAllowSearch значение false
500 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
501 Записывает в DetailsViewArgs.bShowOptions значение true
504 Записывает в DetailView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
506 Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("SplineGenerator"), LOCTEXT("SplineGeneratorTransaction", "Generate Spline"), nullptr)
508 Объявляет — TSharedRef<SVerticalBox> ShapeSelectorWidget = SNew(SVerticalBox);
509 Цикл — for (auto GenItr = ShapeGenRegistry.CreateConstIterator(); GenItr; ++GenItr)
511   Объявляет — auto OnRadioChanged = [this, GenObject = *GenItr] (ECheckBoxState CheckBoxState) { if (SplineGen) { SplineGen->Reset(); SplineGen = nullptr; DetailView->SetObject(nullptr); } else { ActiveTransaction = MakeUnique<FScopedTransaction>(TEXT("SplineGenerator"), LOCTEXT("SplineGeneratorTransaction", "Generate Spline"), nullptr); } TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineComponentVisualizer.Pin(); if (SplineVis.IsValid() && SplineVis->GetSelectedKeys().Num() == 1) { SplineGen = Cast<USplineGeneratorBase>(GenObject); check(SplineGen); SplineGen->Init(SplineVis); DetailView->SetObject(SplineGen); } };
535   Объявляет — auto IsRadioChecked = [this, GenObject = *GenItr]() { if (SplineGen) { return GenObject == SplineGen ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; };
544   Операция — ShapeSelectorWidget->AddSlot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Lambda(IsRadioChecked) .OnCheckStateChanged_Lambda(OnRadioChanged) .Padding(FMargin(10.f, 3.f)) .Content() [ SNew(STextBlock) .Text((*GenItr)->GetClass()->GetDisplayNameText()) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ] ]
560 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Shapes", "Shapes")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 11)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(5.f, 5.f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Content() [ ShapeSelectorWidget ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ DetailView.ToSharedRef() ] ]
```

<a id="sym-1014815"></a>

## SSplineGeneratorPanel::Construct::__anon39e2397b0102

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 512 · function

```
SSplineGeneratorPanel::Construct::__anon39e2397b0102(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 512–533

```
511 Захват лямбды — [this, GenObject = *GenItr]
513 Если (SplineGen)
515   Вызывает SplineGen->Reset()
516   Записывает в SplineGen значение nullptr
517   Вызывает DetailView->SetObject(nullptr)
519 Иначе
521   Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("SplineGenerator"), LOCTEXT("SplineGeneratorTransaction", "Generate Spline"), nullptr)
524 Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineComponentVisualizer.Pin();
525 Если (SplineVis.IsValid() && SplineVis->GetSelectedKeys().Num() == 1)
528   Записывает в SplineGen значение Cast<USplineGeneratorBase>(GenObject)
529   Вызывает check(SplineGen)
530   Вызывает SplineGen->Init(SplineVis)
531   Вызывает DetailView->SetObject(SplineGen)
```

<a id="sym-1014816"></a>

## SSplineGeneratorPanel::Construct::__anon39e2397b0202

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 536 · function

```
SSplineGeneratorPanel::Construct::__anon39e2397b0202()
```

Лямбда AST · строки 536–542

```
535 Захват лямбды — [this, GenObject = *GenItr]
537 Если (SplineGen)
539   Возвращает GenObject == SplineGen ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
541 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1014817"></a>

## SSplineGeneratorPanel::OnWindowClosed

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 591 · function

```
void SSplineGeneratorPanel::OnWindowClosed(const TSharedRef<SWindow> &)
```

AST · строки 591–602

```
593 Объявляет — USplineComponent* SplineComp = WeakSplineComponentVisualizer.Pin()->GetEditedSplineComponent();
595 Если (SplineGen)
597   Записывает в SplineGen значение nullptr
598   Вызывает DetailView->SetObject(nullptr)
601 Вызывает ActiveTransaction.Reset()
```

<a id="sym-1014818"></a>

## SSplineGeneratorPanel::OnSelectionUpdated

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 604 · function

```
void SSplineGeneratorPanel::OnSelectionUpdated()
```

AST · строки 604–632

```
606 Объявляет — TSharedPtr<FSplineComponentVisualizer> SplineVis = WeakSplineComponentVisualizer.Pin();
607 Если (SplineGen && SplineVis.IsValid())
610   Если (SplineVis->GetSelectedKeys().Num() > 0 && *SplineVis->GetSelectedKeys().CreateConstIterator() != SplineGen->StartKey)
612     Вызывает ActiveTransaction.Reset()
614     Если (SplineVis->GetSelectedKeys().Num() == 1)
616       Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("SplineGenerator"), LOCTEXT("SplineGeneratorTransaction", "Generate Spline"), nullptr)
617       Вызывает SplineGen->Init(SplineVis)
619     Иначе
621       Записывает в SplineGen значение nullptr
622       Вызывает DetailView->SetObject(nullptr)
625   Иначе
625     Если (SplineVis->GetSelectedKeys().Num() == 0)
627       Записывает в SplineGen значение nullptr
628       Вызывает DetailView->SetObject(nullptr)
629       Вызывает ActiveTransaction.Reset()
```

<a id="sym-1014819"></a>

## SSplineGeneratorPanel::Tick

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 634 · function

```
void SSplineGeneratorPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 634–640

```
636 Если (SplineGen)
638   Вызывает SplineGen->PreviewCurve()
```

<a id="sym-1014820"></a>

## SSplineGeneratorPanel::OnFocusChanging

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 642 · function

```
void SSplineGeneratorPanel::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 642–653

```
644 Объявляет — FWidgetPath WidgetPath = NewWidgetPath.GetPathDownTo(SharedThis(this));
645 Объявляет — FWidgetPath WidgetPath2 = NewWidgetPath;
646 Объявляет — bool bPathFound = WidgetPath2.IsValid() && WidgetPath2.ExtendPathTo(FWidgetMatcher(SharedThis(this)));
647 Если (SplineGen && !WidgetPath.IsValid() && bPathFound)
649   Записывает в SplineGen значение nullptr
650   Вызывает DetailView->SetObject(nullptr)
651   Вызывает ActiveTransaction.Reset()
```

<a id="sym-1014821"></a>

## SSplineGeneratorPanel::~SSplineGeneratorPanel

Source/Editor/ComponentVisualizers/Private/SplineGeneratorPanel.cpp, строка 655 · function

```
SSplineGeneratorPanel::~SSplineGeneratorPanel()
```

AST · строки 655–661

```
657 Если (ActiveTransaction.IsValid() && ActiveTransaction->IsOutstanding())
659   Вызывает ActiveTransaction ->Cancel()
```

<a id="sym-1014822"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 26 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineMeshVisProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014823"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 27 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineMeshKeyProxy,HSplineMeshVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014824"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 28 · prototype

```
IMPLEMENT_HIT_PROXY(HSplineMeshTangentHandleProxy,HSplineMeshVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1014825"></a>

## FSplineMeshComponentVisualizer::FSplineMeshComponentVisualizer

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 33 · function

```
FSplineMeshComponentVisualizer::FSplineMeshComponentVisualizer()
```

AST · строки 33–39

```
34 Инициализирует — : FComponentVisualizer() , SelectedKey(INDEX_NONE) , SelectedTangentHandle(INDEX_NONE) , SelectedTangentHandleType(ESelectedTangentHandle::None)
38 Пустое тело функции.
```

<a id="sym-1014826"></a>

## FSplineMeshComponentVisualizer::OnRegister

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 41 · function

```
void FSplineMeshComponentVisualizer::OnRegister()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1014827"></a>

## FSplineMeshComponentVisualizer::~FSplineMeshComponentVisualizer

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 45 · function

```
FSplineMeshComponentVisualizer::~FSplineMeshComponentVisualizer()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1014828"></a>

## FSplineMeshComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 49 · function

```
void FSplineMeshComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 49–108

```
51 Если (const USplineMeshComponent* SplineMeshComp = Cast<const USplineMeshComponent>(Component))
53   Если (!SplineMeshComp->bAllowSplineEditingPerInstance)
55     Завершает вызов без значения
58   Объявляет — USplineMeshComponent* EditedSplineMeshComp = GetEditedSplineMeshComponent();
60   Объявляет — const FColor NormalColor = FColor::Red;
61   Объявляет — const FColor SelectedColor = FColor::White;
62   Объявляет — const FColor Color = (SplineMeshComp == EditedSplineMeshComp) ? SelectedColor : NormalColor;
63   Объявляет — const float GrabHandleSize = 12.0f;
64   Объявляет — const float TangentHandleSize = 10.0f;
67   Объявляет — FInterpCurveVector Spline = GetSpline(SplineMeshComp);
70   Цикл — for (int32 PointIndex = 0; PointIndex < 2; PointIndex++)
72     Объявляет — const FVector KeyPos = SplineMeshComp->GetComponentTransform().TransformPosition(Spline.Points[PointIndex].OutVal);
73     Объявляет — const FVector TangentWorldDirection = SplineMeshComp->GetComponentTransform().TransformVector(Spline.Points[PointIndex].LeaveTangent);
75     Вызывает PDI->SetHitProxy(NULL)
76     Объявляет — const float DefaultDashSize = 5.f;
77     Объявляет — const int32 MaxDashDrawCount = 65536;
78     Объявляет — const double LineSize = TangentWorldDirection.Size();
79     Объявляет — int64 DrawCount = FMath::CeilToInt64(LineSize / (2.f * DefaultDashSize));
80     Объявляет — double DashSize = (DrawCount > MaxDashDrawCount) ? LineSize / (2.f * MaxDashDrawCount) : DefaultDashSize;
81     Вызывает DrawDashedLine(PDI, KeyPos, KeyPos + TangentWorldDirection, Color, DashSize, SDPG_Foreground)
82     Вызывает DrawDashedLine(PDI, KeyPos, KeyPos - TangentWorldDirection, Color, DashSize, SDPG_Foreground)
83     Вызывает PDI->SetHitProxy(new HSplineMeshTangentHandleProxy(Component, PointIndex, false))
84     Вызывает PDI->DrawPoint(KeyPos + TangentWorldDirection, Color, TangentHandleSize, SDPG_Foreground)
85     Вызывает PDI->SetHitProxy(new HSplineMeshTangentHandleProxy(Component, PointIndex, true))
86     Вызывает PDI->DrawPoint(KeyPos - TangentWorldDirection, Color, TangentHandleSize, SDPG_Foreground)
87     Вызывает PDI->SetHitProxy(NULL)
91   Цикл — for (int32 PointIndex = 0; PointIndex < 2; PointIndex++)
93     Объявляет — const FVector NewKeyPos = SplineMeshComp->GetComponentTransform().TransformPosition(Spline.Points[PointIndex].OutVal);
94     Вызывает PDI->SetHitProxy(new HSplineMeshKeyProxy(Component, PointIndex))
95     Вызывает PDI->DrawPoint(NewKeyPos, Color, GrabHandleSize, SDPG_Foreground)
96     Вызывает PDI->SetHitProxy(NULL)
100   Объявляет — FVector StartPos = SplineMeshComp->GetComponentTransform().TransformPosition(Spline.Points[0].OutVal);
101   Цикл — for (int32 Step = 1; Step < 32; Step++)
103     Объявляет — const FVector EndPos = SplineMeshComp->GetComponentTransform().TransformPosition(Spline.Eval(static_cast<float>(Step) / 32.0f, FVector::ZeroVector));
104     Вызывает PDI->DrawLine(StartPos, EndPos, Color, SDPG_Foreground)
105     Записывает в StartPos значение EndPos
```

<a id="sym-1014829"></a>

## FSplineMeshComponentVisualizer::GetSpline

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 110 · function

```
FInterpCurveVector FSplineMeshComponentVisualizer::GetSpline(const USplineMeshComponent * SplineMeshComp) const
```

AST · строки 110–123

```
112 Объявляет — const FVector StartPosition = SplineMeshComp->GetStartPosition();
113 Объявляет — const FVector EndPosition = SplineMeshComp->GetEndPosition();
114 Объявляет — const FVector StartTangent = SplineMeshComp->GetStartTangent();
115 Объявляет — const FVector EndTangent = SplineMeshComp->GetEndTangent();
117 Объявляет — FInterpCurveVector Spline;
118 Вызывает Spline.Points.Reserve(2)
119 Вызывает Spline.Points.Emplace(0.0f, StartPosition, StartTangent, StartTangent, CIM_CurveUser)
120 Вызывает Spline.Points.Emplace(1.0f, EndPosition, EndTangent, EndTangent, CIM_CurveUser)
122 Возвращает Spline
```

<a id="sym-1014830"></a>

## FSplineMeshComponentVisualizer::VisProxyHandleClick

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 126 · function

```
bool FSplineMeshComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 126–179

```
128 Объявляет — bool bEditing = false;
130 Если (VisProxy && VisProxy->Component.IsValid())
132   Объявляет — const USplineMeshComponent* SplineMeshComp = CastChecked<const USplineMeshComponent>(VisProxy->Component.Get());
134   Объявляет — AActor* OldSplineMeshOwningActor = SplineMeshPropertyPath.GetParentOwningActor();
135   Записывает в SplineMeshPropertyPath значение FComponentPropertyPath(SplineMeshComp)
136   Объявляет — AActor* NewSplineMeshOwningActor = SplineMeshPropertyPath.GetParentOwningActor();
138   Если (SplineMeshPropertyPath.IsValid())
140     Если (OldSplineMeshOwningActor != NewSplineMeshOwningActor)
142       Записывает в SelectedKey значение INDEX_NONE
143       Записывает в SelectedTangentHandle значение INDEX_NONE
144       Записывает в SelectedTangentHandleType значение ESelectedTangentHandle::None
147     Если (VisProxy->IsA(HSplineMeshKeyProxy::StaticGetType()))
151       Объявляет — HSplineMeshKeyProxy* KeyProxy = static_cast<HSplineMeshKeyProxy*>(VisProxy);
153       Записывает в SelectedKey значение KeyProxy->KeyIndex
154       Записывает в SelectedTangentHandle значение INDEX_NONE
155       Записывает в SelectedTangentHandleType значение ESelectedTangentHandle::None
157       Записывает в bEditing значение true
159     Иначе
159       Если (VisProxy->IsA(HSplineMeshTangentHandleProxy::StaticGetType()))
163         Объявляет — HSplineMeshTangentHandleProxy* KeyProxy = static_cast<HSplineMeshTangentHandleProxy*>(VisProxy);
165         Записывает в SelectedKey значение INDEX_NONE
166         Записывает в SelectedTangentHandle значение KeyProxy->KeyIndex
167         Записывает в SelectedTangentHandleType значение KeyProxy->bArriveTangent ? ESelectedTangentHandle::Arrive : ESelectedTangentHandle::Leave
169         Записывает в bEditing значение true
172   Иначе
174     Вызывает SplineMeshPropertyPath.Reset()
178 Возвращает bEditing
```

<a id="sym-1014831"></a>

## FSplineMeshComponentVisualizer::GetEditedSplineMeshComponent

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 181 · function

```
USplineMeshComponent * FSplineMeshComponentVisualizer::GetEditedSplineMeshComponent() const
```

AST · строки 181–184

```
183 Возвращает Cast<USplineMeshComponent>(SplineMeshPropertyPath.GetComponent())
```

<a id="sym-1014832"></a>

## FSplineMeshComponentVisualizer::GetWidgetLocation

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 187 · function

```
bool FSplineMeshComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

AST · строки 187–223

```
189 Объявляет — USplineMeshComponent* SplineMeshComp = GetEditedSplineMeshComponent();
190 Если (SplineMeshComp != nullptr)
192   Объявляет — FInterpCurveVector Spline = GetSpline(SplineMeshComp);
194   Если (SelectedTangentHandle != INDEX_NONE)
197     Вызывает check(SelectedTangentHandle < 2)
198     Объявляет — const auto& Point = Spline.Points[SelectedTangentHandle];
200     Вызывает check(SelectedTangentHandleType != ESelectedTangentHandle::None)
201     Если (SelectedTangentHandleType == ESelectedTangentHandle::Leave)
203       Записывает в OutLocation значение SplineMeshComp->GetComponentTransform().TransformPosition(Point.OutVal + Point.LeaveTangent)
205     Иначе
205       Если (SelectedTangentHandleType == ESelectedTangentHandle::Arrive)
207         Записывает в OutLocation значение SplineMeshComp->GetComponentTransform().TransformPosition(Point.OutVal - Point.ArriveTangent)
210     Возвращает true
212   Иначе
212     Если (SelectedKey != INDEX_NONE)
215       Вызывает check(SelectedKey < 2)
216       Объявляет — const auto& Point = Spline.Points[SelectedKey];
217       Записывает в OutLocation значение SplineMeshComp->GetComponentTransform().TransformPosition(Point.OutVal)
218       Возвращает true
222 Возвращает false
```

<a id="sym-1014833"></a>

## FSplineMeshComponentVisualizer::GetCustomInputCoordinateSystem

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 226 · function

```
bool FSplineMeshComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

AST · строки 226–260

```
228 Если (ViewportClient->GetWidgetCoordSystemSpace() == COORD_Local)
230   Объявляет — USplineMeshComponent* SplineMeshComp = GetEditedSplineMeshComponent();
231   Если (SplineMeshComp != nullptr)
234     Объявляет — int32 Index = SelectedTangentHandle;
235     Если (Index == INDEX_NONE)
238       Записывает в Index значение SelectedKey
241     Если (Index != INDEX_NONE)
243       Объявляет — FInterpCurveVector Spline = GetSpline(SplineMeshComp);
245       Вызывает check(Index < 2)
246       Вызывает check(SelectedTangentHandle != INDEX_NONE || SelectedKey != INDEX_NONE)
248       Объявляет — const auto& Point = Spline.Points[Index];
249       Объявляет — const FVector Tangent = Point.ArriveTangent.IsNearlyZero() ? FVector(1.0f, 0.0f, 0.0f) : Point.ArriveTangent.GetSafeNormal();
250       Объявляет — const FVector Bitangent = (Tangent.Z == 1.0f) ? FVector(1.0f, 0.0f, 0.0f) : FVector(-Tangent.Y, Tangent.X, 0.0f).GetSafeNormal();
251       Объявляет — const FVector Normal = FVector::CrossProduct(Tangent, Bitangent);
253       Записывает в OutMatrix значение FMatrix(Tangent, Bitangent, Normal, FVector::ZeroVector) * FQuatRotationTranslationMatrix(SplineMeshComp->GetComponentTransform().GetRotation(), FVector::ZeroVector)
254       Возвращает true
259 Возвращает false
```

<a id="sym-1014834"></a>

## FSplineMeshComponentVisualizer::HandleInputDelta

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 263 · function

```
bool FSplineMeshComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

AST · строки 263–382

```
265 Объявляет — USplineMeshComponent* SplineMeshComp = GetEditedSplineMeshComponent();
266 Если (SplineMeshComp != nullptr)
268   Если (SelectedTangentHandle != INDEX_NONE)
272     Вызывает check(SelectedTangentHandle < 2)
273     Объявляет — const FVector OldTangent = (SelectedTangentHandle == 0) ? SplineMeshComp->GetStartTangent() : SplineMeshComp->GetEndTangent();
275     Если (!DeltaTranslate.IsZero())
277       Вызывает check(SelectedTangentHandleType != ESelectedTangentHandle::None)
279       Объявляет — const FVector Delta = (SelectedTangentHandleType == ESelectedTangentHandle::Leave) ? DeltaTranslate : -DeltaTranslate;
280       Объявляет — const FVector NewTangent = OldTangent + SplineMeshComp->GetComponentTransform().InverseTransformVector(Delta);
282       Вызывает SplineMeshComp->Modify()
284       Если (SelectedTangentHandle == 0)
286         Вызывает SplineMeshComp->SetStartTangent(NewTangent)
288       Иначе
290         Вызывает SplineMeshComp->SetEndTangent(NewTangent)
294   Иначе
298     Вызывает check(SelectedKey != INDEX_NONE)
299     Вызывает check(SelectedKey < 2)
301     Вызывает SplineMeshComp->Modify()
303     Объявляет — FVector KeyPosition = (SelectedKey == 0) ? SplineMeshComp->GetStartPosition() : SplineMeshComp->GetEndPosition();
304     Объявляет — FVector KeyTangent = (SelectedKey == 0) ? SplineMeshComp->GetStartTangent() : SplineMeshComp->GetEndTangent();
306     Объявляет — bool bModifiedPosition = false;
307     Объявляет — bool bModifiedTangent = false;
309     Если (!DeltaTranslate.IsZero())
312       Объявляет — const FVector CurrentWorldPos = SplineMeshComp->GetComponentTransform().TransformPosition(KeyPosition);
314       Объявляет — const FVector NewWorldPos = CurrentWorldPos + DeltaTranslate;
316       Записывает в KeyPosition значение SplineMeshComp->GetComponentTransform().InverseTransformPosition(NewWorldPos)
318       Записывает в bModifiedPosition значение true
321     Если (!DeltaRotate.IsZero())
324       Записывает в KeyTangent значение DeltaRotate.RotateVector(KeyTangent)
326       Записывает в bModifiedTangent значение true
329     Если (!DeltaScale.IsZero())
333       Объявляет — FVector Direction;
334       Объявляет — double Length;
335       Вызывает KeyTangent.ToDirectionAndLength(Direction, Length)
338       Объявляет — double DeltaScaleValue = (DeltaScale.X != 0.0f) ? DeltaScale.X : ((DeltaScale.Y != 0.0f) ? DeltaScale.Y : DeltaScale.Z);
341       Обновляет Length операцией += с DeltaScaleValue * 10.0f
342       Если (Length == 0.0f)
344         Записывает в Length значение SMALL_NUMBER
347       Записывает в KeyTangent значение Direction * Length
349       Записывает в bModifiedTangent значение true
352     Если (bModifiedPosition)
354       Если (SelectedKey == 0)
356         Вызывает SplineMeshComp->SetStartPosition(KeyPosition)
358       Иначе
360         Вызывает SplineMeshComp->SetEndPosition(KeyPosition)
364     Если (bModifiedTangent)
366       Если (SelectedKey == 0)
368         Вызывает SplineMeshComp->SetStartTangent(KeyTangent)
370       Иначе
372         Вызывает SplineMeshComp->SetEndTangent(KeyTangent)
377   Вызывает NotifyComponentModified()
378   Возвращает true
381 Возвращает false
```

<a id="sym-1014835"></a>

## FSplineMeshComponentVisualizer::HandleInputKey

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 384 · function

```
bool FSplineMeshComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 384–387

```
386 Возвращает false
```

<a id="sym-1014836"></a>

## FSplineMeshComponentVisualizer::EndEditing

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 390 · function

```
void FSplineMeshComponentVisualizer::EndEditing()
```

AST · строки 390–396

```
392 Вызывает SplineMeshPropertyPath.Reset()
393 Записывает в SelectedKey значение INDEX_NONE
394 Записывает в SelectedTangentHandle значение INDEX_NONE
395 Записывает в SelectedTangentHandleType значение ESelectedTangentHandle::None
```

<a id="sym-1014837"></a>

## FSplineMeshComponentVisualizer::GenerateContextMenu

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 399 · function

```
TSharedPtr<SWidget> FSplineMeshComponentVisualizer::GenerateContextMenu() const
```

AST · строки 399–402

```
401 Возвращает SNullWidget::NullWidget
```

<a id="sym-1014838"></a>

## FSplineMeshComponentVisualizer::NotifyComponentModified

Source/Editor/ComponentVisualizers/Private/SplineMeshComponentVisualizer.cpp, строка 405 · function

```
void FSplineMeshComponentVisualizer::NotifyComponentModified()
```

AST · строки 405–414

```
408 Если (SplineMeshPropertyPath.IsValid())
410   Вызывает SplineMeshPropertyPath.GetParentOwningActor()->PostEditMove(true)
413 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1014839"></a>

## FSpotLightComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SpotLightComponentVisualizer.cpp, строка 21 · function

```
void FSpotLightComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 21–50

```
23 Если (View->Family->EngineShowFlags.LightRadius)
25   Объявляет — const USpotLightComponent* SpotLightComp = Cast<const USpotLightComponent>(Component);
26   Если (SpotLightComp != NULL)
28     Объявляет — FTransform TransformNoScale = SpotLightComp->GetComponentTransform();
29     Вызывает TransformNoScale.RemoveScaling()
32     Вызывает DrawWireCapsule(PDI, TransformNoScale.GetTranslation(), TransformNoScale.GetUnitAxis( EAxis::X ), TransformNoScale.GetUnitAxis( EAxis::Y ), TransformNoScale.GetUnitAxis( EAxis::Z ), FColor(231, 239, 0, 255), SpotLightComp->SourceRadius, 0.5f * SpotLightComp->SourceLength + SpotLightComp->SourceRadius, 25, SDPG_World)
36     Вызывает DrawWireSphereCappedCone(PDI, TransformNoScale, SpotLightComp->AttenuationRadius, SpotLightComp->OuterConeAngle, 32, 8, 10, FColor(200, 255, 255), SDPG_World)
39     Если (SpotLightComp->InnerConeAngle > KINDA_SMALL_NUMBER)
41       Вызывает DrawWireSphereCappedCone(PDI, TransformNoScale, SpotLightComp->AttenuationRadius, SpotLightComp->InnerConeAngle, 32, 8, 10, FColor(150, 200, 255), SDPG_World)
44     Если (SpotLightComp->IESTexture)
46       Вызывает LightProfileVisualizer.DrawVisualization( SpotLightComp->IESTexture, TransformNoScale, View, PDI )
```

<a id="sym-1014840"></a>

## FSpringArmComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SpringArmComponentVisualizer.cpp, строка 17 · function

```
void FSpringArmComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 17–23

```
19 Если (const USpringArmComponent* SpringArm = Cast<const USpringArmComponent>(Component))
21   Вызывает PDI->DrawLine( SpringArm->GetComponentLocation(), SpringArm->GetSocketTransform(TEXT("SpringEndpoint"),RTS_World).GetTranslation(), ArmColor, SDPG_World )
```

<a id="sym-1014841"></a>

## FSpringComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/SpringComponentVisualizer.cpp, строка 20 · function

```
void FSpringComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 20–38

```
22 Если (const UPhysicsSpringComponent* SpringComp = Cast<const UPhysicsSpringComponent>(Component))
25   Объявляет — const float CompressionNormalized = SpringComp->GetNormalizedCompressionScalar();
26   Объявляет — uint8 R = FMath::Lerp(RestColor.R, CompressedColor.R, CompressionNormalized);
27   Объявляет — uint8 G = FMath::Lerp(RestColor.G, CompressedColor.G, CompressionNormalized);
28   Объявляет — uint8 B = FMath::Lerp(RestColor.B, CompressedColor.B, CompressionNormalized);
29   Объявляет — const FColor CurrentColor = SpringComp->IsActive() ? FColor(R, G, B) : DisabledColor;
32   Объявляет — const FTransform& WorldTM = SpringComp->GetComponentToWorld();
33   Объявляет — const FVector SpringStart = WorldTM.GetLocation();
34   Объявляет — const FVector SpringEnd = SpringComp->GetSpringCurrentEndPoint();
35   Объявляет — const double HalfHeight = (SpringEnd - SpringStart).Size() * 0.5f + SpringComp->SpringRadius;
36   Вызывает DrawWireCapsule(PDI, FMath::Lerp(SpringStart, SpringEnd, 0.5f), WorldTM.GetUnitAxis(EAxis::Z), WorldTM.GetUnitAxis(EAxis::Y), WorldTM.GetUnitAxis(EAxis::X), CurrentColor, SpringComp->SpringRadius, HalfHeight, 25, SDPG_World)
```

<a id="sym-1014842"></a>

## FStereoLayerComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/StereoLayerComponentVisualizer.cpp, строка 11 · function

```
void FStereoLayerComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 11–18

```
13 Объявляет — const UStereoLayerComponent* StereoLayerComp = Cast<const UStereoLayerComponent>(Component);
14 Если (StereoLayerComp != nullptr && StereoLayerComp->Shape != nullptr)
16   Вызывает StereoLayerComp->Shape->DrawShapeVisualization(View, PDI)
```

<a id="sym-1014843"></a>

## FWorldPartitionStreamingSourceComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Private/WorldPartitionStreamingSourceComponentVisualizer.cpp, строка 9 · function

```
void FWorldPartitionStreamingSourceComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 9–15

```
11 Если (const UWorldPartitionStreamingSourceComponent* StreamingSourceComponent = Cast<const UWorldPartitionStreamingSourceComponent>(Component))
13   Вызывает StreamingSourceComponent->DrawVisualization(View, PDI)
```

<a id="sym-1014844"></a>

## TAttenuatedComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/AttenuatedComponentVisualizer.h, строка 16 · function

```
void TAttenuatedComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 16–124

```
18 Если (IsVisualizerEnabled(View->Family->EngineShowFlags))
20   Объявляет — const T* AttenuatedComponent = Cast<const T>(Component);
21   Если (AttenuatedComponent != nullptr)
23     Объявляет — const FTransform& Transform = AttenuatedComponent->GetComponentTransform();
25     Объявляет — TMultiMap<EAttenuationShape::Type, FBaseAttenuationSettings::AttenuationShapeDetails> ShapeDetailsMap;
26     Вызывает AttenuatedComponent->CollectAttenuationShapesForVisualization(ShapeDetailsMap)
28     Объявляет — const FVector Translation = Transform.GetTranslation();
29     Объявляет — const FVector UnitXAxis = Transform.GetUnitAxis( EAxis::X );
30     Объявляет — const FVector UnitYAxis = Transform.GetUnitAxis( EAxis::Y );
31     Объявляет — const FVector UnitZAxis = Transform.GetUnitAxis( EAxis::Z );
33     Перебор — for (const TPair<EAttenuationShape::Type, FBaseAttenuationSettings::AttenuationShapeDetails>& ShapeDetailsPair : ShapeDetailsMap)
35       Объявляет — const FColor OuterRadiusColor(255, 153, 0);
36       Объявляет — const FColor InnerRadiusColor(216, 130, 0);
38       Объявляет — const FBaseAttenuationSettings::AttenuationShapeDetails& ShapeDetails = ShapeDetailsPair.Value;
39       Выбор ветви — switch (ShapeDetailsPair.Key)
41         Ветка EAttenuationShape::Box
43           Если (ShapeDetails.Falloff > 0.f)
45             Вызывает DrawOrientedWireBox( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, ShapeDetails.Extents + FVector(ShapeDetails.Falloff), OuterRadiusColor, SDPG_World)
46             Вызывает DrawOrientedWireBox( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, ShapeDetails.Extents, InnerRadiusColor, SDPG_World)
48           Иначе
50             Вызывает DrawOrientedWireBox( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, ShapeDetails.Extents, OuterRadiusColor, SDPG_World)
52           Выходит из ближайшего цикла или switch — break;
54         Ветка EAttenuationShape::Capsule
56           Если (ShapeDetails.Falloff > 0.f)
58             Вызывает DrawWireCapsule( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, OuterRadiusColor, ShapeDetails.Extents.Y + ShapeDetails.Falloff, ShapeDetails.Extents.X + ShapeDetails.Falloff, 25, SDPG_World)
59             Вызывает DrawWireCapsule( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, InnerRadiusColor, ShapeDetails.Extents.Y, ShapeDetails.Extents.X, 25, SDPG_World)
61           Иначе
63             Вызывает DrawWireCapsule( PDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, OuterRadiusColor, ShapeDetails.Extents.Y, ShapeDetails.Extents.X, 25, SDPG_World)
65           Выходит из ближайшего цикла или switch — break;
67         Ветка EAttenuationShape::Cone
69           Объявляет — FTransform Origin = Transform;
70           Вызывает Origin.SetScale3D(FVector(1.f))
71           Вызывает Origin.SetTranslation(Translation - (UnitXAxis * ShapeDetails.ConeOffset))
73           Если (ShapeDetails.Falloff > 0.f || ShapeDetails.Extents.Z > 0.f)
75             Объявляет — double ConeRadius = ShapeDetails.Extents.X + ShapeDetails.Falloff + ShapeDetails.ConeOffset;
76             Объявляет — double ConeAngle = ShapeDetails.Extents.Y + ShapeDetails.Extents.Z;
77             Вызывает DrawWireSphereCappedCone(PDI, Origin, ConeRadius, ConeAngle, 16, 4, 10, OuterRadiusColor, SDPG_World)
79             Записывает в ConeRadius значение ShapeDetails.Extents.X + ShapeDetails.ConeOffset
80             Записывает в ConeAngle значение ShapeDetails.Extents.Y
81             Вызывает DrawWireSphereCappedCone(PDI, Origin, ConeRadius, ConeAngle, 16, 4, 10, InnerRadiusColor, SDPG_World )
83           Иначе
85             Объявляет — const double ConeRadius = ShapeDetails.Extents.X + ShapeDetails.ConeOffset;
86             Объявляет — const double ConeAngle = ShapeDetails.Extents.Y;
87             Вызывает DrawWireSphereCappedCone(PDI, Origin, ConeRadius, ConeAngle, 16, 4, 10, OuterRadiusColor, SDPG_World )
90           Если (!FMath::IsNearlyZero(ShapeDetails.ConeSphereRadius, KINDA_SMALL_NUMBER))
92             Если (ShapeDetails.ConeSphereFalloff > 0.f)
94               Вызывает DrawWireSphereAutoSides(PDI, Origin, OuterRadiusColor, ShapeDetails.ConeSphereRadius + ShapeDetails.ConeSphereFalloff, SDPG_World)
95               Вызывает DrawWireSphereAutoSides(PDI, Origin, InnerRadiusColor, ShapeDetails.ConeSphereRadius, SDPG_World)
97             Иначе
99               Вызывает DrawWireSphereAutoSides(PDI, Origin, OuterRadiusColor, ShapeDetails.ConeSphereRadius, SDPG_World)
103           Выходит из ближайшего цикла или switch — break;
105         Ветка EAttenuationShape::Sphere
107           Если (ShapeDetails.Falloff > 0.f)
109             Вызывает DrawWireSphereAutoSides(PDI, Translation, OuterRadiusColor, ShapeDetails.Extents.X + ShapeDetails.Falloff, SDPG_World)
110             Вызывает DrawWireSphereAutoSides(PDI, Translation, InnerRadiusColor, ShapeDetails.Extents.X, SDPG_World)
112           Иначе
114             Вызывает DrawWireSphereAutoSides(PDI, Translation, OuterRadiusColor, ShapeDetails.Extents.X, SDPG_World)
116           Выходит из ближайшего цикла или switch — break;
118         Ветка default
119           Вызывает check(false)
```

<a id="sym-1014845"></a>

## TAttenuatedComponentVisualizer::IsVisualizerEnabled

Source/Editor/ComponentVisualizers/Public/AttenuatedComponentVisualizer.h, строка 128 · prototype

```
bool TAttenuatedComponentVisualizer::IsVisualizerEnabled(const FEngineShowFlags & ShowFlags) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1014846"></a>

## FAudioComponentVisualizer::IsVisualizerEnabled

Source/Editor/ComponentVisualizers/Public/AudioComponentVisualizer.h, строка 11 · function

```
bool FAudioComponentVisualizer::IsVisualizerEnabled(const FEngineShowFlags & ShowFlags) const
```

AST · строки 11–14

```
13 Возвращает ShowFlags.AudioRadius
```

<a id="sym-1014847"></a>

## FComponentVisualizersModule::StartupModule

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 19 · prototype

```
void FComponentVisualizersModule::StartupModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014614)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1014848"></a>

## FComponentVisualizersModule::ShutdownModule

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 24 · prototype

```
void FComponentVisualizersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014615)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1014849"></a>

## FComponentVisualizersModule::SupportsDynamicReloading

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 31 · function

```
bool FComponentVisualizersModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-1014850"></a>

## FComponentVisualizersModule::RegisterComponentVisualizer

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 37 · prototype

```
void FComponentVisualizersModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014616)

Комментарий исходника

```
Register a visualizer for a particular component class
```

<a id="sym-1014851"></a>

## FComponentVisualizersModule::MuteComponentVisualizer

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 40 · prototype

```
void FComponentVisualizersModule::MuteComponentVisualizer(FName ComponentClassName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014617)

Комментарий исходника

```
Mutes a registered visualizer so that it will no longer be used. Can be restored without re-registering.
```

<a id="sym-1014852"></a>

## FComponentVisualizersModule::UnmuteComponentVisualizer

Source/Editor/ComponentVisualizers/Public/ComponentVisualizers.h, строка 43 · prototype

```
void FComponentVisualizersModule::UnmuteComponentVisualizer(FName ComponentClassName)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014618)

Комментарий исходника

```
Unmutes a muted visualizer so that it will be used again by the editor.
```

<a id="sym-1014853"></a>

## FConstraintComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/ConstraintComponentVisualizer.h, строка 18 · prototype

```
UE_API void FConstraintComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014619)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014854"></a>

## FDecalComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/DecalComponentVisualizer.h, строка 18 · prototype

```
UE_API void FDecalComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014620)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014855"></a>

## FForceFeedbackComponentVisualizer::IsVisualizerEnabled

Source/Editor/ComponentVisualizers/Public/ForceFeedbackComponentVisualizer.h, строка 11 · function

```
bool FForceFeedbackComponentVisualizer::IsVisualizerEnabled(const FEngineShowFlags & ShowFlags) const
```

AST · строки 11–14

```
13 Возвращает ShowFlags.ForceFeedbackRadius
```

<a id="sym-1014856"></a>

## FLocalFogVolumeComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/LocalFogVolumeComponentVisualizer.h, строка 18 · prototype

```
UE_API void FLocalFogVolumeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014621)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014857"></a>

## AManipulator::AManipulator

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 33 · prototype

```
UE_API AManipulator::AManipulator()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014622)

<a id="sym-1014858"></a>

## AManipulator::PostEditMove

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 36 · prototype

```
UE_API void AManipulator::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014623)

Комментарий исходника

```
Begin AActor
```

<a id="sym-1014859"></a>

## AManipulator::IsEditorOnly

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 37 · prototype

```
UE_API bool AManipulator::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014624)

<a id="sym-1014860"></a>

## AManipulator::OnPressed

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 41 · prototype

```
UE_API void AManipulator::OnPressed(UViewportInteractor * Interactor,const FHitResult & InHitResult,bool & bOutResultedInDrag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014625)

Комментарий исходника

```
Begin IViewportInteractableInterface
```

<a id="sym-1014861"></a>

## AManipulator::OnHover

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 42 · prototype

```
UE_API void AManipulator::OnHover(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014626)

<a id="sym-1014862"></a>

## AManipulator::OnHoverEnter

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 43 · prototype

```
UE_API void AManipulator::OnHoverEnter(UViewportInteractor * Interactor,const FHitResult & InHitResult)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014627)

<a id="sym-1014863"></a>

## AManipulator::OnHoverLeave

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 44 · prototype

```
UE_API void AManipulator::OnHoverLeave(UViewportInteractor * Interactor,const UActorComponent * NewComponent)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014628)

<a id="sym-1014864"></a>

## AManipulator::OnDragRelease

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 45 · prototype

```
UE_API void AManipulator::OnDragRelease(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014629)

<a id="sym-1014865"></a>

## AManipulator::GetDragOperationComponent

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 46 · function

```
class:UViewportDragOperationComponent * AManipulator::GetDragOperationComponent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-1014866"></a>

## AManipulator::CanBeSelected

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 47 · function

```
bool AManipulator::CanBeSelected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1014867"></a>

## AManipulator::SetAssociatedComponent

Source/Editor/ComponentVisualizers/Public/Manipulator.h, строка 51 · prototype

```
UE_API void AManipulator::SetAssociatedComponent(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014630)

Комментарий исходника

```
Set the component that should be moved when the manipulator was moved.
```

<a id="sym-1014868"></a>

## FPhysicsAnimationComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/PhysicalAnimationComponentVisualizer.h, строка 18 · prototype

```
UE_API void FPhysicsAnimationComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014631)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014869"></a>

## FTextureLightProfileVisualizer::FTextureLightProfileVisualizer

Source/Editor/ComponentVisualizers/Public/PointLightComponentVisualizer.h, строка 20 · prototype

```
FTextureLightProfileVisualizer::FTextureLightProfileVisualizer()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014643)

<a id="sym-1014870"></a>

## FTextureLightProfileVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/PointLightComponentVisualizer.h, строка 22 · prototype

```
void FTextureLightProfileVisualizer::DrawVisualization(UTextureLightProfile * TextureLightProfile,const FTransform & LightTM,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014644)

<a id="sym-1014871"></a>

## FTextureLightProfileVisualizer::UpdateIntensitiesCache

Source/Editor/ComponentVisualizers/Public/PointLightComponentVisualizer.h, строка 25 · prototype

```
bool FTextureLightProfileVisualizer::UpdateIntensitiesCache(UTextureLightProfile * TextureLightProfile,const FTransform & LightTM)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014646)

<a id="sym-1014872"></a>

## FPointLightComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/PointLightComponentVisualizer.h, строка 35 · prototype

```
UE_API void FPointLightComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014632)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014873"></a>

## FRadialForceComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/RadialForceComponentVisualizer.h, строка 18 · prototype

```
UE_API void FRadialForceComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014648)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014874"></a>

## FRectLightComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/RectLightComponentVisualizer.h, строка 18 · prototype

```
UE_API void FRectLightComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014649)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014875"></a>

## FSensingComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/SensingComponentVisualizer.h, строка 18 · prototype

```
UE_API void FSensingComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014651)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014876"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderableLine::FRenderableLine

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 62 · function

```
UE::SplineComponentVisualizer::FPDICache::FRenderableLine::FRenderableLine()
```

AST · строки 62–69

```
63 Инициализирует — : Start(ForceInitToZero) , End(ForceInitToZero) , Color(ForceInitToZero) , DepthPriority(SDPG_World) , Thickness(0.0f) , DepthBias(0.0f)
69 Пустое тело функции.
```

<a id="sym-1014877"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderableLine::FRenderableLine

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 71 · function

```
UE::SplineComponentVisualizer::FPDICache::FRenderableLine::FRenderableLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const ESceneDepthPriorityGroup InDepthPriority=SDPG_World,const float InThickness=0.0f,const float InDepthBias=0.0f)
```

AST · строки 71–78

```
72 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , DepthPriority(InDepthPriority) , Thickness(InThickness) , DepthBias(InDepthBias)
78 Пустое тело функции.
```

<a id="sym-1014878"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderableLine::Draw

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 80 · function

```
void UE::SplineComponentVisualizer::FPDICache::FRenderableLine::Draw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 80–83

```
82 Вызывает PDI->DrawLine(Start, End, Color, static_cast<uint8>(DepthPriority), Thickness, DepthBias)
```

<a id="sym-1014879"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::FRenderablePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 95 · function

```
UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::FRenderablePoint()
```

AST · строки 95–100

```
96 Инициализирует — : Position(ForceInitToZero) , Color(ForceInitToZero) , Size(0.f) , DepthPriority(SDPG_World)
100 Пустое тело функции.
```

<a id="sym-1014880"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::FRenderablePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 102 · function

```
UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::FRenderablePoint(const FVector & InPosition,const FColor & InColor,const float InSize,const ESceneDepthPriorityGroup InDepthPriority=SDPG_World)
```

AST · строки 102–107

```
103 Инициализирует — : Position(InPosition) , Color(InColor) , Size(InSize) , DepthPriority(InDepthPriority)
107 Пустое тело функции.
```

<a id="sym-1014881"></a>

## UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::Draw

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 109 · function

```
void UE::SplineComponentVisualizer::FPDICache::FRenderablePoint::Draw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 109–112

```
111 Вызывает PDI->DrawPoint(Position, Color, Size, static_cast<uint8>(DepthPriority))
```

<a id="sym-1014882"></a>

## UE::SplineComponentVisualizer::FPDICache::TElementBatch::__anon4ee7356e0102

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 124 · function

```
HHitProxy * UE::SplineComponentVisualizer::FPDICache::TElementBatch::__anon4ee7356e0102()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает nullptr
```

<a id="sym-1014883"></a>

## UE::SplineComponentVisualizer::FPDICache::TElementBatch::Draw

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 126 · function

```
void UE::SplineComponentVisualizer::FPDICache::TElementBatch::Draw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 126–131

```
128 Вызывает PDI->SetHitProxy(AllocateHitProxy())
129 Перебор — for (const ElementType& Element : Elements)
129   Вызывает Element.Draw(PDI)
130 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-1014884"></a>

## UE::SplineComponentVisualizer::FPDICache::TElementBatch::AllocateHitProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 135 · function

```
HHitProxy * UE::SplineComponentVisualizer::FPDICache::TElementBatch::AllocateHitProxy() const
```

AST · строки 135–140

```
137 Возвращает AllocHitProxyFunc ? AllocHitProxyFunc() : nullptr
```

<a id="sym-1014885"></a>

## UE::SplineComponentVisualizer::FPDICache::Reset

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 146 · function

```
void UE::SplineComponentVisualizer::FPDICache::Reset()
```

AST · строки 146–150

```
148 Вызывает LineBatches.Reset()
149 Вызывает PointBatches.Reset()
```

<a id="sym-1014886"></a>

## UE::SplineComponentVisualizer::FPDICache::Draw

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 152 · function

```
void UE::SplineComponentVisualizer::FPDICache::Draw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 152–156

```
154 Перебор — for (const FLineBatch& Batch : LineBatches)
154   Вызывает Batch.Draw(PDI)
155 Перебор — for (const FPointBatch& Batch : PointBatches)
155   Вызывает Batch.Draw(PDI)
```

<a id="sym-1014887"></a>

## UE::SplineComponentVisualizer::FPDICache::AddBatch

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 158 · function

```
void UE::SplineComponentVisualizer::FPDICache::AddBatch(FLineBatch && LineBatch)
```

AST · строки 158–162

```
160 Вызывает LineBatches.Add(MoveTemp(LineBatch))
161 Вызывает LineBatch.Elements.Reset()
```

<a id="sym-1014888"></a>

## UE::SplineComponentVisualizer::FPDICache::AddBatch

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 164 · function

```
void UE::SplineComponentVisualizer::FPDICache::AddBatch(FPointBatch && PointBatch)
```

AST · строки 164–168

```
166 Вызывает PointBatches.Add(MoveTemp(PointBatch))
167 Вызывает PointBatch.Elements.Reset()
```

<a id="sym-1014889"></a>

## USplineComponentVisualizerSelectionState::GetVerifiedLastKeyIndexSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 195 · prototype

```
UE_API int32 USplineComponentVisualizerSelectionState::GetVerifiedLastKeyIndexSelected(const int32 InNumSplinePoints) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014661)

Комментарий исходника

```
Checks LastKeyIndexSelected is valid given the number of splint points and returns its value.
```

<a id="sym-1014890"></a>

## USplineComponentVisualizerSelectionState::GetVerifiedSelectedTangentHandle

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 198 · prototype

```
UE_API void USplineComponentVisualizerSelectionState::GetVerifiedSelectedTangentHandle(const int32 InNumSplinePoints,int32 & OutSelectedTangentHandle,ESelectedTangentHandle & OutSelectedTangentHandleType) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014662)

Комментарий исходника

```
Checks TangentHandle and TangentHandleType are valid and sets relevant output parameters.
```

<a id="sym-1014891"></a>

## USplineComponentVisualizerSelectionState::GetSplinePropertyPath

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 200 · function

```
const FComponentPropertyPath USplineComponentVisualizerSelectionState::GetSplinePropertyPath() const
```

AST · строки 200–200

```
200 Возвращает SplinePropertyPath
```

<a id="sym-1014892"></a>

## USplineComponentVisualizerSelectionState::SetSplinePropertyPath

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 201 · function

```
void USplineComponentVisualizerSelectionState::SetSplinePropertyPath(const FComponentPropertyPath & InSplinePropertyPath)
```

Выполняет присваивание SplinePropertyPath из InSplinePropertyPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в SplinePropertyPath значение InSplinePropertyPath
```

<a id="sym-1014893"></a>

## USplineComponentVisualizerSelectionState::GetSelectedKeys

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 203 · function

```
const TSet<int32> & USplineComponentVisualizerSelectionState::GetSelectedKeys() const
```

Границы Ctags · строки 203–203

```
203 Возвращает SelectedKeys
```

<a id="sym-1014894"></a>

## USplineComponentVisualizerSelectionState::ModifySelectedKeys

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 204 · function

```
TSet<int32> & USplineComponentVisualizerSelectionState::ModifySelectedKeys()
```

Границы Ctags · строки 204–204

```
204 Возвращает SelectedKeys
```

<a id="sym-1014895"></a>

## USplineComponentVisualizerSelectionState::GetLastKeyIndexSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 206 · function

```
int32 USplineComponentVisualizerSelectionState::GetLastKeyIndexSelected() const
```

AST · строки 206–206

```
206 Возвращает LastKeyIndexSelected
```

<a id="sym-1014896"></a>

## USplineComponentVisualizerSelectionState::SetLastKeyIndexSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 207 · function

```
void USplineComponentVisualizerSelectionState::SetLastKeyIndexSelected(const int32 InLastKeyIndexSelected)
```

Выполняет присваивание LastKeyIndexSelected из InLastKeyIndexSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в LastKeyIndexSelected значение InLastKeyIndexSelected
```

<a id="sym-1014897"></a>

## USplineComponentVisualizerSelectionState::GetSelectedSegmentIndex

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 209 · function

```
int32 USplineComponentVisualizerSelectionState::GetSelectedSegmentIndex() const
```

AST · строки 209–209

```
209 Возвращает SelectedSegmentIndex
```

<a id="sym-1014898"></a>

## USplineComponentVisualizerSelectionState::SetSelectedSegmentIndex

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 210 · function

```
void USplineComponentVisualizerSelectionState::SetSelectedSegmentIndex(const int32 InSelectedSegmentIndex)
```

Выполняет присваивание SelectedSegmentIndex из InSelectedSegmentIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–210

```
210 Записывает в SelectedSegmentIndex значение InSelectedSegmentIndex
```

<a id="sym-1014899"></a>

## USplineComponentVisualizerSelectionState::GetSelectedTangentHandle

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 212 · function

```
int32 USplineComponentVisualizerSelectionState::GetSelectedTangentHandle() const
```

AST · строки 212–212

```
212 Возвращает SelectedTangentHandle
```

<a id="sym-1014900"></a>

## USplineComponentVisualizerSelectionState::SetSelectedTangentHandle

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 213 · function

```
void USplineComponentVisualizerSelectionState::SetSelectedTangentHandle(const int32 InSelectedTangentHandle)
```

Выполняет присваивание SelectedTangentHandle из InSelectedTangentHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в SelectedTangentHandle значение InSelectedTangentHandle
```

<a id="sym-1014901"></a>

## USplineComponentVisualizerSelectionState::GetSelectedAttributeIndex

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 215 · function

```
int32 USplineComponentVisualizerSelectionState::GetSelectedAttributeIndex() const
```

AST · строки 215–215

```
215 Возвращает SelectedAttributeIndex
```

<a id="sym-1014902"></a>

## USplineComponentVisualizerSelectionState::GetSelectedAttributeName

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 216 · function

```
FName USplineComponentVisualizerSelectionState::GetSelectedAttributeName() const
```

AST · строки 216–216

```
216 Возвращает SelectedAttributeName
```

<a id="sym-1014903"></a>

## USplineComponentVisualizerSelectionState::SetSelectedAttribute

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 217 · function

```
void USplineComponentVisualizerSelectionState::SetSelectedAttribute(const int32 InSelectedAttributeIndex=INDEX_NONE,const FName & InSelectedAttributeName=NAME_None)
```

AST · строки 217–226

```
219 Если (InSelectedAttributeIndex != INDEX_NONE)
222   Вызывает ClearSelectedKeys()
224 Записывает в SelectedAttributeIndex значение InSelectedAttributeIndex
225 Записывает в SelectedAttributeName значение InSelectedAttributeName
```

<a id="sym-1014904"></a>

## USplineComponentVisualizerSelectionState::GetSelectedTangentHandleType

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 228 · function

```
ESelectedTangentHandle USplineComponentVisualizerSelectionState::GetSelectedTangentHandleType() const
```

AST · строки 228–228

```
228 Возвращает SelectedTangentHandleType
```

<a id="sym-1014905"></a>

## USplineComponentVisualizerSelectionState::SetSelectedTangentHandleType

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 229 · function

```
void USplineComponentVisualizerSelectionState::SetSelectedTangentHandleType(const ESelectedTangentHandle InSelectedTangentHandle)
```

Выполняет присваивание SelectedTangentHandleType из InSelectedTangentHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в SelectedTangentHandleType значение InSelectedTangentHandle
```

<a id="sym-1014906"></a>

## USplineComponentVisualizerSelectionState::GetSelectedSplinePosition

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 231 · function

```
FVector USplineComponentVisualizerSelectionState::GetSelectedSplinePosition() const
```

AST · строки 231–231

```
231 Возвращает SelectedSplinePosition
```

<a id="sym-1014907"></a>

## USplineComponentVisualizerSelectionState::SetSelectedSplinePosition

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 232 · function

```
void USplineComponentVisualizerSelectionState::SetSelectedSplinePosition(const FVector & InSelectedSplinePosition)
```

Выполняет присваивание SelectedSplinePosition из InSelectedSplinePosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в SelectedSplinePosition значение InSelectedSplinePosition
```

<a id="sym-1014908"></a>

## USplineComponentVisualizerSelectionState::GetCachedRotation

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 234 · function

```
FQuat USplineComponentVisualizerSelectionState::GetCachedRotation() const
```

AST · строки 234–234

```
234 Возвращает CachedRotation
```

<a id="sym-1014909"></a>

## USplineComponentVisualizerSelectionState::SetCachedRotation

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 235 · function

```
void USplineComponentVisualizerSelectionState::SetCachedRotation(const FQuat & InCachedRotation)
```

Выполняет присваивание CachedRotation из InCachedRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в CachedRotation значение InCachedRotation
```

<a id="sym-1014910"></a>

## USplineComponentVisualizerSelectionState::Reset

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 237 · prototype

```
UE_API void USplineComponentVisualizerSelectionState::Reset()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014663)

<a id="sym-1014911"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedKeys

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 238 · prototype

```
UE_API void USplineComponentVisualizerSelectionState::ClearSelectedKeys()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014664)

<a id="sym-1014912"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedSegmentIndex

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 239 · prototype

```
UE_API void USplineComponentVisualizerSelectionState::ClearSelectedSegmentIndex()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014665)

<a id="sym-1014913"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedTangentHandle

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 240 · prototype

```
UE_API void USplineComponentVisualizerSelectionState::ClearSelectedTangentHandle()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014666)

<a id="sym-1014914"></a>

## USplineComponentVisualizerSelectionState::ClearSelectedAttribute

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 241 · function

```
void USplineComponentVisualizerSelectionState::ClearSelectedAttribute()
```

Передаёт управление SetSelectedAttribute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает SetSelectedAttribute()
```

<a id="sym-1014915"></a>

## USplineComponentVisualizerSelectionState::IsSplinePointSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 243 · prototype

```
UE_API bool USplineComponentVisualizerSelectionState::IsSplinePointSelected(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014667)

<a id="sym-1014916"></a>

## HSplineVisProxy::DECLARE_HIT_PROXY

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 289 · prototype

```
HSplineVisProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1014917"></a>

## HSplineVisProxy::HSplineVisProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 291 · function

```
HSplineVisProxy::HSplineVisProxy(const UActorComponent * InComponent)
```

AST · строки 291–293

```
292 Инициализирует — : HComponentVisProxy(InComponent, HPP_Wireframe)
293 Пустое тело функции.
```

<a id="sym-1014918"></a>

## HSplineVisProxy::GetMouseCursor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 295 · function

```
EMouseCursor::Type HSplineVisProxy::GetMouseCursor()
```

AST · строки 295–298

```
297 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1014919"></a>

## HSplineKeyProxy::DECLARE_HIT_PROXY

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 304 · prototype

```
HSplineKeyProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1014920"></a>

## HSplineKeyProxy::HSplineKeyProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 306 · function

```
HSplineKeyProxy::HSplineKeyProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 306–309

```
307 Инициализирует — : HSplineVisProxy(InComponent) , KeyIndex(InKeyIndex)
309 Пустое тело функции.
```

<a id="sym-1014921"></a>

## HSplineKeyProxy::GetMouseCursor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 313 · function

```
EMouseCursor::Type HSplineKeyProxy::GetMouseCursor()
```

AST · строки 313–316

```
315 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1014922"></a>

## HSplineAttributeKeyProxy::DECLARE_HIT_PROXY

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 322 · prototype

```
HSplineAttributeKeyProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1014923"></a>

## HSplineAttributeKeyProxy::HSplineAttributeKeyProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 324 · function

```
HSplineAttributeKeyProxy::HSplineAttributeKeyProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 324–327

```
325 Инициализирует — : HSplineVisProxy(InComponent) , KeyIndex(InKeyIndex)
327 Пустое тело функции.
```

<a id="sym-1014924"></a>

## HSplineAttributeKeyProxy::GetMouseCursor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 331 · function

```
EMouseCursor::Type HSplineAttributeKeyProxy::GetMouseCursor()
```

AST · строки 331–334

```
333 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1014925"></a>

## HSplineSegmentProxy::DECLARE_HIT_PROXY

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 340 · prototype

```
HSplineSegmentProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1014926"></a>

## HSplineSegmentProxy::HSplineSegmentProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 342 · function

```
HSplineSegmentProxy::HSplineSegmentProxy(const UActorComponent * InComponent,int32 InSegmentIndex)
```

AST · строки 342–345

```
343 Инициализирует — : HSplineVisProxy(InComponent) , SegmentIndex(InSegmentIndex)
345 Пустое тело функции.
```

<a id="sym-1014927"></a>

## HSplineSegmentProxy::GetMouseCursor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 349 · function

```
EMouseCursor::Type HSplineSegmentProxy::GetMouseCursor()
```

AST · строки 349–352

```
351 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1014928"></a>

## HSplineTangentHandleProxy::DECLARE_HIT_PROXY

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 358 · prototype

```
HSplineTangentHandleProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1014929"></a>

## HSplineTangentHandleProxy::HSplineTangentHandleProxy

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 360 · function

```
HSplineTangentHandleProxy::HSplineTangentHandleProxy(const UActorComponent * InComponent,int32 InKeyIndex,bool bInArriveTangent)
```

AST · строки 360–364

```
361 Инициализирует — : HSplineVisProxy(InComponent) , KeyIndex(InKeyIndex) , bArriveTangent(bInArriveTangent)
364 Пустое тело функции.
```

<a id="sym-1014930"></a>

## HSplineTangentHandleProxy::GetMouseCursor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 369 · function

```
EMouseCursor::Type HSplineTangentHandleProxy::GetMouseCursor()
```

AST · строки 369–372

```
371 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1014931"></a>

## FSplineComponentVisualizer::FSplineComponentVisualizer

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 393 · prototype

```
UE_API FSplineComponentVisualizer::FSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014670)

<a id="sym-1014932"></a>

## FSplineComponentVisualizer::~FSplineComponentVisualizer

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 394 · prototype

```
UE_API FSplineComponentVisualizer::~FSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014674)

<a id="sym-1014933"></a>

## FSplineComponentVisualizer::OnRegister

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 397 · prototype

```
UE_API void FSplineComponentVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014672)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1014934"></a>

## FSplineComponentVisualizer::ShouldShowForSelectedSubcomponents

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 398 · prototype

```
UE_API bool FSplineComponentVisualizer::ShouldShowForSelectedSubcomponents(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014673)

<a id="sym-1014935"></a>

## FSplineComponentVisualizer::DrawVisualization

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 399 · prototype

```
UE_API void FSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014683)

<a id="sym-1014936"></a>

## FSplineComponentVisualizer::VisProxyHandleClick

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 400 · prototype

```
UE_API bool FSplineComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014690)

<a id="sym-1014937"></a>

## FSplineComponentVisualizer::DrawVisualizationHUD

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 402 · prototype

```
UE_API void FSplineComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014686)

Комментарий исходника

```
Draw HUD on viewport for the supplied component
```

<a id="sym-1014938"></a>

## FSplineComponentVisualizer::EndEditing

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 403 · prototype

```
UE_API void FSplineComponentVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014726)

<a id="sym-1014939"></a>

## FSplineComponentVisualizer::GetWidgetLocation

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 404 · prototype

```
UE_API bool FSplineComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014694)

<a id="sym-1014940"></a>

## FSplineComponentVisualizer::GetCustomInputCoordinateSystem

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 405 · prototype

```
UE_API bool FSplineComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014695)

<a id="sym-1014941"></a>

## FSplineComponentVisualizer::HandleInputDelta

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 406 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014702)

<a id="sym-1014942"></a>

## FSplineComponentVisualizer::HandleInputKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 407 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014706)

<a id="sym-1014943"></a>

## FSplineComponentVisualizer::HandleModifiedClick

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 409 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014707)

Комментарий исходника

```
Handle click modified by Alt, Ctrl and/or Shift. The input HitProxy may not be on this component.
```

<a id="sym-1014944"></a>

## FSplineComponentVisualizer::HandleBoxSelect

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 411 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014708)

Комментарий исходника

```
Handle box select input
```

<a id="sym-1014945"></a>

## FSplineComponentVisualizer::HandleFrustumSelect

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 413 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014709)

Комментарий исходника

```
Handle frustum select input
```

<a id="sym-1014946"></a>

## FSplineComponentVisualizer::HasFocusOnSelectionBoundingBox

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 415 · prototype

```
UE_API bool FSplineComponentVisualizer::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014710)

Комментарий исходника

```
Return whether focus on selection should focus on bounding box defined by active visualizer
```

<a id="sym-1014947"></a>

## FSplineComponentVisualizer::HandleSnapTo

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 417 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014711)

Комментарий исходника

```
Pass snap input to active visualizer
```

<a id="sym-1014948"></a>

## FSplineComponentVisualizer::TrackingStopped

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 419 · prototype

```
UE_API void FSplineComponentVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014712)

Комментарий исходника

```
Gets called when the mouse tracking has stopped (dragging behavior)
```

<a id="sym-1014949"></a>

## FSplineComponentVisualizer::GetEditedComponent

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 421 · prototype

```
UE_API UActorComponent * FSplineComponentVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014693)

Комментарий исходника

```
Get currently edited component, this is needed to reset the active visualizer after undo/redo
```

<a id="sym-1014950"></a>

## FSplineComponentVisualizer::GenerateContextMenu

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 422 · prototype

```
UE_API TSharedPtr<SWidget> FSplineComponentVisualizer::GenerateContextMenu() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014774)

<a id="sym-1014951"></a>

## FSplineComponentVisualizer::IsVisualizingArchetype

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 423 · prototype

```
UE_API bool FSplineComponentVisualizer::IsVisualizingArchetype() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014696)

<a id="sym-1014952"></a>

## FSplineComponentVisualizer::GenerateContextMenuSections

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 427 · prototype

```
UE_API void FSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014775)

Комментарий исходника

```
Add menu sections to the context menu
```

<a id="sym-1014953"></a>

## FSplineComponentVisualizer::GetEditedSplineComponent

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 430 · prototype

```
UE_API USplineComponent * FSplineComponentVisualizer::GetEditedSplineComponent() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014692)

Комментарий исходника

```
Get the spline component we are currently editing
```

<a id="sym-1014954"></a>

## FSplineComponentVisualizer::GetSelectedKeys

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 432 · function

```
const TSet<int32> & FSplineComponentVisualizer::GetSelectedKeys() const
```

Границы Ctags · строки 432–432

```
432 Вызывает check(SelectionState)
432 Возвращает SelectionState->GetSelectedKeys()
```

<a id="sym-1014955"></a>

## FSplineComponentVisualizer::HandleSelectFirstLastSplinePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 435 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleSelectFirstLastSplinePoint(USplineComponent * InSplineComponent,bool bFirstPoint)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014764)

Комментарий исходника

```
Select first or last spline point, returns true if the spline component being edited has changed
```

<a id="sym-1014956"></a>

## FSplineComponentVisualizer::HandleSelectPrevNextSplinePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 437 · prototype

```
UE_API void FSplineComponentVisualizer::HandleSelectPrevNextSplinePoint(bool bNext,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014765)

<a id="sym-1014957"></a>

## FSplineComponentVisualizer::HandleSelectAllSplinePoints

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 440 · prototype

```
UE_API bool FSplineComponentVisualizer::HandleSelectAllSplinePoints(USplineComponent * InSplineComponent)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014766)

Комментарий исходника

```
Select all spline points, , returns true if the spline component being edited has changed
```

<a id="sym-1014958"></a>

## FSplineComponentVisualizer::OnSelectPrevNextSplinePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 443 · prototype

```
UE_API void FSplineComponentVisualizer::OnSelectPrevNextSplinePoint(bool bNextPoint,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014768)

Комментарий исходника

```
Select next or prev spline point, loops when last point is currently selected
```

<a id="sym-1014959"></a>

## FSplineComponentVisualizer::SetCachedRotation

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 446 · prototype

```
UE_API void FSplineComponentVisualizer::SetCachedRotation(const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014770)

Комментарий исходника

```
Sets the new cached rotation on the visualizer
```

<a id="sym-1014960"></a>

## FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 450 · prototype

```
UE_API bool FSplineComponentVisualizer::IsAnySelectedKeyIndexOutOfRange(const USplineComponent * Comp) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014697)

Комментарий исходника

```
Determine if any selected key index is out of range (perhaps because something external has modified the spline)
```

<a id="sym-1014961"></a>

## FSplineComponentVisualizer::IsSingleKeySelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 453 · prototype

```
UE_API bool FSplineComponentVisualizer::IsSingleKeySelected() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014699)

Комментарий исходника

```
Whether a single spline key is currently selected
```

<a id="sym-1014962"></a>

## FSplineComponentVisualizer::AreMultipleKeysSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 456 · prototype

```
UE_API bool FSplineComponentVisualizer::AreMultipleKeysSelected() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014700)

Комментарий исходника

```
Whether a multiple spline keys are currently selected
```

<a id="sym-1014963"></a>

## FSplineComponentVisualizer::AreKeysSelected

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 459 · prototype

```
UE_API bool FSplineComponentVisualizer::AreKeysSelected() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014701)

Комментарий исходника

```
Whether any keys are currently selected
```

<a id="sym-1014964"></a>

## FSplineComponentVisualizer::SelectSplinePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 462 · prototype

```
UE_API void FSplineComponentVisualizer::SelectSplinePoint(int32 SelectIndex,bool bAddToSelection)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014771)

Комментарий исходника

```
Select spline point at specified index
```

<a id="sym-1014965"></a>

## FSplineComponentVisualizer::TransformSelectedTangent

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 465 · prototype

```
UE_API bool FSplineComponentVisualizer::TransformSelectedTangent(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014703)

Комментарий исходника

```
Transforms selected tangent by given translation
```

<a id="sym-1014966"></a>

## FSplineComponentVisualizer::TransformSelectedKeys

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 468 · prototype

```
UE_API bool FSplineComponentVisualizer::TransformSelectedKeys(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate,const FRotator & InDeltaRotate=FRotator::ZeroRotator,const FVector & InDeltaScale=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014704)

Комментарий исходника

```
Transforms selected tangent by given translate, rotate and scale
```

<a id="sym-1014967"></a>

## FSplineComponentVisualizer::TransformSelectedAttribute

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 471 · prototype

```
UE_API bool FSplineComponentVisualizer::TransformSelectedAttribute(EPropertyChangeType::Type InPropertyChangeType,const FVector & InDeltaTranslate)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014705)

Комментарий исходника

```
Transforms selected attribute by given translation
```

<a id="sym-1014968"></a>

## FSplineComponentVisualizer::ChangeSelectionState

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 474 · prototype

```
UE_API void FSplineComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014688)

Комментарий исходника

```
Update the key selection state of the visualizer
```

<a id="sym-1014969"></a>

## FSplineComponentVisualizer::DuplicateKeyForAltDrag

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 477 · prototype

```
UE_API bool FSplineComponentVisualizer::DuplicateKeyForAltDrag(const FVector & InDrag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014734)

Комментарий исходника

```
Alt-drag: duplicates the selected spline key
```

<a id="sym-1014970"></a>

## FSplineComponentVisualizer::UpdateDuplicateKeyForAltDrag

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 480 · prototype

```
UE_API bool FSplineComponentVisualizer::UpdateDuplicateKeyForAltDrag(const FVector & InDrag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014735)

Комментарий исходника

```
Alt-drag: updates duplicated selected spline key
```

<a id="sym-1014971"></a>

## FSplineComponentVisualizer::FindNearest

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 483 · prototype

```
UE_API float FSplineComponentVisualizer::FindNearest(const FVector & InLocalPos,int32 InSegmentStartIndex,FVector & OutSplinePos,FVector & OutSplineTangent) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014736)

Комментарий исходника

```
Return spline data for point on spline closest to input point
```

<a id="sym-1014972"></a>

## FSplineComponentVisualizer::SplitSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 486 · prototype

```
UE_API void FSplineComponentVisualizer::SplitSegment(const FVector & InWorldPos,int32 InSegmentIndex,bool bCopyFromSegmentBeginIndex=true)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014737)

Комментарий исходника

```
Split segment using given world position
```

<a id="sym-1014973"></a>

## FSplineComponentVisualizer::UpdateSplitSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 489 · prototype

```
UE_API void FSplineComponentVisualizer::UpdateSplitSegment(const FVector & InDrag)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014738)

Комментарий исходника

```
Update split segment based on drag offset
```

<a id="sym-1014974"></a>

## FSplineComponentVisualizer::AddSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 492 · prototype

```
UE_API void FSplineComponentVisualizer::AddSegment(const FVector & InWorldPos,bool bAppend)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014739)

Комментарий исходника

```
Add segment to beginning or end of spline
```

<a id="sym-1014975"></a>

## FSplineComponentVisualizer::UpdateAddSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 495 · prototype

```
UE_API void FSplineComponentVisualizer::UpdateAddSegment(const FVector & InWorldPos)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014740)

Комментарий исходника

```
Add segment to beginning or end of spline
```

<a id="sym-1014976"></a>

## FSplineComponentVisualizer::ResetAllowDuplication

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 498 · prototype

```
UE_API void FSplineComponentVisualizer::ResetAllowDuplication()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014741)

Комментарий исходника

```
Alt-drag: duplicates the selected spline key
```

<a id="sym-1014977"></a>

## FSplineComponentVisualizer::SnapKeysToLastSelectedAxisPosition

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 501 · prototype

```
UE_API void FSplineComponentVisualizer::SnapKeysToLastSelectedAxisPosition(const EAxis::Type InAxis,TArray<int32> InSnapKeys)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014725)

Комментарий исходника

```
Snapping: snap keys to axis position of last selected key
```

<a id="sym-1014978"></a>

## FSplineComponentVisualizer::SnapKeyToActor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 504 · prototype

```
UE_API void FSplineComponentVisualizer::SnapKeyToActor(const AActor * InActor,const ESplineComponentSnapMode SnapMode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014717)

Комментарий исходника

```
Snapping: snap key to selected actor
```

<a id="sym-1014979"></a>

## FSplineComponentVisualizer::SnapKeyToTransform

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 507 · prototype

```
UE_API void FSplineComponentVisualizer::SnapKeyToTransform(const ESplineComponentSnapMode InSnapMode,const FVector & InWorldPos,const FVector & InWorldUpVector,const FVector & InWorldForwardVector,const FVector & InScale,const USplineMetadata * InCopySplineMetadata=nullptr,const int32 InCopySplineMetadataKey=0)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014718)

Комментарий исходника

```
Snapping: generic method for snapping selected keys to given transform
```

<a id="sym-1014980"></a>

## FSplineComponentVisualizer::SetSnapToActorMode

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 516 · prototype

```
UE_API void FSplineComponentVisualizer::SetSnapToActorMode(const bool bInIsSnappingToActor,const ESplineComponentSnapMode InSnapMode=ESplineComponentSnapMode::Snap)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014728)

Комментарий исходника

```
Snapping: set snap to actor temporary mode
```

<a id="sym-1014981"></a>

## FSplineComponentVisualizer::GetSnapToActorMode

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 519 · prototype

```
UE_API bool FSplineComponentVisualizer::GetSnapToActorMode(ESplineComponentSnapMode & OutSnapMode) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014729)

Комментарий исходника

```
Snapping: get snap to actor temporary mode
```

<a id="sym-1014982"></a>

## FSplineComponentVisualizer::ResetTempModes

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 522 · prototype

```
UE_API void FSplineComponentVisualizer::ResetTempModes()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014727)

Комментарий исходника

```
Reset temporary modes after inputs are handled.
```

<a id="sym-1014983"></a>

## FSplineComponentVisualizer::UpdateSelectedSplineComponent

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 525 · prototype

```
UE_API const USplineComponent * FSplineComponentVisualizer::UpdateSelectedSplineComponent(HComponentVisProxy * VisProxy)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014689)

Комментарий исходника

```
Updates the component and selected properties if the component has changed
```

<a id="sym-1014984"></a>

## FSplineComponentVisualizer::OnDeleteKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 527 · prototype

```
UE_API void FSplineComponentVisualizer::OnDeleteKey()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014742)

<a id="sym-1014985"></a>

## FSplineComponentVisualizer::CanDeleteKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 528 · prototype

```
UE_API bool FSplineComponentVisualizer::CanDeleteKey() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014744)

<a id="sym-1014986"></a>

## FSplineComponentVisualizer::OnDuplicateKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 531 · prototype

```
UE_API void FSplineComponentVisualizer::OnDuplicateKey()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014730)

Комментарий исходника

```
Duplicates selected spline keys in place
```

<a id="sym-1014987"></a>

## FSplineComponentVisualizer::IsKeySelectionValid

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 532 · prototype

```
UE_API bool FSplineComponentVisualizer::IsKeySelectionValid() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014745)

<a id="sym-1014988"></a>

## FSplineComponentVisualizer::OnAddKeyToSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 534 · prototype

```
UE_API void FSplineComponentVisualizer::OnAddKeyToSegment()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014733)

<a id="sym-1014989"></a>

## FSplineComponentVisualizer::CanAddKeyToSegment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 535 · prototype

```
UE_API bool FSplineComponentVisualizer::CanAddKeyToSegment() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014732)

<a id="sym-1014990"></a>

## FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 537 · prototype

```
UE_API void FSplineComponentVisualizer::OnSnapKeyToNearestSplinePoint(ESplineComponentSnapMode InSnapMode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014713)

<a id="sym-1014991"></a>

## FSplineComponentVisualizer::OnSnapKeyToActor

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 539 · prototype

```
UE_API void FSplineComponentVisualizer::OnSnapKeyToActor(const ESplineComponentSnapMode InSnapMode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014716)

<a id="sym-1014992"></a>

## FSplineComponentVisualizer::OnSnapAllToAxis

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 541 · prototype

```
UE_API void FSplineComponentVisualizer::OnSnapAllToAxis(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014719)

<a id="sym-1014993"></a>

## FSplineComponentVisualizer::OnSnapSelectedToAxis

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 543 · prototype

```
UE_API void FSplineComponentVisualizer::OnSnapSelectedToAxis(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014720)

<a id="sym-1014994"></a>

## FSplineComponentVisualizer::OnStraightenKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 545 · prototype

```
UE_API void FSplineComponentVisualizer::OnStraightenKey(int32 Direction)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014721)

<a id="sym-1014995"></a>

## FSplineComponentVisualizer::StraightenKey

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 546 · prototype

```
UE_API void FSplineComponentVisualizer::StraightenKey(int32 KeyToStraighten,int32 KeyToStraightenToward)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014722)

<a id="sym-1014996"></a>

## FSplineComponentVisualizer::OnToggleSnapTangentAdjustment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 548 · prototype

```
UE_API void FSplineComponentVisualizer::OnToggleSnapTangentAdjustment()
```

[Разбор связанной реализации](symbols-1015.md#sym-1014723)

<a id="sym-1014997"></a>

## FSplineComponentVisualizer::IsSnapTangentAdjustment

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 549 · prototype

```
UE_API bool FSplineComponentVisualizer::IsSnapTangentAdjustment() const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014724)

<a id="sym-1014998"></a>

## FSplineComponentVisualizer::OnLockAxis

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 551 · prototype

```
UE_API void FSplineComponentVisualizer::OnLockAxis(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014746)

<a id="sym-1014999"></a>

## FSplineComponentVisualizer::IsLockAxisSet

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 552 · prototype

```
UE_API bool FSplineComponentVisualizer::IsLockAxisSet(EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1015.md#sym-1014747)

<a id="sym-1015000"></a>

## FSplineComponentVisualizer::OnResetToAutomaticTangent

Source/Editor/ComponentVisualizers/Public/SplineComponentVisualizer.h, строка 554 · prototype

```
UE_API void FSplineComponentVisualizer::OnResetToAutomaticTangent(EInterpCurveMode Mode)
```

[Разбор связанной реализации](symbols-1015.md#sym-1014748)


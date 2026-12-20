# Записи 801001–802000

[По модулям](README.md) · [Предыдущий том](symbols-0801.md) · [Следующий том](symbols-0803.md)

<a id="sym-801001"></a>

## FDisplayClusterViewport::ReleaseAllResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 298 · function

```
void FDisplayClusterViewport::ReleaseAllResources()
```

AST · строки 298–309

```
301 Вызывает Resources.ReleaseAllResources()
304 Вызывает CleanupViewState()
308 Вызывает ViewStates.Reset()
```

<a id="sym-801002"></a>

## FDisplayClusterViewport::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 311 · function

```
void FDisplayClusterViewport::OnHandleStartScene()
```

AST · строки 311–335

```
313 Если (UninitializedProjectionPolicy.IsValid())
315   Если (UninitializedProjectionPolicy->HandleStartScene(this))
317     Записывает в ProjectionPolicy значение UninitializedProjectionPolicy
318     Вызывает UninitializedProjectionPolicy.Reset()
320     Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::HandleStartScene_InvalidProjectionPolicy)
323 Иначе
326   Если (!ProjectionPolicy.IsValid())
329     Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::HandleStartScene_InvalidProjectionPolicy))
331       Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "No projection policy assigned for Viewports '%ls'.", *GetId())
```

<a id="sym-801003"></a>

## FDisplayClusterViewport::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 337 · function

```
void FDisplayClusterViewport::OnHandleEndScene()
```

AST · строки 337–347

```
339 Если (ProjectionPolicy.IsValid())
341   Вызывает ProjectionPolicy->HandleEndScene(this)
342   Записывает в UninitializedProjectionPolicy значение ProjectionPolicy
343   Вызывает ProjectionPolicy.Reset()
346 Вызывает CleanupViewState()
```

<a id="sym-801004"></a>

## FDisplayClusterViewport::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 349 · function

```
void FDisplayClusterViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 349–352

```
350 Пустое тело функции.
```

<a id="sym-801005"></a>

## FDisplayClusterViewport::SetViewportBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 355 · function

```
void FDisplayClusterViewport::SetViewportBufferRatio(const float InBufferRatio)
```

AST · строки 355–368

```
357 Объявляет — const float BufferRatio = FLegacyScreenPercentageDriver::GetCVarResolutionFraction() * InBufferRatio;
358 Если (RenderSettings.BufferRatio > BufferRatio)
360   Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
363     Вызывает ViewportManager->ResetSceneRenderTargetSize()
367 Записывает в RenderSettings.BufferRatio значение BufferRatio
```

<a id="sym-801006"></a>

## FDisplayClusterViewport::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 370 · function

```
void FDisplayClusterViewport::SetupSceneView(uint32 ContextNum,class UWorld * World,FSceneViewFamily & InOutViewFamily,FSceneView & InOutView) const
```

AST · строки 370–449

```
372 Вызывает check(IsInGameThread())
373 Вызывает check(Contexts.IsValidIndex(ContextNum))
376 Вызывает IDisplayClusterViewportManager::SetupSceneView(RenderSettings.CaptureMode, InOutViewFamily, InOutView)
379 Если (RenderSettings.CaptureMode == EDisplayClusterViewportCaptureMode::MoviePipeline)
382   Вызывает VisibilitySettings.SetupSceneView(*this, InOutView)
384   Завершает вызов без значения
388 Если (OpenColorIO.IsValid() && OpenColorIO->GetConversionSettings().IsValid())
390   Вызывает OpenColorIO->SetupSceneView(InOutViewFamily, InOutView)
395 Иначе
395   Если (RenderSettings.HasAnyMediaStates(EDisplayClusterViewportMediaState::CaptureLateOCIO))
397     Вызывает FOpenColorIORendering::PrepareView(InOutViewFamily, InOutView)
400 Если (Contexts[ContextNum].GPUIndex >= 0)
403   Записывает в InOutView.bOverrideGPUMask значение true
404   Записывает в InOutView.GPUMask значение FRHIGPUMask::FromIndex((uint32)Contexts[ContextNum].GPUIndex)
407 Если (Contexts[ContextNum].bOverrideCrossGPUTransfer || !RenderSettings.bEnableCrossGPUTransfer)
410   Записывает в InOutView.bAllowCrossGPUTransfer значение false
414 Вызывает VisibilitySettings.SetupSceneView(*this, InOutView)
417 Вызывает CameraMotionBlur.SetupSceneView(Contexts[ContextNum], InOutView)
420 Вызывает CameraDepthOfField.SetupSceneView(InOutView)
423 Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
425   Вызывает ViewportManager->AutoExposure->ConfigureAutoExposureForSceneView(*this, ContextNum, InOutView)
429 Если (UDisplayClusterDisplayDeviceBaseComponent* InDisplayDeviceComponent = GetDisplayDeviceComponent(Configuration->GetPreviewSettings().DisplayDeviceRootActorType))
431   Вызывает InDisplayDeviceComponent->SetupSceneView(*ViewportPreview, ContextNum, InOutViewFamily, InOutView)
435 Вызывает FDisplayClusterUpscaler::SetupSceneView(*this, RenderSettings.UpscalerSettings, InOutViewFamily, InOutView)
438 Если (InOutView.State && World && World->Scene)
440   Если (ShouldUseLumenPerView())
442     Вызывает InOutView.State->AddLumenSceneData(World->Scene)
444   Иначе
446     Вызывает InOutView.State->RemoveLumenSceneData(World->Scene)
```

<a id="sym-801007"></a>

## FDisplayClusterViewport::GetClusterRenderTargetRatioMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 451 · function

```
float FDisplayClusterViewport::GetClusterRenderTargetRatioMult(const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

AST · строки 451–467

```
453 Объявляет — float ClusterRenderTargetRatioMult = InFrameSettings.ClusterRenderTargetRatioMult;
456 Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target))
458   Обновляет ClusterRenderTargetRatioMult операцией *= с InFrameSettings.ClusterICVFXOuterViewportRenderTargetRatioMult
460 Иначе
460   Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
462     Обновляет ClusterRenderTargetRatioMult операцией *= с InFrameSettings.ClusterICVFXInnerViewportRenderTargetRatioMult
466 Возвращает FMath::Clamp(ClusterRenderTargetRatioMult, 0.f, 1.f)
```

<a id="sym-801008"></a>

## FDisplayClusterViewport::GetDesiredContextSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 469 · function

```
FIntPoint FDisplayClusterViewport::GetDesiredContextSize(const FIntPoint & InContextSize,const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

AST · строки 469–491

```
473 Объявляет — FIntPoint CustomCustomRenderTargetSize;
474 Объявляет — const FIntPoint InSize = (ProjectionPolicy.IsValid() && ProjectionPolicy->GetCustomRenderTargetSize(this, CustomCustomRenderTargetSize)) ? CustomCustomRenderTargetSize : InContextSize;
476 Объявляет — const float ClusterRenderTargetRatioMult = GetClusterRenderTargetRatioMult(InFrameSettings);
479 Объявляет — const float RenderTargetAdaptRatio = FDisplayClusterViewportHelpers::GetValidSizeMultiplier(InSize, RenderSettings.RenderTargetAdaptRatio, ClusterRenderTargetRatioMult * RenderSettings.RenderTargetRatio);
480 Объявляет — const float RenderTargetRatio = FDisplayClusterViewportHelpers::GetValidSizeMultiplier(InSize, RenderSettings.RenderTargetRatio, ClusterRenderTargetRatioMult * RenderTargetAdaptRatio);
481 Объявляет — const float ClusterMult = FDisplayClusterViewportHelpers::GetValidSizeMultiplier(InSize, ClusterRenderTargetRatioMult, RenderTargetRatio * RenderTargetAdaptRatio);
483 Объявляет — const float FinalRenderTargetMult = FMath::Max(RenderTargetAdaptRatio * RenderTargetRatio * ClusterMult, 0.f);
486 Объявляет — FIntPoint DesiredContextSize = (ProjectionPolicy.IsValid() && !ProjectionPolicy->ShouldUseAnySizeScaleForRenderTarget(this)) ? InSize // Use original RenderTarget size. : FDisplayClusterViewportHelpers::ScaleTextureSize(InSize, FinalRenderTargetMult);
490 Возвращает InFrameSettings.ApplyViewportSizeConstraint(*this, DesiredContextSize)
```

<a id="sym-801009"></a>

## FDisplayClusterViewport::GetCustomBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 493 · function

```
float FDisplayClusterViewport::GetCustomBufferRatio(const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

AST · строки 493–512

```
495 Объявляет — float CustomBufferRatio = RenderSettings.BufferRatio;
498 Обновляет CustomBufferRatio операцией *= с InFrameSettings.ClusterBufferRatioMult
500 Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target))
503   Обновляет CustomBufferRatio операцией *= с InFrameSettings.ClusterICVFXOuterViewportBufferRatioMult
505 Иначе
505   Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
508     Обновляет CustomBufferRatio операцией *= с InFrameSettings.ClusterICVFXInnerFrustumBufferRatioMult
511 Возвращает CustomBufferRatio
```

<a id="sym-801010"></a>

## FDisplayClusterViewport::ResetFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 514 · function

```
void FDisplayClusterViewport::ResetFrameContexts()
```

AST · строки 514–523

```
516 Вызывает Resources.ReleaseAllResources()
521 Вызывает CurrentFrameData.Reset()
522 Вызывает PreviousFrameData.Reset()
```

<a id="sym-801011"></a>

## FDisplayClusterViewport::UpdateFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 525 · function

```
bool FDisplayClusterViewport::UpdateFrameContexts(const uint32 InStereoViewIndex)
```

AST · строки 525–916

```
527 Вызывает check(IsInGameThread())
529 Объявляет — const FDisplayClusterRenderFrameSettings& InFrameSettings = Configuration->GetRenderFrameSettings();
530 Объявляет — const uint32 FrameTargetsAmount = InFrameSettings.GetViewPerViewportAmount();
531 Если (FrameTargetsAmount == 0)
533   Вызывает ResetFrameContexts()
535   Возвращает false
539 Объявляет — const FVector2D DesiredFrameMult = InFrameSettings.GetDesiredFrameMult() * InFrameSettings.RenderResolutionScale;
540 Объявляет — FIntRect DesiredFrameTargetRect = FDisplayClusterViewportHelpers::ScaleViewportRect(RenderSettings.Rect, DesiredFrameMult);
543 Если (InFrameSettings.IsPreviewRendering())
546   Записывает в DesiredFrameTargetRect значение FIntRect(FIntPoint(0, 0), DesiredFrameTargetRect.Size())
550 Объявляет — const uint32 ViewportContextAmount = RenderSettings.bForceMono ? 1 : FrameTargetsAmount;
553 Объявляет — const bool bViewportRendered = Contexts.Num() > 0 && Contexts.Num() == Resources[EDisplayClusterViewportResource::InputShaderResources].Num();
554 Если (bViewportRendered && RenderSettings.bEnable && ShouldFreezeRender())
557   Записывает в RenderSettings.bFreezeRendering значение true
560   Вызывает Resources.FreezeRendering(EDisplayClusterViewportResource::InputShaderResources)
561   Вызывает Resources.FreezeRendering(EDisplayClusterViewportResource::AdditionalTargetableResources)
562   Вызывает Resources.FreezeRendering(EDisplayClusterViewportResource::MipsShaderResources)
565   Вызывает ViewStates.Empty()
568   Перебор — for (FDisplayClusterViewport_Context& ContextIt : Contexts)
570     Записывает в ContextIt.StereoscopicPass значение FDisplayClusterViewportStereoscopicPass::EncodeStereoscopicPass(ContextIt.ContextNum, ViewportContextAmount, InFrameSettings)
571     Записывает в ContextIt.StereoViewIndex значение (int32)(InStereoViewIndex + ContextIt.ContextNum)
572     Записывает в ContextIt.bDisableRender значение true
573     Записывает в ContextIt.FrameTargetRect значение FDisplayClusterViewportHelpers::GetValidViewportRect(DesiredFrameTargetRect, GetId(), TEXT("Context Frame"))
576     Записывает в ContextIt.bCalculated значение false
577     Записывает в ContextIt.bValidData значение false
581   Вызывает Resources.ReleaseNotSharedResources()
583   Возвращает true
588 Объявляет — const uint32 CurrentFrameNumber = Configuration->GetRenderFrameSettings().GetFrameNumber();
589 Если (CurrentFrameData.FrameNumber != CurrentFrameNumber)
592   Записывает в PreviousFrameData значение CurrentFrameData
596 Вызывает CurrentFrameData.Reset()
597 Записывает в CurrentFrameData.FrameNumber значение CurrentFrameNumber
600 Вызывает Resources.ReleaseAllResources()
602 Если (RenderSettings.bEnable == false)
605   Возвращает false
608 Если (!VisibilitySettings.IsVisible())
611   Возвращает false
614 Если (PostRenderSettings.GenerateMips.IsEnabled())
617   Если (!ProjectionPolicy.IsValid() || !ProjectionPolicy->ShouldUseSourceTextureWithMips(this))
620     Вызывает PostRenderSettings.GenerateMips.Reset()
625 Объявляет — FIntRect FrameTargetRect = FDisplayClusterViewportHelpers::GetValidViewportRect(DesiredFrameTargetRect, GetId(), TEXT("Context Frame"));
628 Если (FrameTargetRect.Size().GetMin() <= 0)
630   Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateFrameContexts_FrameTargetRectHasZeroSize))
632     Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "The viewport '%ls' FrameTarget rect has zero size %dx%d: Disabled", *GetId(), FrameTargetRect.Size().X, FrameTargetRect.Size().Y)
635   Возвращает false
640 Если (Configuration->GetRenderFrameSettings().bUseExternalOverscan)
644   Объявляет — const bool bViewportCanUseExternalOverscan = !EnumHasAnyFlags(GetViewportFlags(), EDisplayClusterViewportFlags::ICVFX_ChromaKey | EDisplayClusterViewportFlags::ICVFX_LightCard | EDisplayClusterViewportFlags::ICVFX_UVLightCard);
649   Если (bViewportCanUseExternalOverscan)
651     Объявляет — float CameraOverscan = 0.f;
652     Если (Configuration->GetRenderFrameSettings().ExternalOverscanOverride.IsSet())
654       Записывает в CameraOverscan значение Configuration->GetRenderFrameSettings().ExternalOverscanOverride.GetValue()
656     Иначе
658       Объявляет — FMinimalViewInfo CameraViewInfo;
659       Если (GetCameraViewPoint(CameraViewInfo))
661         Записывает в CameraOverscan значение CameraViewInfo.GetOverscan()
667     Объявляет — const float FrustumMargin = CameraOverscan * 0.5f;
670     Вызывает RenderSettings.OverscanSettings.SetSymmetricOverscan(FrustumMargin, Configuration->GetRenderFrameSettings().bExternalOverscanOversize)
675 Объявляет — FIntPoint DesiredContextSize = GetDesiredContextSize(FrameTargetRect.Size(), InFrameSettings);
678 Объявляет — bool bUseTileRendering = false;
679 Объявляет — FIntPoint TileContextSize = DesiredContextSize;
680 Объявляет — FIntRect TileDestRect;
681 Объявляет — FVector4 TileFrustumRegion(0,1,0,1);
682 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
684   Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
688     Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> SourceViewport = ViewportManager->ImplFindViewport(RenderSettings.TileSettings.GetSourceViewportId());
689     Если (SourceViewport.IsValid())
691       Объявляет — const TArray<FDisplayClusterViewport_Context>& SourceContexts = SourceViewport->GetContexts();
692       Если (!SourceContexts.IsEmpty())
699         Объявляет — const FIntRect SrcRect = SourceContexts[0].RenderTargetRect;
702         Записывает в TileDestRect значение FDisplayClusterViewportConfigurationHelpers_Tile::GetDestRect(RenderSettings.TileSettings, SrcRect)
705         Записывает в TileContextSize значение DesiredContextSize = TileDestRect.Size()
707         Записывает в bUseTileRendering значение true
712   Если (!bUseTileRendering)
715     Возвращает false
720 Если (DesiredContextSize.GetMin() <= 0)
722   Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateFrameContexts_RenderTargetRectHasZeroSize))
724     Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "The viewport '%ls' RenderTarget rect has zero size %dx%d: Disabled", *GetId(), DesiredContextSize.X, DesiredContextSize.Y)
727   Возвращает false
731 Объявляет — FIntRect RenderTargetRect = FIntRect(FIntPoint(0, 0), DesiredContextSize);
734 Если (!RenderSettings.bDisableCustomFrustumFeature)
737   Объявляет — const FString UniqueViewportName = FString::Printf(TEXT("%s.%s"), *Configuration->GetRootActorName(), *GetId());
738   Вызывает FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings(UniqueViewportName, RenderSettings.CustomFrustumSettings, CustomFrustumRuntimeSettings, RenderTargetRect)
741 Объявляет — FIntPoint ContextSize = RenderTargetRect.Size();
743 Если (bUseTileRendering && ContextSize != TileContextSize)
745   Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateFrameContexts_TileSizeNotEqualContextSize))
747     Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "The viewport '%ls' context size [%dx%d] should be equal with tile size [%dx%d]: Disabled", *GetId(), ContextSize.X, ContextSize.Y, TileContextSize.X, TileContextSize.Y)
750   Возвращает false
754 Если (!RenderSettings.bDisableFrustumOverscanFeature)
756   Вызывает FDisplayClusterViewport_OverscanRuntimeSettings::UpdateOverscanSettings(GetId(), RenderSettings.OverscanSettings, OverscanRuntimeSettings, RenderTargetRect)
760 Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
763   Объявляет — bool bUseUVLightCardViewport = false;
765   Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
767     Объявляет — const EDisplayClusterUVLightCardType UVLightCardType = EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum) ? EDisplayClusterUVLightCardType::Over : EDisplayClusterUVLightCardType::Under;
770     Если (ViewportManager->LightCardManager->IsUVLightCardEnabled(UVLightCardType))
773       Записывает в ContextSize значение ViewportManager->LightCardManager->GetUVLightCardResourceSize(UVLightCardType)
776       Если (ContextSize.GetMin() > 1)
778         Записывает в FrameTargetRect значение RenderTargetRect = FIntRect(FIntPoint(0, 0), ContextSize)
781         Записывает в bUseUVLightCardViewport значение true
786   Если (!bUseUVLightCardViewport)
789     Возвращает false
794 Объявляет — const float CustomBufferRatio = FDisplayClusterViewportHelpers::GetValidSizeMultiplier(RenderTargetRect.Size(), GetCustomBufferRatio(InFrameSettings), 1.f);
797 Объявляет — const bool bEnableRender = IsRenderEnabled();
800 Цикл — for (uint32 ContextIt = 0; ContextIt < ViewportContextAmount; ++ContextIt)
802   Объявляет — const EStereoscopicPass StereoscopicPass = FDisplayClusterViewportStereoscopicPass::EncodeStereoscopicPass(ContextIt, ViewportContextAmount, InFrameSettings);
803   Объявляет — const int32 StereoViewIndex = (int32)(InStereoViewIndex + ContextIt);
805   Объявляет — FDisplayClusterViewport_Context Context(ContextIt, StereoscopicPass, StereoViewIndex);
807   Записывает в Context.GPUIndex значение INDEX_NONE
810   Если (InFrameSettings.CrossGPUTransfer.bEnable)
812     Записывает в Context.bOverrideCrossGPUTransfer значение true
815   Объявляет — const int32 MaxExplicitGPUIndex = GDisplayClusterMultiGPUEnable ? GNumExplicitGPUsForRendering - 1 : 0;
816   Если (MaxExplicitGPUIndex > 0 && bEnableRender)
819     Если (const FIntPoint* GPURange = InFrameSettings.GetPreviewMultiGPURendering())
821       Объявляет — int32 MinGPUIndex = FMath::Min(GPURange->X, MaxExplicitGPUIndex);
822       Объявляет — int32 MaxGPUIndex = FMath::Min(GPURange->Y, MaxExplicitGPUIndex);
824       Объявляет — static int32 PreviewGPUIndex = MinGPUIndex;
825       Если (PreviewGPUIndex > MaxGPUIndex)
827         Записывает в PreviewGPUIndex значение MinGPUIndex
830       Записывает в Context.GPUIndex значение PreviewGPUIndex++
832     Иначе
835       Объявляет — const int32 CustomMultiGPUIndex = (ContextIt > 0 && RenderSettings.StereoGPUIndex >= 0) ? RenderSettings.StereoGPUIndex : RenderSettings.GPUIndex;
836       Записывает в Context.GPUIndex значение FMath::Min(CustomMultiGPUIndex, MaxExplicitGPUIndex)
840   Записывает в Context.FrameTargetRect значение FrameTargetRect
841   Записывает в Context.RenderTargetRect значение RenderTargetRect
842   Записывает в Context.TileDestRect значение TileDestRect
843   Записывает в Context.ContextSize значение ContextSize
845   Если (OverscanRuntimeSettings.bIsEnabled)
847     Записывает в Context.OverscanInnerRenderTargetRect значение OverscanRuntimeSettings.OverscanPixels.GetInnerRect(RenderTargetRect)
849   Иначе
851     Записывает в Context.OverscanInnerRenderTargetRect значение RenderTargetRect
855   Выбор ветви — switch (RenderSettings.CaptureMode)
857     Ветка EDisplayClusterViewportCaptureMode::Chromakey
858     Ветка EDisplayClusterViewportCaptureMode::Lightcard
862       Выходит из ближайшего цикла или switch — break;
863     Ветка default
864       Записывает в Context.CustomBufferRatio значение CustomBufferRatio
867   Записывает в Context.bDisableRender значение !bEnableRender
869   Вызывает Contexts.Add(Context)
872   Объявляет — FMinimalViewInfo DummyViewInfo;
873   Вызывает SetupViewPoint(ContextIt, DummyViewInfo)
877 Если (IsResourceUsed(EDisplayClusterViewportResource::RenderTargets))
879   Вызывает Resources[EDisplayClusterViewportResource::RenderTargets].AddZeroed(FrameTargetsAmount)
882 Если (IsResourceUsed(EDisplayClusterViewportResource::InputShaderResources))
884   Вызывает Resources[EDisplayClusterViewportResource::InputShaderResources].AddZeroed(FrameTargetsAmount)
887 Если (IsResourceUsed(EDisplayClusterViewportResource::MipsShaderResources))
890   Перебор — for (FDisplayClusterViewport_Context& ContextIt : Contexts)
892     Записывает в ContextIt.NumMips значение FDisplayClusterViewportHelpers::GetMaxTextureNumMips(InFrameSettings, PostRenderSettings.GenerateMips.GetRequiredNumMips(ContextIt.ContextSize))
893     Если (ContextIt.NumMips > 1)
895       Вызывает Resources[EDisplayClusterViewportResource::MipsShaderResources].AddZeroed(FrameTargetsAmount)
896       Выходит из ближайшего цикла или switch — break;
902 Если (IsResourceUsed(EDisplayClusterViewportResource::AdditionalTargetableResources))
904   Вызывает Resources[EDisplayClusterViewportResource::AdditionalTargetableResources].AddZeroed(FrameTargetsAmount)
907 Если (InFrameSettings.IsPreviewRendering() && IsResourceUsed(EDisplayClusterViewportResource::OutputPreviewTargetableResources))
910   Вызывает Resources[EDisplayClusterViewportResource::OutputPreviewTargetableResources].AddZeroed(FrameTargetsAmount)
913 Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateFrameContexts)
915 Возвращает true
```

<a id="sym-801012"></a>

## FDisplayClusterViewport::GetOCIOConversionSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 918 · function

```
bool FDisplayClusterViewport::GetOCIOConversionSettings(FOpenColorIOColorConversionSettings & OutOCIOConversionSettings) const
```

AST · строки 918–928

```
921 Если (OpenColorIO)
923   Записывает в OutOCIOConversionSettings значение OpenColorIO->GetConversionSettings()
924   Возвращает true
927 Возвращает false
```

<a id="sym-801013"></a>

## FDisplayClusterViewport::FDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 53 · prototype

```
FDisplayClusterViewport::FDisplayClusterViewport(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const FIntPoint * InOptTilePos=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800988)

Комментарий исходника

```
Constructs a new nDisplay viewport.

@param InConfiguration      Viewport configuration object (thread-safe).
@param InViewportBaseId     The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags      Usage type of the viewport (e.g. InCamera, Chromakey, LightCard).
@param InProjectionPolicy   Projection policy assigned to the viewport
                            (defines how the scene is projected/rendered).
@param InOptTilePos         Optional parameter for tile viewport position
```

<a id="sym-801014"></a>

## FDisplayClusterViewport::~FDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 60 · prototype

```
FDisplayClusterViewport::~FDisplayClusterViewport()
```

[Разбор связанной реализации](symbols-0801.md#sym-800990)

<a id="sym-801015"></a>

## FDisplayClusterViewport::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 66 · function

```
TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewport::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает AsShared()
```

<a id="sym-801016"></a>

## FDisplayClusterViewport::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 71 · function

```
TSharedPtr<const IDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewport::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает AsShared()
```

<a id="sym-801017"></a>

## FDisplayClusterViewport::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 76 · function

```
TSharedRef<class FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewport::ToSharedRef()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает AsShared()
```

<a id="sym-801018"></a>

## FDisplayClusterViewport::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 81 · function

```
TSharedRef<const class FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewport::ToSharedRef() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает AsShared()
```

<a id="sym-801019"></a>

## FDisplayClusterViewport::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 86 · function

```
IDisplayClusterViewportConfiguration & FDisplayClusterViewport::GetConfiguration()
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает Configuration.Get()
```

<a id="sym-801020"></a>

## FDisplayClusterViewport::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 91 · function

```
const IDisplayClusterViewportConfiguration & FDisplayClusterViewport::GetConfiguration() const
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает Configuration.Get()
```

<a id="sym-801021"></a>

## FDisplayClusterViewport::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 96 · function

```
const TSharedRef<IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> FDisplayClusterViewport::GetConfigurationRef()
```

AST · строки 96–99

```
98 Возвращает Configuration
```

<a id="sym-801022"></a>

## FDisplayClusterViewport::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 100 · function

```
const TSharedRef<const IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> FDisplayClusterViewport::GetConfigurationRef() const
```

AST · строки 100–103

```
102 Возвращает Configuration
```

<a id="sym-801023"></a>

## FDisplayClusterViewport::GetViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 106 · prototype

```
IDisplayClusterViewportPreview & FDisplayClusterViewport::GetViewportPreview() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800992)

Комментарий исходника

```
Get viewport preview API
```

<a id="sym-801024"></a>

## FDisplayClusterViewport::GetViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 107 · prototype

```
TSharedRef<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewport::GetViewportProxy() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800993)

<a id="sym-801025"></a>

## FDisplayClusterViewport::GetViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 109 · function

```
EDisplayClusterViewportFlags FDisplayClusterViewport::GetViewportFlags() const
```

AST · строки 109–112

```
111 Возвращает ViewportFlags
```

<a id="sym-801026"></a>

## FDisplayClusterViewport::GetBaseId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 114 · function

```
FString FDisplayClusterViewport::GetBaseId() const
```

AST · строки 114–117

```
116 Возвращает ViewportBaseId
```

<a id="sym-801027"></a>

## FDisplayClusterViewport::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 119 · function

```
FString FDisplayClusterViewport::GetId() const
```

AST · строки 119–122

```
121 Возвращает ViewportId
```

<a id="sym-801028"></a>

## FDisplayClusterViewport::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 124 · function

```
FString FDisplayClusterViewport::GetClusterNodeId() const
```

AST · строки 124–127

```
126 Возвращает ClusterNodeId
```

<a id="sym-801029"></a>

## FDisplayClusterViewport::GetRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 129 · function

```
const FDisplayClusterViewport_RenderSettings & FDisplayClusterViewport::GetRenderSettings() const
```

Границы Ctags · строки 129–133

```
131 Вызывает check(IsInGameThread())
132 Возвращает RenderSettings
```

<a id="sym-801030"></a>

## FDisplayClusterViewport::SetRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 135 · function

```
void FDisplayClusterViewport::SetRenderSettings(const FDisplayClusterViewport_RenderSettings & InRenderSettings)
```

AST · строки 135–139

```
137 Вызывает check(IsInGameThread())
138 Записывает в RenderSettings значение InRenderSettings
```

<a id="sym-801031"></a>

## FDisplayClusterViewport::SetContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 141 · function

```
void FDisplayClusterViewport::SetContexts(TArray<FDisplayClusterViewport_Context> & InContexts)
```

AST · строки 141–146

```
143 Вызывает check(IsInGameThread())
144 Вызывает Contexts.Empty()
145 Вызывает Contexts.Append(InContexts)
```

<a id="sym-801032"></a>

## FDisplayClusterViewport::GetClippingPlanes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 148 · prototype

```
FVector2D FDisplayClusterViewport::GetClippingPlanes() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801536)

<a id="sym-801033"></a>

## FDisplayClusterViewport::GetOCIOConversionSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 151 · prototype

```
bool FDisplayClusterViewport::GetOCIOConversionSettings(FOpenColorIOColorConversionSettings & OutOCIOConversionSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801012)

Комментарий исходника

```
Provides current OCIO settings
```

<a id="sym-801034"></a>

## FDisplayClusterViewport::CalculateProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 153 · prototype

```
void FDisplayClusterViewport::CalculateProjectionMatrix(const uint32 InContextNum,float Left,float Right,float Top,float Bottom,float ZNear,float ZFar,bool bIsAnglesInput)
```

[Разбор связанной реализации](symbols-0802.md#sym-801541)

<a id="sym-801035"></a>

## FDisplayClusterViewport::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 155 · prototype

```
bool FDisplayClusterViewport::CalculateView(const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const float WorldToMeters)
```

[Разбор связанной реализации](symbols-0802.md#sym-801538)

<a id="sym-801036"></a>

## FDisplayClusterViewport::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 156 · prototype

```
bool FDisplayClusterViewport::GetProjectionMatrix(const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0802.md#sym-801540)

<a id="sym-801037"></a>

## FDisplayClusterViewport::CalculateViewData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 158 · prototype

```
bool FDisplayClusterViewport::CalculateViewData(const uint32 InContextNum,const FVector & InViewLocation,const FRotator & InViewRotation,const float WorldToMeters)
```

[Разбор связанной реализации](symbols-0802.md#sym-801539)

<a id="sym-801038"></a>

## FDisplayClusterViewport::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 160 · prototype

```
bool FDisplayClusterViewport::SetupViewPoint(const uint32 InContextNum,FMinimalViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0802.md#sym-801587)

<a id="sym-801039"></a>

## FDisplayClusterViewport::GetStereoEyeOffsetDistance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 161 · prototype

```
float FDisplayClusterViewport::GetStereoEyeOffsetDistance(const uint32 InContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801589)

<a id="sym-801040"></a>

## FDisplayClusterViewport::GetViewPointCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 162 · prototype

```
class:UDisplayClusterCameraComponent * FDisplayClusterViewport::GetViewPointCameraComponent(const EDisplayClusterRootActorType InRootActorType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801585)

<a id="sym-801041"></a>

## FDisplayClusterViewport::GetDisplayDeviceComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 163 · prototype

```
class:UDisplayClusterDisplayDeviceBaseComponent * FDisplayClusterViewport::GetDisplayDeviceComponent(const EDisplayClusterRootActorType InRootActorType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801533)

<a id="sym-801042"></a>

## FDisplayClusterViewport::GetViewPointCameraEye

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 164 · prototype

```
bool FDisplayClusterViewport::GetViewPointCameraEye(const uint32 InContextNum,FVector & OutViewLocation,FRotator & OutViewRotation,FVector & OutViewOffset)
```

[Разбор связанной реализации](symbols-0802.md#sym-801537)

<a id="sym-801043"></a>

## FDisplayClusterViewport::GetRenderSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 166 · function

```
const FDisplayClusterViewport_RenderSettingsICVFX & FDisplayClusterViewport::GetRenderSettingsICVFX() const
```

Границы Ctags · строки 166–170

```
168 Вызывает check(IsInGameThread())
169 Возвращает RenderSettingsICVFX
```

<a id="sym-801044"></a>

## FDisplayClusterViewport::GetPostRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 172 · function

```
const FDisplayClusterViewport_PostRenderSettings & FDisplayClusterViewport::GetPostRenderSettings() const
```

Границы Ctags · строки 172–176

```
174 Вызывает check(IsInGameThread())
175 Возвращает PostRenderSettings
```

<a id="sym-801045"></a>

## FDisplayClusterViewport::GetProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 178 · function

```
const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & FDisplayClusterViewport::GetProjectionPolicy() const
```

Границы Ctags · строки 178–182

```
180 Вызывает check(IsInGameThread())
181 Возвращает ProjectionPolicy
```

<a id="sym-801046"></a>

## FDisplayClusterViewport::GetContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 184 · function

```
const TArray<FDisplayClusterViewport_Context> & FDisplayClusterViewport::GetContexts() const
```

Границы Ctags · строки 184–188

```
186 Вызывает check(IsInGameThread())
187 Возвращает Contexts
```

<a id="sym-801047"></a>

## FDisplayClusterViewport::GetPrevFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 190 · function

```
const TArray<FDisplayClusterViewport_Context> & FDisplayClusterViewport::GetPrevFrameContexts() const
```

Границы Ctags · строки 190–194

```
192 Вызывает check(IsInGameThread())
193 Возвращает PreviousFrameData.Contexts
```

<a id="sym-801048"></a>

## FDisplayClusterViewport::GetFrameData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 196 · function

```
const FDisplayClusterViewportFrameData & FDisplayClusterViewport::GetFrameData() const
```

Границы Ctags · строки 196–200

```
198 Вызывает check(IsInGameThread())
199 Возвращает CurrentFrameData
```

<a id="sym-801049"></a>

## FDisplayClusterViewport::GetPrevFrameData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 202 · function

```
const FDisplayClusterViewportFrameData & FDisplayClusterViewport::GetPrevFrameData() const
```

Границы Ctags · строки 202–206

```
204 Вызывает check(IsInGameThread())
205 Возвращает PreviousFrameData
```

<a id="sym-801050"></a>

## FDisplayClusterViewport::GetOrCreateViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 208 · prototype

```
TSharedPtr<FSceneViewStateReference,ESPMode::ThreadSafe> FDisplayClusterViewport::GetOrCreateViewState(uint32 InContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801535)

<a id="sym-801051"></a>

## FDisplayClusterViewport::GetViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 210 · function

```
const IDisplayClusterViewport_CustomPostProcessSettings & FDisplayClusterViewport::GetViewport_CustomPostProcessSettings() const
```

Границы Ctags · строки 210–214

```
212 Вызывает check(IsInGameThread())
213 Возвращает CustomPostProcessSettings
```

<a id="sym-801052"></a>

## FDisplayClusterViewport::GetViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 216 · function

```
IDisplayClusterViewport_CustomPostProcessSettings & FDisplayClusterViewport::GetViewport_CustomPostProcessSettings()
```

Границы Ctags · строки 216–220

```
218 Вызывает check(IsInGameThread())
219 Возвращает CustomPostProcessSettings
```

<a id="sym-801053"></a>

## FDisplayClusterViewport::UseSameOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 222 · prototype

```
bool FDisplayClusterViewport::UseSameOCIO(const IDisplayClusterViewport * InViewportPtr) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800995)

<a id="sym-801054"></a>

## FDisplayClusterViewport::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 225 · prototype

```
void FDisplayClusterViewport::SetupSceneView(uint32 ContextNum,class UWorld * World,class FSceneViewFamily & InViewFamily,FSceneView & InView) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801006)

Комментарий исходника

```
Setup scene view for rendering specified Context
```

<a id="sym-801055"></a>

## FDisplayClusterViewport::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 231 · prototype

```
void FDisplayClusterViewport::Initialize()
```

[Разбор связанной реализации](symbols-0801.md#sym-801000)

<a id="sym-801056"></a>

## FDisplayClusterViewport::ReleaseAllResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 234 · prototype

```
void FDisplayClusterViewport::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-0802.md#sym-801001)

Комментарий исходника

```
Release all viewport resources: textures and ViewState.
```

<a id="sym-801057"></a>

## FDisplayClusterViewport::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 238 · prototype

```
bool FDisplayClusterViewport::ShouldUseFullSizeFrameTargetableResource() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801575)

Комментарий исходника

```
Get from logic request for additional targetable resource
```

<a id="sym-801058"></a>

## FDisplayClusterViewport::SetViewportBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 240 · prototype

```
void FDisplayClusterViewport::SetViewportBufferRatio(const float InBufferRatio)
```

[Разбор связанной реализации](symbols-0802.md#sym-801005)

<a id="sym-801059"></a>

## FDisplayClusterViewport::FindContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 242 · function

```
bool FDisplayClusterViewport::FindContext(const int32 ViewIndex,uint32 * OutContextNum)
```

AST · строки 242–260

```
244 Вызывает check(IsInGameThread())
246 Цикл — for (int32 ContextNum = 0; ContextNum < Contexts.Num(); ContextNum++)
248   Если (ViewIndex == Contexts[ContextNum].StereoViewIndex)
250     Если (OutContextNum != nullptr)
252       Записывает в *OutContextNum значение ContextNum
255     Возвращает true
259 Возвращает false
```

<a id="sym-801060"></a>

## FDisplayClusterViewport::GetCameraViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 263 · prototype

```
bool FDisplayClusterViewport::GetCameraViewPoint(FMinimalViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0802.md#sym-801586)

Комментарий исходника

```
Returns the raw ViewInfo from the camera, before stereo or warp-blend modification.
```

<a id="sym-801061"></a>

## FDisplayClusterViewport::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 265 · prototype

```
void FDisplayClusterViewport::OnHandleStartScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801002)

<a id="sym-801062"></a>

## FDisplayClusterViewport::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 266 · prototype

```
void FDisplayClusterViewport::OnHandleEndScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801003)

<a id="sym-801063"></a>

## FDisplayClusterViewport::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 268 · prototype

```
void FDisplayClusterViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0802.md#sym-801004)

<a id="sym-801064"></a>

## FDisplayClusterViewport::ResetRuntimeParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 271 · prototype

```
void FDisplayClusterViewport::ResetRuntimeParameters(const UDisplayClusterConfigurationViewport * InConfigurationViewport=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801563)

Комментарий исходника

```
This function MUST always be called before configuring the viewport at the beginning of each frame.
```

<a id="sym-801065"></a>

## FDisplayClusterViewport::GatherActiveExtensions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 277 · prototype

```
const TArray<FSceneViewExtensionRef> FDisplayClusterViewport::GatherActiveExtensions(const int32 ViewIndex,FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800998)

Комментарий исходника

```
Collect the view extension active for the desired context of this viewport
@param ViewIndex - view index
@param InViewport - the viewport display
```

<a id="sym-801066"></a>

## FDisplayClusterViewport::UpdateFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 285 · prototype

```
bool FDisplayClusterViewport::UpdateFrameContexts(const uint32 InStereoViewIndex)
```

[Разбор связанной реализации](symbols-0802.md#sym-801011)

Комментарий исходника

```
Initialize viewport contexts and resources for new frame

@param InStereoViewIndex - initial StereoViewIndex for this viewport

@return - true, if success
```

<a id="sym-801067"></a>

## FDisplayClusterViewport::ResetFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 288 · prototype

```
void FDisplayClusterViewport::ResetFrameContexts()
```

[Разбор связанной реализации](symbols-0802.md#sym-801010)

Комментарий исходника

```
Reset viewport contexts and resources.
```

<a id="sym-801068"></a>

## FDisplayClusterViewport::IsOpenColorIOEquals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 291 · prototype

```
bool FDisplayClusterViewport::IsOpenColorIOEquals(const FDisplayClusterViewport & InViewport) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801578)

Комментарий исходника

```
Compare OCIO with another viewport, return true if they are equal.
```

<a id="sym-801069"></a>

## FDisplayClusterViewport::GetOpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 294 · function

```
const TSharedPtr<FDisplayClusterViewport_OpenColorIO,ESPMode::ThreadSafe> & FDisplayClusterViewport::GetOpenColorIO() const
```

Границы Ctags · строки 294–298

```
296 Вызывает check(IsInGameThread())
297 Возвращает OpenColorIO
```

<a id="sym-801070"></a>

## FDisplayClusterViewport::SetOpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 301 · function

```
void FDisplayClusterViewport::SetOpenColorIO(const TSharedPtr<FDisplayClusterViewport_OpenColorIO,ESPMode::ThreadSafe> & InOpenColorIO)
```

AST · строки 301–306

```
303 Вызывает check(IsInGameThread())
305 Записывает в OpenColorIO значение InOpenColorIO
```

<a id="sym-801071"></a>

## FDisplayClusterViewport::GetViewportResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 309 · function

```
const TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & FDisplayClusterViewport::GetViewportResources(const EDisplayClusterViewportResource InResourceType) const
```

Границы Ctags · строки 309–313

```
311 Вызывает check(IsInGameThread())
312 Возвращает Resources[InResourceType]
```

<a id="sym-801072"></a>

## FDisplayClusterViewport::GetViewportResourcesImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 316 · function

```
TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & FDisplayClusterViewport::GetViewportResourcesImpl(const EDisplayClusterViewportResource InResourceType)
```

Границы Ctags · строки 316–320

```
318 Вызывает check(IsInGameThread())
319 Возвращает Resources[InResourceType]
```

<a id="sym-801073"></a>

## FDisplayClusterViewport::CreateViewportProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 323 · prototype

```
class:FDisplayClusterViewportProxyData * FDisplayClusterViewport::CreateViewportProxyData()
```

[Разбор связанной реализации](symbols-0801.md#sym-800994)

Комментарий исходника

```
Create proxy data from this viewport internals.
```

<a id="sym-801074"></a>

## FDisplayClusterViewport::GetRenderSettingsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 327 · function

```
FDisplayClusterViewport_RenderSettings & FDisplayClusterViewport::GetRenderSettingsImpl()
```

Границы Ctags · строки 327–331

```
329 Вызывает check(IsInGameThread())
330 Возвращает RenderSettings
```

<a id="sym-801075"></a>

## FDisplayClusterViewport::GetRenderSettingsICVFXImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 334 · function

```
FDisplayClusterViewport_RenderSettingsICVFX & FDisplayClusterViewport::GetRenderSettingsICVFXImpl()
```

Границы Ctags · строки 334–338

```
336 Вызывает check(IsInGameThread())
337 Возвращает RenderSettingsICVFX
```

<a id="sym-801076"></a>

## FDisplayClusterViewport::GetPostRenderSettingsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 341 · function

```
FDisplayClusterViewport_PostRenderSettings & FDisplayClusterViewport::GetPostRenderSettingsImpl()
```

Границы Ctags · строки 341–345

```
343 Вызывает check(IsInGameThread())
344 Возвращает PostRenderSettings
```

<a id="sym-801077"></a>

## FDisplayClusterViewport::GetVisibilitySettingsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 348 · function

```
FDisplayClusterViewport_VisibilitySettings & FDisplayClusterViewport::GetVisibilitySettingsImpl()
```

Границы Ctags · строки 348–352

```
350 Вызывает check(IsInGameThread())
351 Возвращает VisibilitySettings
```

<a id="sym-801078"></a>

## FDisplayClusterViewport::GetCameraMotionBlurImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 355 · function

```
FImplDisplayClusterViewport_CameraMotionBlur & FDisplayClusterViewport::GetCameraMotionBlurImpl()
```

Границы Ctags · строки 355–359

```
357 Вызывает check(IsInGameThread())
358 Возвращает CameraMotionBlur
```

<a id="sym-801079"></a>

## FDisplayClusterViewport::GetCameraDepthOfFieldImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 362 · function

```
FDisplayClusterViewport_CameraDepthOfField & FDisplayClusterViewport::GetCameraDepthOfFieldImpl()
```

Границы Ctags · строки 362–366

```
364 Вызывает check(IsInGameThread())
365 Возвращает CameraDepthOfField
```

<a id="sym-801080"></a>

## FDisplayClusterViewport::GetCustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 369 · function

```
FDisplayClusterViewport_CustomPostProcessSettings & FDisplayClusterViewport::GetCustomPostProcessSettings()
```

Границы Ctags · строки 369–373

```
371 Вызывает check(IsInGameThread())
372 Возвращает CustomPostProcessSettings
```

<a id="sym-801081"></a>

## FDisplayClusterViewport::IsInternalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 379 · prototype

```
bool FDisplayClusterViewport::IsInternalViewport() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801564)

Комментарий исходника

```
Some viewports are used as internal and skip some logic steps.
These viewports are handled separately from regular viewports.
Context: icvfx, tile
```

<a id="sym-801082"></a>

## FDisplayClusterViewport::IsOuterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 383 · prototype

```
bool FDisplayClusterViewport::IsOuterViewport() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801565)

Комментарий исходника

```
Return true if this Outer viewport.
```

<a id="sym-801083"></a>

## FDisplayClusterViewport::IsExternalRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 389 · prototype

```
bool FDisplayClusterViewport::IsExternalRendering() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801566)

Комментарий исходника

```
Returns true if the RTT of this viewport is changed externally.
This means that this viewport will not be rendered.
This function is used as the basis for many others. Be careful when making changes to it.
```

<a id="sym-801084"></a>

## FDisplayClusterViewport::IsRenderEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 392 · prototype

```
bool FDisplayClusterViewport::IsRenderEnabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801568)

Комментарий исходника

```
Returns true if this viewport should be rendered.
```

<a id="sym-801085"></a>

## FDisplayClusterViewport::IsRenderEnabledByMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 395 · prototype

```
bool FDisplayClusterViewport::IsRenderEnabledByMedia() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801569)

Комментарий исходника

```
Returns true if the rendering of this viewport is allowed by external media objects.
```

<a id="sym-801086"></a>

## FDisplayClusterViewport::ShouldDisableViewportResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 402 · prototype

```
bool FDisplayClusterViewport::ShouldDisableViewportResources() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801567)

Комментарий исходника

```
Returns true if this viewport should not allocate resources.

Note: This function also disables rendering, since rendering requires resources.
```

<a id="sym-801087"></a>

## FDisplayClusterViewport::IsUsedByMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 405 · prototype

```
bool FDisplayClusterViewport::IsUsedByMedia() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801570)

Комментарий исходника

```
Returns true if this viewport used by external media objects.
```

<a id="sym-801088"></a>

## FDisplayClusterViewport::CanSplitIntoTiles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 408 · prototype

```
bool FDisplayClusterViewport::CanSplitIntoTiles() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801572)

Комментарий исходника

```
Returns true if this viewport is to be used as a tile source.
```

<a id="sym-801089"></a>

## FDisplayClusterViewport::ShouldUseLumenPerView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 411 · prototype

```
bool FDisplayClusterViewport::ShouldUseLumenPerView() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801580)

Комментарий исходника

```
Returns true if per-view Lumen scene is enabled.
```

<a id="sym-801090"></a>

## FDisplayClusterViewport::ShouldFreezeRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 414 · prototype

```
bool FDisplayClusterViewport::ShouldFreezeRender() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801576)

Комментарий исходника

```
Return true if this viewport should freeze render.
```

<a id="sym-801091"></a>

## FDisplayClusterViewport::ShouldUseViewStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 417 · prototype

```
bool FDisplayClusterViewport::ShouldUseViewStates() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801577)

Комментарий исходника

```
Return true if ViewState should be used by this viewport.
```

<a id="sym-801092"></a>

## FDisplayClusterViewport::ShouldApplyMaxTextureConstraints

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 422 · prototype

```
bool FDisplayClusterViewport::ShouldApplyMaxTextureConstraints() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801571)

Комментарий исходника

```
Returns true if textures in this viewport with an area larger than the MaxTextureArea limit
 must be reduced to stay within that limit with the same aspect ratio.
```

<a id="sym-801093"></a>

## FDisplayClusterViewport::IsResourceUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 425 · prototype

```
bool FDisplayClusterViewport::IsResourceUsed(const EDisplayClusterViewportResource InResourceType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801574)

Комментарий исходника

```
Returns true if this viewport should use this type of resource.
```

<a id="sym-801094"></a>

## FDisplayClusterViewport::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 428 · prototype

```
void FDisplayClusterViewport::BeginNewFrame(const FIntPoint & InRenderFrameSize)
```

[Разбор связанной реализации](symbols-0801.md#sym-800996)

Комментарий исходника

```
Start a new frame with the specified size. The associated objects and geometries will be updated accordingly.
```

<a id="sym-801095"></a>

## FDisplayClusterViewport::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 431 · prototype

```
void FDisplayClusterViewport::FinalizeNewFrame()
```

[Разбор связанной реализации](symbols-0801.md#sym-800997)

Комментарий исходника

```
Finalize new frame .
```

<a id="sym-801096"></a>

## FDisplayClusterViewport::ReleaseProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 434 · function

```
void FDisplayClusterViewport::ReleaseProjectionPolicy()
```

AST · строки 434–438

```
436 Вызывает ProjectionPolicy.Reset()
437 Вызывает UninitializedProjectionPolicy.Reset()
```

<a id="sym-801097"></a>

## FDisplayClusterViewport::UpdateConfiguration_ProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 441 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_ProjectionPolicy(const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801508)

Комментарий исходника

```
Update projection policy from configuration.
```

<a id="sym-801098"></a>

## FDisplayClusterViewport::UpdateConfiguration_OverlayRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 444 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_OverlayRenderSettings(const struct FDisplayClusterConfigurationICVFX_OverlayAdvancedRenderSettings & InOverlaySettings)
```

[Разбор связанной реализации](symbols-0802.md#sym-801509)

Комментарий исходника

```
setup overlay configuration for this viewport.
```

<a id="sym-801099"></a>

## FDisplayClusterViewport::UpdateConfiguration_Overscan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 447 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_Overscan(const struct FDisplayClusterViewport_OverscanSettings & InOverscanSettings)
```

[Разбор связанной реализации](symbols-0802.md#sym-801510)

Комментарий исходника

```
setup overscan configuration for this viewport.
```

<a id="sym-801100"></a>

## FDisplayClusterViewport::UpdateConfiguration_CameraMotionBlur

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 450 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_CameraMotionBlur(const struct FDisplayClusterViewport_CameraMotionBlur & InCameraMotionBlur)
```

[Разбор связанной реализации](symbols-0802.md#sym-801511)

Комментарий исходника

```
setup CameraMotionBlur configuration for this viewport.
```

<a id="sym-801101"></a>

## FDisplayClusterViewport::UpdateConfiguration_CameraDepthOfField

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 453 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_CameraDepthOfField(const class FDisplayClusterViewport_CameraDepthOfField & InCameraDepthOfField)
```

[Разбор связанной реализации](symbols-0802.md#sym-801512)

Комментарий исходника

```
setup camera depth of field configuration for this viewport.
```

<a id="sym-801102"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderGenerateMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 456 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderGenerateMips(const struct FDisplayClusterConfigurationPostRender_GenerateMips & InGenerateMips)
```

[Разбор связанной реализации](symbols-0802.md#sym-801515)

Комментарий исходника

```
setup PostRender mips configuration for this viewport.
```

<a id="sym-801103"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderOverride

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 459 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderOverride(const struct FDisplayClusterConfigurationPostRender_Override & InOverride)
```

[Разбор связанной реализации](symbols-0802.md#sym-801513)

Комментарий исходника

```
setup PostRender override configuration for this viewport.
```

<a id="sym-801104"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderBlur

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 462 · prototype

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderBlur(const struct FDisplayClusterConfigurationPostRender_BlurPostprocess & InBlurPostprocess)
```

[Разбор связанной реализации](symbols-0802.md#sym-801514)

Комментарий исходника

```
setup PostRender blur configuration for this viewport.
```

<a id="sym-801105"></a>

## FDisplayClusterViewport::UpdateConfiguration_ViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 465 · prototype

```
bool FDisplayClusterViewport::UpdateConfiguration_ViewportRemap(const struct FDisplayClusterConfigurationViewport_Remap & InRemapConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801516)

Комментарий исходника

```
setup viewport remap configuration for this viewport.
```

<a id="sym-801106"></a>

## FDisplayClusterViewport::GetViewportConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 468 · prototype

```
const UDisplayClusterConfigurationViewport * FDisplayClusterViewport::GetViewportConfigurationData() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801506)

Комментарий исходника

```
Returns viewport configuration data.
```

<a id="sym-801107"></a>

## FDisplayClusterViewport::SetViewportConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 471 · prototype

```
void FDisplayClusterViewport::SetViewportConfigurationData(const UDisplayClusterConfigurationViewport * InConfigurationData)
```

[Разбор связанной реализации](symbols-0802.md#sym-801507)

Комментарий исходника

```
Sets viewport configuration data.
```

<a id="sym-801108"></a>

## FDisplayClusterViewport::CleanupViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 474 · prototype

```
void FDisplayClusterViewport::CleanupViewState()
```

[Разбор связанной реализации](symbols-0802.md#sym-801534)

Комментарий исходника

```
Cleanup view states.
```

<a id="sym-801109"></a>

## FDisplayClusterViewport::CanShowLogMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 477 · function

```
bool FDisplayClusterViewport::CanShowLogMsgOnce(const EDisplayClusterViewportShowLogMsgOnce & InLogState) const
```

AST · строки 477–487

```
479 Если (!EnumHasAnyFlags(ShowLogMsgOnceFlags, InLogState))
481   Вызывает EnumAddFlags(ShowLogMsgOnceFlags, InLogState)
483   Возвращает true
486 Возвращает false
```

<a id="sym-801110"></a>

## FDisplayClusterViewport::ResetShowLogMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 490 · function

```
void FDisplayClusterViewport::ResetShowLogMsgOnce(const EDisplayClusterViewportShowLogMsgOnce & InLogState) const
```

Передаёт управление EnumRemoveFlags с аргументами ShowLogMsgOnceFlags, InLogState. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает EnumRemoveFlags(ShowLogMsgOnceFlags, InLogState)
```

<a id="sym-801111"></a>

## FDisplayClusterViewport::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 498 · prototype

```
uint8 FDisplayClusterViewport::GetPriority() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801579)

Комментарий исходника

```
Viewports should be processed in the appropriate order.
Viewports with lower priority values will be processed earlier.
```

<a id="sym-801112"></a>

## FDisplayClusterViewport::GetClusterRenderTargetRatioMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 501 · prototype

```
float FDisplayClusterViewport::GetClusterRenderTargetRatioMult(const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801007)

<a id="sym-801113"></a>

## FDisplayClusterViewport::GetDesiredContextSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 502 · prototype

```
FIntPoint FDisplayClusterViewport::GetDesiredContextSize(const FIntPoint & InSize,const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801008)

<a id="sym-801114"></a>

## FDisplayClusterViewport::GetCustomBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 503 · prototype

```
float FDisplayClusterViewport::GetCustomBufferRatio(const FDisplayClusterRenderFrameSettings & InFrameSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801009)

<a id="sym-801115"></a>

## FDisplayClusterViewport::IsResourceUsedImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 508 · prototype

```
bool FDisplayClusterViewport::IsResourceUsedImpl(const EDisplayClusterViewportResource InResourceType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801573)

Комментарий исходника

```
Returns true if this viewport should use this type of resource.
This is function can be used only by the IsResourceUsed();
```

<a id="sym-801116"></a>

## FDisplayClusterViewport::ImplGatherActiveExtensions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 515 · prototype

```
void FDisplayClusterViewport::ImplGatherActiveExtensions(const int32 ViewIndex,FViewport * InViewport,TArray<FSceneViewExtensionRef> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800999)

Комментарий исходника

```
Collect the view extension active for the desired context of this viewport
@param ViewIndex     - view index
@param InViewport    - the viewport display
@param OutExtensions - (out) Extension that can be used by this viewport context
```

<a id="sym-801117"></a>

## FDisplayClusterViewport::PreCalculateViewData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.h, строка 526 · prototype

```
bool FDisplayClusterViewport::PreCalculateViewData(const uint32 InContextNum,const FVector & InViewLocation,const FRotator & InViewRotation,const float WorldToMeters)
```

[Разбор связанной реализации](symbols-0802.md#sym-801588)

Комментарий исходника

```
Initialize View data

@param InContextNum      - (in) viewport eye context index
@param InOutViewLocation - (in) View location
@param InOutViewRotation - (in) View rotator
@param WorldToMeters     - UE world scale

@return true on success
```

<a id="sym-801118"></a>

## FDisplayClusterFrameStatsShader::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 39 · prototype

```
FDisplayClusterFrameStatsShader::DECLARE_GLOBAL_SHADER(FDisplayClusterFrameStatsShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-801119"></a>

## FDisplayClusterFrameStatsShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 40 · prototype

```
FDisplayClusterFrameStatsShader::SHADER_USE_PARAMETER_STRUCT(FDisplayClusterFrameStatsShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-801120"></a>

## FDisplayClusterFrameStatsOutputShader::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 59 · prototype

```
FDisplayClusterFrameStatsOutputShader::DECLARE_GLOBAL_SHADER(FDisplayClusterFrameStatsOutputShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-801121"></a>

## FDisplayClusterFrameStatsOutputShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 60 · prototype

```
FDisplayClusterFrameStatsOutputShader::SHADER_USE_PARAMETER_STRUCT(FDisplayClusterFrameStatsOutputShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-801122"></a>

## UE::DisplayClusterViewExtension::GetMiniFontTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 69 · function

```
FRHITexture * UE::DisplayClusterViewExtension::GetMiniFontTexture()
```

AST · строки 69–72

```
71 Возвращает GSystemTextures.AsciiTexture ? GSystemTextures.AsciiTexture->GetRHI() : GSystemTextures.WhiteDummy->GetRHI()
```

<a id="sym-801123"></a>

## FDisplayClusterViewportFrameStatsViewExtension::FDisplayClusterViewportFrameStatsViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 79 · function

```
FDisplayClusterViewportFrameStatsViewExtension::FDisplayClusterViewportFrameStatsViewExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 79–82

```
80 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , Configuration(InConfiguration)
82 Пустое тело функции.
```

<a id="sym-801124"></a>

## FDisplayClusterViewportFrameStatsViewExtension::SubscribeToPostProcessingPass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 84 · function

```
void FDisplayClusterViewportFrameStatsViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 84–90

```
86 Если (IsActive() && PassId == EPostProcessingPass::Tonemap)
88   Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FDisplayClusterViewportFrameStatsViewExtension::PostProcessPassAfterTonemap_RenderThread))
```

<a id="sym-801125"></a>

## FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 92 · function

```
void FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 92–109

```
94 Если (IsActive())
96   Объявляет — const FTimecode GameThreadTimecode = FApp::GetTimecode();
99   Вызывает ENQUEUE_RENDER_COMMAND(DCFrameTimeCode)( [CurrentTimecode = GameThreadTimecode, WeakThis = AsWeak()](FRHICommandListImmediate& RHICmdList) { const TSharedPtr<FDisplayClusterViewportFrameStatsViewExtension> DCSVE = StaticCastSharedPtr<FDisplayClusterViewportFrameStatsViewExtension>(WeakThis.Pin()); if (DCSVE.IsValid()) { DCSVE->EncodedTimecode_RenderThread = (static_cast<uint8>(CurrentTimecode.Hours) << 24u) | (static_cast<uint8>(CurrentTimecode.Minutes) << 16u) | (static_cast<uint8>(CurrentTimecode.Seconds) << 8u) | static_cast<uint8>(CurrentTimecode.Frames); } })
```

<a id="sym-801126"></a>

## FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily::__anon114c58860102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 101 · function

```
FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily::__anon114c58860102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 101–107

```
100 Захват лямбды — [CurrentTimecode = GameThreadTimecode, WeakThis = AsWeak()]
102 Объявляет — const TSharedPtr<FDisplayClusterViewportFrameStatsViewExtension> DCSVE = StaticCastSharedPtr<FDisplayClusterViewportFrameStatsViewExtension>(WeakThis.Pin());
103 Если (DCSVE.IsValid())
105   Записывает в DCSVE->EncodedTimecode_RenderThread значение (static_cast<uint8>(CurrentTimecode.Hours) << 24u) | (static_cast<uint8>(CurrentTimecode.Minutes) << 16u) | (static_cast<uint8>(CurrentTimecode.Seconds) << 8u) | static_cast<uint8>(CurrentTimecode.Frames)
```

<a id="sym-801127"></a>

## FDisplayClusterViewportFrameStatsViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 111 · function

```
FScreenPassTexture FDisplayClusterViewportFrameStatsViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

AST · строки 111–170

```
113 Объявляет — const FScreenPassTexture& SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, Inputs.GetInput(EPostProcessMaterialInput::SceneColor));
114 Вызывает check(SceneColor.IsValid())
116 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
117 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap);
119 Объявляет — FRDGTextureDesc TextureFrameStatsDesc = FRDGTextureDesc::Create2D(FIntPoint(128, 64), PF_R8G8B8A8, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
120 Объявляет — FRDGTexture* TextureFrameStats = GraphBuilder.CreateTexture(TextureFrameStatsDesc, TEXT("DisplayCluster.FrameStatsRT"));
124 Если (VertexShader.IsValid())
128   Объявляет — const FScreenPassTextureViewport Viewport(TextureFrameStats);
129   Объявляет — FRenderTargetBinding FrameStatsRenderTargetBinding(TextureFrameStats, ERenderTargetLoadAction::EClear);
131   Объявляет — TShaderMapRef<FDisplayClusterFrameStatsShader> FrameStatsPixelShader(ShaderMap);
132   Объявляет — FDisplayClusterFrameStatsShaderParameters* Parameters = GraphBuilder.AllocParameters<FDisplayClusterFrameStatsShaderParameters>();
133   Записывает в Parameters->MiniFontTexture значение UE::DisplayClusterViewExtension::GetMiniFontTexture()
134   Записывает в Parameters->RenderTargets[0] значение FrameStatsRenderTargetBinding
135   Записывает в Parameters->FrameCount значение View.Family->FrameCounter
136   Записывает в Parameters->Timecode значение EncodedTimecode_RenderThread
138   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("DisplayClusterViewportFrameStatsPass"), View, Viewport, Viewport, VertexShader, FrameStatsPixelShader, Parameters)
141 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
142 Если (!Output.IsValid())
144   Записывает в Output значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, SceneColor, View.GetOverwriteLoadAction(), TEXT("DisplayCluster.FrameStatsOutput"))
147 Объявляет — TShaderMapRef<FDisplayClusterFrameStatsOutputShader> OutputPixelShader(ShaderMap);
148 Если (!VertexShader.IsValid() || !OutputPixelShader.IsValid())
151   Возвращает Output
156 Объявляет — const FScreenPassTextureViewport InputViewport(SceneColor);
157 Объявляет — const FScreenPassTextureViewport OutputViewport(Output);
159 Объявляет — FDisplayClusterFrameStatsOutputShaderParameters* Parameters = GraphBuilder.AllocParameters<FDisplayClusterFrameStatsOutputShaderParameters>();
160 Записывает в Parameters->InputTexture значение SceneColor.Texture
161 Записывает в Parameters->InputTextureSampler значение TStaticSamplerState<>::GetRHI()
162 Записывает в Parameters->FrameStatsTexture значение TextureFrameStats
163 Записывает в Parameters->FrameStatsTextureSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap>::GetRHI()
164 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
166 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("DisplayClusterViewportFrameStatsOutputPass"), View, OutputViewport, InputViewport, VertexShader, OutputPixelShader, Parameters)
169 Возвращает Output
```

<a id="sym-801128"></a>

## FDisplayClusterViewportFrameStatsViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 172 · function

```
bool FDisplayClusterViewportFrameStatsViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 172–189

```
174 Если (IsActive())
176   Объявляет — static const FDisplayClusterSceneViewExtensionContext DCViewExtensionContext;
177   Если (Context.IsA(MoveTempIfPossible(DCViewExtensionContext)))
179     Объявляет — const FDisplayClusterSceneViewExtensionContext& DisplayContext = static_cast<const FDisplayClusterSceneViewExtensionContext&>(Context);
180     Если (DisplayContext.IsSameDisplayClusterViewportConfiguration(Configuration))
183       Возвращает true
188 Возвращает false
```

<a id="sym-801129"></a>

## FDisplayClusterViewportFrameStatsViewExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.cpp, строка 191 · function

```
bool FDisplayClusterViewportFrameStatsViewExtension::IsActive() const
```

AST · строки 191–195

```
194 Возвращает Configuration->Proxy->GetViewportManagerProxyImpl() != nullptr && GDisplayClusterShowFrameStats > 0
```

<a id="sym-801130"></a>

## FDisplayClusterViewportFrameStatsViewExtension::FDisplayClusterViewportFrameStatsViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 15 · prototype

```
FDisplayClusterViewportFrameStatsViewExtension::FDisplayClusterViewportFrameStatsViewExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801123)

<a id="sym-801131"></a>

## FDisplayClusterViewportFrameStatsViewExtension::~FDisplayClusterViewportFrameStatsViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 16 · prototype

```
FDisplayClusterViewportFrameStatsViewExtension::~FDisplayClusterViewportFrameStatsViewExtension()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801132"></a>

## FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 20 · prototype

```
void FDisplayClusterViewportFrameStatsViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0802.md#sym-801125)

Комментарий исходника

```
~ Begin ISceneViewExtension interface
```

<a id="sym-801133"></a>

## FDisplayClusterViewportFrameStatsViewExtension::SubscribeToPostProcessingPass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 22 · prototype

```
void FDisplayClusterViewportFrameStatsViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0802.md#sym-801124)

<a id="sym-801134"></a>

## FDisplayClusterViewportFrameStatsViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 23 · prototype

```
FScreenPassTexture FDisplayClusterViewportFrameStatsViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

[Разбор связанной реализации](symbols-0802.md#sym-801127)

<a id="sym-801135"></a>

## FDisplayClusterViewportFrameStatsViewExtension::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 25 · function

```
int32 FDisplayClusterViewportFrameStatsViewExtension::GetPriority() const
```

AST · строки 25–25

```
25 Возвращает DISPLAYCLUSTER_SCENE_DEBUG_VIEW_EXTENSION_PRIORITY
```

<a id="sym-801136"></a>

## FDisplayClusterViewportFrameStatsViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 28 · prototype

```
bool FDisplayClusterViewportFrameStatsViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801128)

<a id="sym-801137"></a>

## FDisplayClusterViewportFrameStatsViewExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportFrameStatsViewExtension.h, строка 36 · prototype

```
bool FDisplayClusterViewportFrameStatsViewExtension::IsActive() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801129)

Комментарий исходника

```
True, if VE can be used at the moment.
```

<a id="sym-801138"></a>

## UE::DisplayCluster::ViewportHelpers::ImplGetRenderTargetFormatFromInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 41 · function

```
ETextureRenderTargetFormat UE::DisplayCluster::ViewportHelpers::ImplGetRenderTargetFormatFromInt(const int32 InDefaultPreviewPixelFormat)
```

AST · строки 41–47

```
43 Объявляет — const int32 ValidIndex = FMath::Clamp(InDefaultPreviewPixelFormat, 0, 2);
44 Объявляет — static const ETextureRenderTargetFormat SPixelFormat[] = { RTF_RGBA8, RTF_RGBA16f, RTF_RGB10A2 };
46 Возвращает SPixelFormat[ValidIndex]
```

<a id="sym-801139"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureNumMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 53 · function

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureNumMips(const FDisplayClusterRenderFrameSettings & InRenderFrameSettings,const int32 InNumMips)
```

AST · строки 53–66

```
55 Объявляет — int32 NumMips = InNumMips;
57 Если (GDisplayClusterPreviewDefaultPixelFormat != 0 && InRenderFrameSettings.IsPreviewRendering())
62   Записывает в NumMips значение 0
65 Возвращает NumMips
```

<a id="sym-801140"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureArea

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 68 · function

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureArea()
```

AST · строки 68–83

```
70 Если (GDisplayClusterMaxTextureAreaRoot > 0)
73   Объявляет — const int32 MaxTextureAreaRoot = FMath::Clamp( GDisplayClusterMaxTextureAreaRoot, GetMinTextureDimension(), GetMaxTextureDimension());
79   Возвращает MaxTextureAreaRoot * MaxTextureAreaRoot
82 Возвращает -1
```

<a id="sym-801141"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureDimension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 85 · function

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureDimension()
```

AST · строки 85–90

```
87 Объявляет — static int32 NativeMaxTextureDimension = 1 << (GMaxTextureMipCount - 1);
89 Возвращает NativeMaxTextureDimension
```

<a id="sym-801142"></a>

## FDisplayClusterViewportHelpers::GetMinTextureDimension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 92 · function

```
int32 FDisplayClusterViewportHelpers::GetMinTextureDimension()
```

AST · строки 92–95

```
94 Возвращает 1
```

<a id="sym-801143"></a>

## FDisplayClusterViewportHelpers::GetValidViewportRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 97 · function

```
FIntRect FDisplayClusterViewportHelpers::GetValidViewportRect(const FIntRect & InRect,const FString & InViewportId,const TCHAR * InResourceName)
```

AST · строки 97–160

```
100 Объявляет — const int32 MaxTextureSize = FDisplayClusterViewportHelpers::GetMaxTextureDimension();
101 Объявляет — const int32 MinTextureSize = FDisplayClusterViewportHelpers::GetMinTextureDimension();
103 Объявляет — int32 Width = FMath::Max(MinTextureSize, InRect.Width());
104 Объявляет — int32 Height = FMath::Max(MinTextureSize, InRect.Height());
106 Объявляет — FIntRect OutRect(InRect.Min, InRect.Min + FIntPoint(Width, Height));
110 Объявляет — const int32 RectMaxSize = OutRect.Max.GetMax();
111 Объявляет — const float RectScale = (RectMaxSize > MaxTextureSize) ? float(MaxTextureSize) / RectMaxSize : 1.f;
115 Записывает в OutRect.Min.X значение FMath::Min(OutRect.Min.X, MaxTextureSize)
116 Записывает в OutRect.Min.Y значение FMath::Min(OutRect.Min.Y, MaxTextureSize)
118 Объявляет — const FIntPoint ScaledRectMax = FDisplayClusterViewportHelpers::ScaleTextureSize(OutRect.Max, RectScale);
120 Записывает в OutRect.Max.X значение FMath::Clamp(ScaledRectMax.X, OutRect.Min.X, MaxTextureSize)
121 Записывает в OutRect.Max.Y значение FMath::Clamp(ScaledRectMax.Y, OutRect.Min.Y, MaxTextureSize)
125 Объявляет — static TMap<FString, bool> CachedLogMessages;
126 Объявляет — const FString UniqueLogMessageId = FString::Printf(TEXT("%s.%s"), *InViewportId, (InResourceName == nullptr) ? TEXT("none") : InResourceName);
127 Объявляет — bool* const LogMessageStatePtr = CachedLogMessages.Find(UniqueLogMessageId);
129 Если (InRect != OutRect)
131   Если (LogMessageStatePtr == nullptr || *LogMessageStatePtr == false)
133     Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "The '%ls' %ls has been clamped %dx%d->%dx%d (max texture dimensions is %d)", *InViewportId, (InResourceName == nullptr) ? TEXT("none") : InResourceName, InRect.Width(), InRect.Height(), OutRect.Width(), OutRect.Height(), MaxTextureSize)
142     Если (LogMessageStatePtr)
144       Записывает в *LogMessageStatePtr значение true
146     Иначе
148       Вызывает CachedLogMessages.Emplace(UniqueLogMessageId, true)
152 Иначе
152   Если (LogMessageStatePtr)
155     Записывает в *LogMessageStatePtr значение false
159 Возвращает OutRect
```

<a id="sym-801144"></a>

## FDisplayClusterViewportHelpers::IsValidTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 162 · function

```
bool FDisplayClusterViewportHelpers::IsValidTextureSize(const FIntPoint & InSize)
```

AST · строки 162–165

```
164 Возвращает InSize.GetMin() >= GetMinTextureDimension() && InSize.GetMax() <= GetMaxTextureDimension()
```

<a id="sym-801145"></a>

## FDisplayClusterViewportHelpers::ScaleTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 167 · function

```
FIntPoint FDisplayClusterViewportHelpers::ScaleTextureSize(const FIntPoint & InSize,float InMult)
```

AST · строки 167–173

```
170 Возвращает FIntPoint( FMath::Max(1, FMath::FloorToInt(InSize.X * InMult)), FMath::Max(1, FMath::FloorToInt(InSize.Y * InMult)))
```

<a id="sym-801146"></a>

## FDisplayClusterViewportHelpers::ScaleViewportRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 175 · function

```
FIntRect FDisplayClusterViewportHelpers::ScaleViewportRect(const FIntRect & InRect,const FVector2D & InPerAxisMult)
```

AST · строки 175–189

```
177 Объявляет — FIntRect OutRect( FIntPoint(FMath::FloorToInt(InRect.Min.X * InPerAxisMult.X), FMath::FloorToInt(InRect.Min.Y * InPerAxisMult.Y)), FIntPoint(FMath::FloorToInt(InRect.Max.X * InPerAxisMult.X), FMath::FloorToInt(InRect.Max.Y * InPerAxisMult.Y)) );
185 Записывает в OutRect.Max.X значение FMath::Max(OutRect.Max.X, OutRect.Min.X + 1)
186 Записывает в OutRect.Max.Y значение FMath::Max(OutRect.Max.Y, OutRect.Min.Y + 1)
188 Возвращает OutRect
```

<a id="sym-801147"></a>

## FDisplayClusterViewportHelpers::GetValidSizeMultiplier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 191 · function

```
float FDisplayClusterViewportHelpers::GetValidSizeMultiplier(const FIntPoint & InSize,const float InSizeMult,const float InBaseSizeMult)
```

AST · строки 191–228

```
194 Если (InSizeMult > 1.f)
196   Объявляет — const FIntPoint ScaledSize = ScaleTextureSize(InSize, FMath::Max(InSizeMult * InBaseSizeMult, 0.f));
197   Если (FDisplayClusterViewportHelpers::IsValidTextureSize(ScaledSize) == false)
200     Объявляет — const float BaseMult = FMath::Max(InBaseSizeMult, 0.f);
201     Объявляет — const FIntPoint MinScaledSize = ScaleTextureSize(InSize, BaseMult);
203     Если (FDisplayClusterViewportHelpers::IsValidTextureSize(MinScaledSize) == false)
206       Возвращает 1.f
208     Иначе
210       Объявляет — const int32 MinDimension = MinScaledSize.GetMax();
211       Объявляет — const int32 MaxDimension = GetMaxTextureDimension();
214       Объявляет — const float OutMult = float(double(MaxDimension) / double(MinDimension));
216       Ветка препроцессора — #if UE_BUILD_DEBUG
218         Объявляет — const FIntPoint FinalSize = ScaleTextureSize(InSize, FMath::Max(OutMult * InBaseSizeMult, 0.f));
219         Вызывает check(FDisplayClusterViewportHelpers::IsValidTextureSize(FinalSize))
222       Возвращает OutMult
227 Возвращает InSizeMult
```

<a id="sym-801148"></a>

## FDisplayClusterViewportHelpers::GetPreviewDefaultPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 230 · function

```
EPixelFormat FDisplayClusterViewportHelpers::GetPreviewDefaultPixelFormat()
```

AST · строки 230–237

```
232 Объявляет — using namespace UE::DisplayCluster::ViewportHelpers;
234 Объявляет — const ETextureRenderTargetFormat RenderTargetFormat = ImplGetRenderTargetFormatFromInt(GDisplayClusterPreviewDefaultPixelFormat);
236 Возвращает GetPixelFormatFromRenderTargetFormat(RenderTargetFormat)
```

<a id="sym-801149"></a>

## FDisplayClusterViewportHelpers::GetDefaultPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 239 · function

```
EPixelFormat FDisplayClusterViewportHelpers::GetDefaultPixelFormat()
```

AST · строки 239–242

```
241 Возвращает EPixelFormat::PF_FloatRGBA
```

<a id="sym-801150"></a>

## FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.cpp, строка 244 · function

```
bool FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve(const FIntPoint & InputResourceSize,const FIntPoint & OutputResourceSize,FIntRect & InOutSourceRect,FIntRect & InOutDestRect)
```

AST · строки 244–299

```
250 Объявляет — FIntRect SrcRect(InOutSourceRect);
251 Объявляет — FIntRect DestRect(InOutDestRect);
255 Записывает в SrcRect.Min.X значение FMath::Clamp(SrcRect.Min.X, 0, InputResourceSize.X)
256 Записывает в SrcRect.Min.Y значение FMath::Clamp(SrcRect.Min.Y, 0, InputResourceSize.Y)
257 Записывает в SrcRect.Max.X значение FMath::Clamp(SrcRect.Max.X, 0, InputResourceSize.X)
258 Записывает в SrcRect.Max.Y значение FMath::Clamp(SrcRect.Max.Y, 0, InputResourceSize.Y)
260 Записывает в DestRect.Min.X значение FMath::Clamp(DestRect.Min.X, 0, OutputResourceSize.X)
261 Записывает в DestRect.Min.Y значение FMath::Clamp(DestRect.Min.Y, 0, OutputResourceSize.Y)
262 Записывает в DestRect.Max.X значение FMath::Clamp(DestRect.Max.X, 0, OutputResourceSize.X)
263 Записывает в DestRect.Max.Y значение FMath::Clamp(DestRect.Max.Y, 0, OutputResourceSize.Y)
267 Обновляет DestRect.Min операцией += с FIntPoint( FMath::Max(0, -InOutSourceRect.Min.X), FMath::Max(0, -InOutSourceRect.Min.Y))
272 Обновляет SrcRect.Min операцией += с FIntPoint( FMath::Max(0, -InOutDestRect.Min.X), FMath::Max(0, -InOutDestRect.Min.Y))
278 Если (SrcRect.Size().GetMin() <= 0 || DestRect.Size().GetMin() <= 0)
281   Возвращает false
285 Если (SrcRect.Width() > DestRect.Width())
287   Записывает в SrcRect.Max.X значение SrcRect.Min.X + DestRect.Width()
289 Если (SrcRect.Height() > DestRect.Height())
291   Записывает в SrcRect.Max.Y значение SrcRect.Min.Y + DestRect.Height()
295 Записывает в InOutSourceRect значение SrcRect
296 Записывает в InOutDestRect значение DestRect
298 Возвращает true
```

<a id="sym-801151"></a>

## FDisplayClusterViewportHelpers::GetMinTextureDimension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 14 · prototype

```
int32 FDisplayClusterViewportHelpers::GetMinTextureDimension()
```

[Разбор связанной реализации](symbols-0802.md#sym-801142)

Комментарий исходника

```
Get the maximum allowable texture size used for the nDisplay viewport.
```

<a id="sym-801152"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureDimension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 17 · prototype

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureDimension()
```

[Разбор связанной реализации](symbols-0802.md#sym-801141)

Комментарий исходника

```
Get the minimum allowable texture size used for the nDisplay viewport.
```

<a id="sym-801153"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureArea

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 20 · prototype

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureArea()
```

[Разбор связанной реализации](symbols-0802.md#sym-801140)

Комментарий исходника

```
Get the maximum allowable texture area that can be used for the nDisplay viewport.
```

<a id="sym-801154"></a>

## FDisplayClusterViewportHelpers::GetValidViewportRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 30 · prototype

```
FIntRect FDisplayClusterViewportHelpers::GetValidViewportRect(const FIntRect & InRect,const FString & InViewportId,const TCHAR * InResourceName=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801143)

Комментарий исходника

```
Get the valid viewport size.

@param InRect         - source region
@param InViewportId   - The viewport name (debug purpose)
@param InResourceName - The resource name (debug purpose)

@return the region of the viewport that can be used
```

<a id="sym-801155"></a>

## FDisplayClusterViewportHelpers::IsValidTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 38 · prototype

```
bool FDisplayClusterViewportHelpers::IsValidTextureSize(const FIntPoint & InSize)
```

[Разбор связанной реализации](symbols-0802.md#sym-801144)

Комментарий исходника

```
Return true, if size is valid.

@param InSize - the size to be checked.

@return true, if the size is within the minimum and maximum dimensions
```

<a id="sym-801156"></a>

## FDisplayClusterViewportHelpers::ScaleTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 47 · prototype

```
FIntPoint FDisplayClusterViewportHelpers::ScaleTextureSize(const FIntPoint & InSize,float InMult)
```

[Разбор связанной реализации](symbols-0802.md#sym-801145)

Комментарий исходника

```
Scaling texture size with a multiplier

@param InSize - the input texture size
@param InMult - texture size multiplier

@return - scaled texture size
```

<a id="sym-801157"></a>

## FDisplayClusterViewportHelpers::ScaleViewportRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 56 · prototype

```
FIntRect FDisplayClusterViewportHelpers::ScaleViewportRect(const FIntRect & InRect,const FVector2D & InPerAxisMult)
```

[Разбор связанной реализации](symbols-0802.md#sym-801146)

Комментарий исходника

```
Scale a viewport rect by a per-axis multiplier.

@param InRect        - the input rect
@param InPerAxisMult - per-axis size multiplier

@return - scaled viewport rect
```

<a id="sym-801158"></a>

## FDisplayClusterViewportHelpers::GetValidSizeMultiplier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 66 · prototype

```
float FDisplayClusterViewportHelpers::GetValidSizeMultiplier(const FIntPoint & InSize,const float InSizeMult,const float InBaseSizeMult)
```

[Разбор связанной реализации](symbols-0802.md#sym-801147)

Комментарий исходника

```
Find an acceptable multiplier for the texture size

@param InSize - in texture size
@param InSizeMult - the target multiplier
@param InBaseSizeMult - the base multiplier

@return - a multiplier that gives the valid size of the texture
```

<a id="sym-801159"></a>

## FDisplayClusterViewportHelpers::GetMaxTextureNumMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 75 · prototype

```
int32 FDisplayClusterViewportHelpers::GetMaxTextureNumMips(const struct FDisplayClusterRenderFrameSettings & InRenderFrameSettings,const int32 InNumMips)
```

[Разбор связанной реализации](symbols-0802.md#sym-801139)

Комментарий исходника

```
Getting the maximum allowable mips value for the rendering frame settings

@param InRenderFrameSettings  -the current render frame settings
@param InNumMips - texture mips value from the settings

@return - the mips value to be used.
```

<a id="sym-801160"></a>

## FDisplayClusterViewportHelpers::GetPreviewDefaultPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 80 · prototype

```
EPixelFormat FDisplayClusterViewportHelpers::GetPreviewDefaultPixelFormat()
```

[Разбор связанной реализации](symbols-0802.md#sym-801148)

Комментарий исходника

```
Getting the default pixel format for preview rendering
```

<a id="sym-801161"></a>

## FDisplayClusterViewportHelpers::GetDefaultPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 85 · prototype

```
EPixelFormat FDisplayClusterViewportHelpers::GetDefaultPixelFormat()
```

[Разбор связанной реализации](symbols-0802.md#sym-801149)

Комментарий исходника

```
Getting the default pixel format
```

<a id="sym-801162"></a>

## FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportHelpers.h, строка 99 · prototype

```
bool FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve(const FIntPoint & InSourceTextureExtent,const FIntPoint & InDestTextureExtent,FIntRect & InOutSourceRect,FIntRect & InOutDestRect)
```

[Разбор связанной реализации](symbols-0802.md#sym-801150)

Комментарий исходника

```
Check if resources with the specified regions can be resolved.
If any rect exceeds the texture size, RHI will crash.
This function adjusts the rects to the size of the textures.

@param InSourceTextureExtent - (in) Source RHI texture size
@param InDestTextureExtent   - (in) Destination RHI texture size
@param InOutSourceRect - (in, out) src rect
@param InOutDestRect   - (in, out) dest rect

@return false, if it isn't possible
```

<a id="sym-801163"></a>

## UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyViewportsGroup::HandleNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 71 · function

```
void UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyViewportsGroup::HandleNewFrame() const
```

AST · строки 71–77

```
73 Если (WarpPolicy.IsValid())
75   Вызывает WarpPolicy->HandleNewFrame(Viewports)
```

<a id="sym-801164"></a>

## UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::HandleNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 92 · function

```
void UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::HandleNewFrame(FDisplayClusterViewportManager & ViewportManager)
```

AST · строки 92–109

```
96 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ViewportManager.ImplGetEntireClusterViewports())
98   Если (IDisplayClusterWarpPolicy* ViewportWarpPolicyPtr = (Viewport.IsValid() && Viewport->GetProjectionPolicy().IsValid()) ? Viewport->GetProjectionPolicy()->GetWarpPolicy() : nullptr)
100     Вызывает AddViewportToWarpPolicy(ViewportWarpPolicyPtr->ToSharedPtr(), Viewport)
105 Перебор — for (const FDisplayClusterWarpPolicyViewportsGroup& ViewportsGroup : WarpPolicies)
107   Вызывает ViewportsGroup.HandleNewFrame()
```

<a id="sym-801165"></a>

## UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::AddViewportToWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 113 · function

```
void UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::AddViewportToWarpPolicy(const TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> & InWarpPolicy,const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport)
```

AST · строки 113–130

```
115 Если (FDisplayClusterWarpPolicyViewportsGroup* ViewportsGroupPtr = WarpPolicies.FindByPredicate([InWarpPolicy](const FDisplayClusterWarpPolicyViewportsGroup& ViewportsGroupIt) { return ViewportsGroupIt.WarpPolicy == InWarpPolicy; }))
120   Вызывает ViewportsGroupPtr->Viewports.Add(InViewport)
122 Иначе
124   Объявляет — FDisplayClusterWarpPolicyViewportsGroup ViewportsGroup;
125   Записывает в ViewportsGroup.WarpPolicy значение InWarpPolicy
126   Вызывает ViewportsGroup.Viewports.Add(InViewport)
128   Вызывает WarpPolicies.Add(ViewportsGroup)
```

<a id="sym-801166"></a>

## UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::AddViewportToWarpPolicy::__anon345dc42f0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 116 · function

```
UE::DisplayCluster::ViewportManager::FDisplayClusterWarpPolicyManager::AddViewportToWarpPolicy::__anon345dc42f0102(const FDisplayClusterWarpPolicyViewportsGroup& ViewportsGroupIt)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [InWarpPolicy]
117 Возвращает ViewportsGroupIt.WarpPolicy == InWarpPolicy
```

<a id="sym-801167"></a>

## IDisplayClusterViewportManager::CreateViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 142 · function

```
TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::CreateViewportManager()
```

AST · строки 142–150

```
144 Объявляет — TSharedRef<FDisplayClusterViewportManager, ESPMode::ThreadSafe> ViewportManager = MakeShared<FDisplayClusterViewportManager, ESPMode::ThreadSafe>();
147 Вызывает ViewportManager->Initialize()
149 Возвращает ViewportManager
```

<a id="sym-801168"></a>

## IDisplayClusterViewportManager::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 152 · function

```
void IDisplayClusterViewportManager::SetupSceneView(const EDisplayClusterViewportCaptureMode InMode,FSceneViewFamily & InOutViewFamily,FSceneView & InOutView)
```

AST · строки 152–174

```
154 Если (InMode == EDisplayClusterViewportCaptureMode::Lightcard)
159   Вызывает FOpenColorIORendering::PrepareView(InOutViewFamily, InOutView)
163 Выбор ветви — switch (InMode)
165   Ветка EDisplayClusterViewportCaptureMode::Chromakey
166   Ветка EDisplayClusterViewportCaptureMode::Lightcard
168     Записывает в InOutView.bAllowRayTracing значение false
169     Выходит из ближайшего цикла или switch — break;
171   Ветка default
172     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801169"></a>

## IDisplayClusterViewportManager::SetupEngineShowFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 176 · function

```
void IDisplayClusterViewportManager::SetupEngineShowFlags(const EDisplayClusterViewportCaptureMode InMode,FEngineShowFlags & InOutEngineShowFlags)
```

AST · строки 176–234

```
179 Выбор ветви — switch (InMode)
181   Ветка EDisplayClusterViewportCaptureMode::Chromakey
182     Если (!GDisplayClusterChromaKeyAllowNanite)
184       Вызывает InOutEngineShowFlags.SetNaniteMeshes(0)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка EDisplayClusterViewportCaptureMode::Lightcard
189     Если (!GDisplayClusterLightcardsAllowNanite)
191       Вызывает InOutEngineShowFlags.SetNaniteMeshes(0)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка default
195     Выходит из ближайшего цикла или switch — break;
198 Выбор ветви — switch (InMode)
200   Ветка EDisplayClusterViewportCaptureMode::Chromakey
201   Ветка EDisplayClusterViewportCaptureMode::Lightcard
203     Вызывает InOutEngineShowFlags.SetPostProcessing(0)
205     Вызывает InOutEngineShowFlags.SetAtmosphere(0)
206     Вызывает InOutEngineShowFlags.SetFog(0)
207     Вызывает InOutEngineShowFlags.SetVolumetricFog(0)
208     Вызывает InOutEngineShowFlags.SetMotionBlur(0)
209     Вызывает InOutEngineShowFlags.SetSeparateTranslucency(0)
210     Вызывает InOutEngineShowFlags.SetHMDDistortion(0)
211     Вызывает InOutEngineShowFlags.SetOnScreenDebug(0)
212     Вызывает InOutEngineShowFlags.SetHair(0)
214     Вызывает InOutEngineShowFlags.SetLumenReflections(0)
215     Вызывает InOutEngineShowFlags.SetLumenGlobalIllumination(0)
216     Вызывает InOutEngineShowFlags.SetGlobalIllumination(0)
218     Вызывает InOutEngineShowFlags.SetScreenSpaceAO(0)
219     Вызывает InOutEngineShowFlags.SetAmbientOcclusion(0)
220     Вызывает InOutEngineShowFlags.SetDeferredLighting(0)
221     Вызывает InOutEngineShowFlags.SetVirtualTexturePrimitives(0)
222     Вызывает InOutEngineShowFlags.SetRectLights(0)
225     Вызывает InOutEngineShowFlags.SetLightFunctions(0)
226     Вызывает InOutEngineShowFlags.SetDynamicShadows(0)
227     Вызывает InOutEngineShowFlags.SetLighting(0)
229     Выходит из ближайшего цикла или switch — break;
231   Ветка default
232     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801170"></a>

## FDisplayClusterViewportManager::FDisplayClusterViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 236 · function

```
FDisplayClusterViewportManager::FDisplayClusterViewportManager()
```

AST · строки 236–249

```
237 Инициализирует — : Configuration(MakeShared<FDisplayClusterViewportConfiguration, ESPMode::ThreadSafe>()) , ViewportManagerPreview(MakeShared<FDisplayClusterViewportManagerPreview, ESPMode::ThreadSafe>(Configuration)) , RenderTargetManager(MakeShared<FDisplayClusterRenderTargetManager, ESPMode::ThreadSafe>(Configuration)) , PostProcessManager(MakeShared<FDisplayClusterViewportPostProcessManager, ESPMode::ThreadSafe>(Configuration)) , LightCardManager(MakeShared<FDisplayClusterViewportLightCardManager, ESPMode::ThreadSafe>(Configuration)) , RenderFrameManager(MakeShared<FDisplayClusterRenderFrameManager>(Configuration)) , AutoExposure(MakeShared<FDisplayClusterAutoExposure>(Configuration))
246 Вызывает ResetSceneRenderTargetSize()
248 Вызывает RegisterCallbacks()
```

<a id="sym-801171"></a>

## FDisplayClusterViewportManager::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 251 · function

```
void FDisplayClusterViewportManager::Initialize()
```

AST · строки 251–261

```
254 Записывает в ViewportManagerProxy значение MakeShared<FDisplayClusterViewportManagerProxy, ESPMode::ThreadSafe>(*this)
257 Вызывает Configuration->Initialize(*this)
260 Вызывает ViewportManagerPreview->RegisterPreviewRendering()
```

<a id="sym-801172"></a>

## FDisplayClusterViewportManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 263 · function

```
void FDisplayClusterViewportManager::Release()
```

AST · строки 263–278

```
265 Вызывает check(IsInGameThread())
268 Вызывает Configuration->SetExclusiveLockOnRootActors(false)
271 Вызывает HandleEndScene()
274 Вызывает ReleaseAllResources()
277 Записывает в bReleaseFunctionCalledBeforeDestructor значение true
```

<a id="sym-801173"></a>

## FDisplayClusterViewportManager::~FDisplayClusterViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 280 · function

```
FDisplayClusterViewportManager::~FDisplayClusterViewportManager()
```

AST · строки 280–319

```
282 Если (!bReleaseFunctionCalledBeforeDestructor)
286   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "~FDisplayClusterViewportManager() is called at an inappropriate time. The Release() function must be called before this.")
290 Вызывает UnregisterCallbacks()
293 Вызывает ViewportManagerPreview->UnregisterPreviewRendering()
296 Вызывает EntireClusterViewports.Reset()
297 Вызывает CurrentRenderFrameViewports.Reset()
300 Вызывает ViewportManagerViewExtension.Reset()
301 Вызывает ViewportManagerViewPointExtension.Reset()
302 Вызывает FrameStatsViewExtension.Reset()
304 Вызывает LightCardManager->Release()
305 Вызывает RenderTargetManager->Release()
306 Вызывает PostProcessManager->Release_GameThread()
308 Если (ViewportManagerProxy.IsValid())
311   Вызывает ENQUEUE_RENDER_COMMAND(DeleteDisplayClusterViewportManagerProxy_Release)( [ViewportManagerProxy = ViewportManagerProxy](FRHICommandListImmediate& RHICmdList) { ViewportManagerProxy->Release_RenderThread(); })
317   Вызывает ViewportManagerProxy.Reset()
```

<a id="sym-801174"></a>

## FDisplayClusterViewportManager::~FDisplayClusterViewportManager::__anon345dc42f0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 313 · function

```
FDisplayClusterViewportManager::~FDisplayClusterViewportManager::__anon345dc42f0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [ViewportManagerProxy = ViewportManagerProxy]
314 Вызывает ViewportManagerProxy->Release_RenderThread()
```

<a id="sym-801175"></a>

## FDisplayClusterViewportManager::ReleaseAllResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 321 · function

```
void FDisplayClusterViewportManager::ReleaseAllResources()
```

AST · строки 321–346

```
323 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
325   Если (ViewportIt.IsValid())
327     Вызывает ViewportIt->ReleaseAllResources()
331 Если (ViewportManagerProxy.IsValid())
334   Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportManagerProxy_ReleaseAllResources)( [ViewportManagerProxy = ViewportManagerProxy](FRHICommandListImmediate& RHICmdList) { ViewportManagerProxy->ReleaseAllResources_RenderThread(); })
342 Вызывает RenderTargetManager->Release()
345 Вызывает AutoExposure->Release()
```

<a id="sym-801176"></a>

## FDisplayClusterViewportManager::ReleaseAllResources::__anon345dc42f0302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 336 · function

```
FDisplayClusterViewportManager::ReleaseAllResources::__anon345dc42f0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [ViewportManagerProxy = ViewportManagerProxy]
337 Вызывает ViewportManagerProxy->ReleaseAllResources_RenderThread()
```

<a id="sym-801177"></a>

## FDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 348 · function

```
IDisplayClusterViewportManagerPreview & FDisplayClusterViewportManager::GetViewportManagerPreview()
```

Возвращает результат ViewportManagerPreview.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 348–351

```
350 Возвращает ViewportManagerPreview.Get()
```

<a id="sym-801178"></a>

## FDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 353 · function

```
const IDisplayClusterViewportManagerPreview & FDisplayClusterViewportManager::GetViewportManagerPreview() const
```

Возвращает результат ViewportManagerPreview.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–356

```
355 Возвращает ViewportManagerPreview.Get()
```

<a id="sym-801179"></a>

## FDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 358 · function

```
const IDisplayClusterViewportManagerProxy * FDisplayClusterViewportManager::GetProxy() const
```

Возвращает результат ViewportManagerProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает ViewportManagerProxy.Get()
```

<a id="sym-801180"></a>

## FDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 363 · function

```
IDisplayClusterViewportManagerProxy * FDisplayClusterViewportManager::GetProxy()
```

Возвращает результат ViewportManagerProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает ViewportManagerProxy.Get()
```

<a id="sym-801181"></a>

## FDisplayClusterViewportManager::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 368 · function

```
void FDisplayClusterViewportManager::HandleStartScene()
```

AST · строки 368–391

```
370 Вызывает check(IsInGameThread())
372 Если (Configuration->IsSceneOpened())
375   Завершает вызов без значения
378 Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "DCRA '%ls': Handling StartScene().", *Configuration->GetRootActorName())
380 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
382   Если (ViewportIt.IsValid())
384     Вызывает ViewportIt->OnHandleStartScene()
388 Вызывает PostProcessManager->OnHandleStartScene()
389 Вызывает LightCardManager->OnHandleStartScene()
390 Вызывает Configuration->OnHandleStartScene()
```

<a id="sym-801182"></a>

## FDisplayClusterViewportManager::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 393 · function

```
void FDisplayClusterViewportManager::HandleEndScene()
```

AST · строки 393–414

```
395 Вызывает check(IsInGameThread())
397 Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "DCRA '%ls': Handling EndScene().", *Configuration->GetRootActorName())
400 Вызывает ViewportManagerPreview->Release()
402 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
404   Если (ViewportIt.IsValid())
406     Вызывает ViewportIt->OnHandleEndScene()
410 Вызывает PostProcessManager->OnHandleEndScene()
411 Вызывает LightCardManager->OnHandleEndScene()
413 Вызывает Configuration->OnHandleEndScene()
```

<a id="sym-801183"></a>

## FDisplayClusterViewportManager::HandleViewportRTTChanges

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 416 · function

```
void FDisplayClusterViewportManager::HandleViewportRTTChanges(const TArray<FDisplayClusterViewport_Context> & InPrevContexts,const TArray<FDisplayClusterViewport_Context> & InContexts)
```

AST · строки 416–435

```
419 Если (InPrevContexts.Num() != InContexts.Num())
422   Вызывает ResetSceneRenderTargetSize()
424 Иначе
426   Цикл — for (int32 ContextIt = 0; ContextIt < InContexts.Num(); ContextIt++)
428     Если (InContexts[ContextIt].RenderTargetRect.Size() != InPrevContexts[ContextIt].RenderTargetRect.Size())
430       Вызывает ResetSceneRenderTargetSize()
431       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801184"></a>

## FDisplayClusterViewportManager::ResetSceneRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 437 · function

```
void FDisplayClusterViewportManager::ResetSceneRenderTargetSize()
```

Выполняет присваивание SceneRenderTargetResizeMethod из ESceneRenderTargetResizeMethod::Reset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–440

```
439 Записывает в SceneRenderTargetResizeMethod значение ESceneRenderTargetResizeMethod::Reset
```

<a id="sym-801185"></a>

## FDisplayClusterViewportManager::UpdateSceneRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 442 · function

```
void FDisplayClusterViewportManager::UpdateSceneRenderTargetSize()
```

AST · строки 442–479

```
444 Если (SceneRenderTargetResizeMethod != ESceneRenderTargetResizeMethod::None)
446   Объявляет — IConsoleVariable* const RTResizeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SceneRenderTargetResizeMethod"));
447   Если (RTResizeCVar)
449     Выбор ветви — switch (SceneRenderTargetResizeMethod)
451       Ветка ESceneRenderTargetResizeMethod::Reset
453         Вызывает RTResizeCVar->Set(0)
457         Записывает в FrameHistoryCounter значение 3
458         Записывает в SceneRenderTargetResizeMethod значение ESceneRenderTargetResizeMethod::WaitFrameSizeHistory
459         Выходит из ближайшего цикла или switch — break;
461       Ветка ESceneRenderTargetResizeMethod::WaitFrameSizeHistory
462         Если (FrameHistoryCounter-- < 0)
464           Записывает в SceneRenderTargetResizeMethod значение ESceneRenderTargetResizeMethod::Restore
466         Выходит из ближайшего цикла или switch — break;
468       Ветка ESceneRenderTargetResizeMethod::Restore
470         Вызывает RTResizeCVar->Set(2)
471         Записывает в SceneRenderTargetResizeMethod значение ESceneRenderTargetResizeMethod::None
472         Выходит из ближайшего цикла или switch — break;
474       Ветка default
475         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801186"></a>

## FDisplayClusterViewportManager::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 481 · function

```
bool FDisplayClusterViewportManager::ShouldUseFullSizeFrameTargetableResource() const
```

AST · строки 481–498

```
483 Вызывает check(IsInGameThread())
489 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetCurrentRenderFrameViewports())
491   Если (Viewport.IsValid() && Viewport->ShouldUseFullSizeFrameTargetableResource())
493     Возвращает true
497 Возвращает false
```

<a id="sym-801187"></a>

## FDisplayClusterViewportManager::ShouldUseOutputFrameTargetableResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 500 · function

```
bool FDisplayClusterViewportManager::ShouldUseOutputFrameTargetableResources() const
```

AST · строки 500–524

```
502 Вызывает check(IsInGameThread())
504 Выбор ветви — switch (Configuration->GetRenderFrameSettings().RenderMode)
506   Ветка EDisplayClusterRenderFrameMode::PreviewInScene
507   Ветка EDisplayClusterRenderFrameMode::PreviewProxyHitInScene
509     Возвращает false
511   Ветка default
512     Выходит из ближайшего цикла или switch — break;
515 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetCurrentRenderFrameViewports())
517   Если (Viewport.IsValid() && Viewport->IsResourceUsed(EDisplayClusterViewportResource::OutputFrameTargetableResources))
519     Возвращает true
523 Возвращает false
```

<a id="sym-801188"></a>

## FDisplayClusterViewportManager::ShouldUseAdditionalFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 526 · function

```
bool FDisplayClusterViewportManager::ShouldUseAdditionalFrameTargetableResource() const
```

AST · строки 526–549

```
528 Вызывает check(IsInGameThread())
531 Если (!ShouldUseOutputFrameTargetableResources())
533   Возвращает false
540 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetCurrentRenderFrameViewports())
542   Если (Viewport.IsValid() && Viewport->IsResourceUsed(EDisplayClusterViewportResource::AdditionalFrameTargetableResources))
544     Возвращает true
548 Возвращает false
```

<a id="sym-801189"></a>

## FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 551 · function

```
void FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports() const
```

AST · строки 551–569

```
553 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>>& OutViewports = (TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>>&)CurrentRenderFrameViewports;
556 Записывает в OutViewports значение ImplGetEntireClusterViewports().FilterByPredicate([InClusterNodeId = Configuration->GetClusterNodeId()](const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport) { return InViewport.IsValid() && (InClusterNodeId.IsEmpty() || InViewport->GetClusterNodeId() == InClusterNodeId); })
562 Вызывает OutViewports.Sort([](const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport1, const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport2) { return InViewport1->GetPriority() < InViewport2->GetPriority(); })
568 Вызывает Configuration->ClearCurrentRenderFrameViewportsOutOfDate()
```

<a id="sym-801190"></a>

## FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports::__anon345dc42f0402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 557 · function

```
FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports::__anon345dc42f0402(const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [InClusterNodeId = Configuration->GetClusterNodeId()]
558 Возвращает InViewport.IsValid() && (InClusterNodeId.IsEmpty() || InViewport->GetClusterNodeId() == InClusterNodeId)
```

<a id="sym-801191"></a>

## FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports::__anon345dc42f0502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 563 · function

```
FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports::__anon345dc42f0502(const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport1, const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InViewport2)
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — []
564 Возвращает InViewport1->GetPriority() < InViewport2->GetPriority()
```

<a id="sym-801192"></a>

## FDisplayClusterViewportManager::RegisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 571 · function

```
void FDisplayClusterViewportManager::RegisterCallbacks()
```

AST · строки 571–576

```
573 Ветка препроцессора — #if WITH_EDITOR
574   Записывает в PreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FDisplayClusterViewportManager::OnPreGarbageCollect)
```

<a id="sym-801193"></a>

## FDisplayClusterViewportManager::UnregisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 578 · function

```
void FDisplayClusterViewportManager::UnregisterCallbacks()
```

AST · строки 578–583

```
580 Ветка препроцессора — #if WITH_EDITOR
581   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(PreGarbageCollectHandle)
```

<a id="sym-801194"></a>

## FDisplayClusterViewportManager::GetViewportStereoViewIndexBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 585 · function

```
int32 FDisplayClusterViewportManager::GetViewportStereoViewIndexBase(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport) const
```

AST · строки 585–605

```
587 Объявляет — const int32 ViewPerViewportAmount = Configuration->GetRenderFrameSettings().GetViewPerViewportAmount();
588 Если (InViewport.IsValid() && ViewPerViewportAmount > 0)
590   Объявляет — const int32 ViewportIndex = ImplGetEntireClusterViewports().Find(InViewport);
591   Если (ViewportIndex != INDEX_NONE)
594     Объявляет — const int32 ViewportStereoViewIndexBase = // Each StereoViewIndexBase has a distance to others equal to ViewPerViewportAmount. (ViewportIndex * ViewPerViewportAmount) // Shifts to the nDisplay range; engine indices are below this. + FDisplayClusterViewportStereoscopicPass::StereoViewIndexBase;
600     Возвращает ViewportStereoViewIndexBase
604 Возвращает INDEX_NONE
```

<a id="sym-801195"></a>

## FDisplayClusterViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 607 · function

```
bool FDisplayClusterViewportManager::BeginNewFrame(FViewport * InViewport,FDisplayClusterRenderFrame & OutRenderFrame)
```

AST · строки 607–742

```
609 Вызывает check(IsInGameThread())
610 Если (!Configuration->IsSceneOpened())
613   Возвращает false
616 Записывает в OutRenderFrame.ViewportManagerWeakPtr значение this->AsShared()
619 Если (!ViewportManagerViewExtension.IsValid())
621   Записывает в ViewportManagerViewExtension значение FSceneViewExtensions::NewExtension<FDisplayClusterViewportManagerViewExtension>(Configuration)
625 Если (!ViewportManagerViewPointExtension.IsValid())
627   Записывает в ViewportManagerViewPointExtension значение FSceneViewExtensions::NewExtension<FDisplayClusterViewportManagerViewPointExtension>(Configuration)
631 Если (!FrameStatsViewExtension.IsValid())
633   Записывает в FrameStatsViewExtension значение FSceneViewExtensions::NewExtension<FDisplayClusterViewportFrameStatsViewExtension>(Configuration)
637 Вызывает PostProcessManager->HandleSetupNewFrame()
640 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetCurrentRenderFrameViewports())
642   Если (!ViewportIt.IsValid())
644     Переходит к следующей итерации — continue;
647   Объявляет — const int32 ViewportStereoViewIndexBase = GetViewportStereoViewIndexBase(ViewportIt);
648   Если (ViewportStereoViewIndexBase != INDEX_NONE)
651     Объявляет — TArray<FDisplayClusterViewport_Context> PrevContexts;
652     Вызывает PrevContexts.Append(ViewportIt->GetContexts())
654     Если (ViewportIt->GetProjectionPolicy().IsValid())
656       Вызывает ViewportIt->GetProjectionPolicy()->BeginUpdateFrameContexts(ViewportIt.Get())
659     Вызывает ViewportIt->UpdateFrameContexts(ViewportStereoViewIndexBase)
661     Если (ViewportIt->GetProjectionPolicy().IsValid())
663       Вызывает ViewportIt->GetProjectionPolicy()->EndUpdateFrameContexts(ViewportIt.Get())
666     Вызывает HandleViewportRTTChanges(PrevContexts, ViewportIt->GetContexts())
668   Иначе
671     Вызывает ViewportIt->ResetFrameContexts()
681 Объявляет — const float DefaultDisplayGamma = GEngine ? GEngine->DisplayGamma : 2.2f;
682 Объявляет — const FEngineShowFlags* const DefaultEngineShowFlags = (InViewport && InViewport->GetClient()) ? InViewport->GetClient()->GetEngineShowFlags() : nullptr;
683 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetCurrentRenderFrameViewports())
685   Если (ViewportIt.IsValid())
687     Объявляет — TArray<FDisplayClusterViewport_Context> ViewportContexts = ViewportIt->GetContexts();
689     Перебор — for (FDisplayClusterViewport_Context& ContextIt : ViewportContexts)
692       Объявляет — const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> ContextRTT = ViewportIt->GetViewportResources(EDisplayClusterViewportResource::RenderTargets).IsValidIndex(ContextIt.ContextNum) ? ViewportIt->GetViewportResources(EDisplayClusterViewportResource::RenderTargets)[ContextIt.ContextNum] : nullptr;
694       Объявляет — const float ViewportDisplayGamma = ContextRTT.IsValid() ? ContextRTT->GetResourceSettings().GetDisplayGamma() : DefaultDisplayGamma;
696       Записывает в ContextIt.RenderThreadData.EngineDisplayGamma значение ViewportDisplayGamma
699       Если (DefaultEngineShowFlags && !EnumHasAnyFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
703         Записывает в ContextIt.RenderThreadData.EngineShowFlags значение *DefaultEngineShowFlags
708     Вызывает ViewportIt->SetContexts(ViewportContexts)
713 Вызывает UpdateSceneRenderTargetSize()
716 Если (!RenderFrameManager->BuildRenderFrame(InViewport, ImplGetCurrentRenderFrameViewports(), OutRenderFrame))
718   Возвращает false
722 Если (!RenderTargetManager->AllocateRenderFrameResources(InViewport, ImplGetCurrentRenderFrameViewports(), OutRenderFrame))
724   Возвращает false
727 Объявляет — const FIntPoint RenderFrameSize = OutRenderFrame.FrameRect.Size();
728 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetCurrentRenderFrameViewports())
730   Если (Viewport.IsValid())
732     Вызывает Viewport->BeginNewFrame(RenderFrameSize)
737 Записывает в OutRenderFrame.DesiredNumberOfViews значение (ImplGetEntireClusterViewports().Num() * Configuration->GetRenderFrameSettings().GetViewPerViewportAmount()) + 1
739 Вызывает PostProcessManager->HandleBeginNewFrame(OutRenderFrame)
741 Возвращает true
```

<a id="sym-801196"></a>

## FDisplayClusterViewportManager::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 744 · function

```
void FDisplayClusterViewportManager::InitializeNewFrame()
```

AST · строки 744–776

```
746 Вызывает check(IsInGameThread())
749 Вызывает FDisplayClusterUpscaler::InitializeNewFrame()
752 Объявляет — FDisplayClusterWarpPolicyManager WarpPolicyManager;
753 Вызывает WarpPolicyManager.HandleNewFrame(*this)
756 Вызывает ViewportManagerProxy->ImplUpdateViewportManagerProxy_GameThread(*this)
765 Вызывает ViewportManagerProxy->ImplUpdateViewportProxies_GameThread(ImplGetCurrentRenderFrameViewports())
769 Вызывает PostProcessManager->Tick()
772 Вызывает PostProcessManager->FinalizeNewFrame()
775 Вызывает AutoExposure->SyncAndComputeAutoExposure()
```

<a id="sym-801197"></a>

## FDisplayClusterViewportManager::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 778 · function

```
void FDisplayClusterViewportManager::FinalizeNewFrame()
```

AST · строки 778–792

```
780 Вызывает check(IsInGameThread())
783 Вызывает ViewportManagerProxy->ImplUpdateViewportProxies_GameThread(ImplGetCurrentRenderFrameViewports())
785 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetCurrentRenderFrameViewports())
787   Если (Viewport.IsValid())
789     Вызывает Viewport->FinalizeNewFrame()
```

<a id="sym-801198"></a>

## FDisplayClusterViewportManager::OnEntireClusterPreviewRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 794 · function

```
void FDisplayClusterViewportManager::OnEntireClusterPreviewRendered()
```

Передаёт управление AutoExposure->OnEntireClusterPreviewRendered без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 794–798

```
797 Вызывает AutoExposure->OnEntireClusterPreviewRendered()
```

<a id="sym-801199"></a>

## FDisplayClusterViewportManager::CreateViewFamilyConstructionValues

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 800 · function

```
FSceneViewFamily::ConstructionValues FDisplayClusterViewportManager::CreateViewFamilyConstructionValues(const FDisplayClusterRenderFrameTarget & InFrameTarget,FSceneInterface * InScene,FEngineShowFlags InEngineShowFlags,const bool bInAdditionalViewFamily) const
```

AST · строки 800–863

```
807 Объявляет — bool bResolveScene = true;
810 Вызывает IDisplayClusterViewportManager::SetupEngineShowFlags(InFrameTarget.CaptureMode, InEngineShowFlags)
812 Объявляет — const FDisplayClusterRenderFrameSettings& RenderFrameSettings = Configuration->GetRenderFrameSettings();
815 Если (RenderFrameSettings.IsPostProcessDisabled())
818   Записывает в InEngineShowFlags.PostProcessing значение 0
823 Выбор ветви — switch (InFrameTarget.CaptureMode)
825   Ветка EDisplayClusterViewportCaptureMode::Chromakey
826   Ветка EDisplayClusterViewportCaptureMode::Lightcard
829     Записывает в InEngineShowFlags.PostProcessing значение 0
831     Выбор ветви — switch (RenderFrameSettings.AlphaChannelCaptureMode)
833       Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::Copy
835         Вызывает InEngineShowFlags.SetAntiAliasing(0)
836         Вызывает InEngineShowFlags.SetTemporalAA(0)
837         Выходит из ближайшего цикла или switch — break;
839       Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::CopyAA
841         Вызывает InEngineShowFlags.SetAntiAliasing(1)
842         Вызывает InEngineShowFlags.SetTemporalAA(0)
843         Выходит из ближайшего цикла или switch — break;
845       Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::FXAA
847         Вызывает InEngineShowFlags.SetAntiAliasing(0)
848         Вызывает InEngineShowFlags.SetTemporalAA(0)
849         Выходит из ближайшего цикла или switch — break;
851       Ветка default
852         Выходит из ближайшего цикла или switch — break;
854   Ветка default
855     Выходит из ближайшего цикла или switch — break;
858 Объявляет — FRenderTarget* RenderTarget = InFrameTarget.RenderTargetResource.IsValid() ? InFrameTarget.RenderTargetResource->GetViewportResourceRenderTarget() : nullptr;
859 Возвращает FSceneViewFamily::ConstructionValues(RenderTarget, InScene, InEngineShowFlags) .SetResolveScene(bResolveScene) .SetRealtimeUpdate(true) .SetAdditionalViewFamily(bInAdditionalViewFamily)
```

<a id="sym-801200"></a>

## FDisplayClusterViewportManager::ShouldRenderFinalColor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 865 · function

```
bool FDisplayClusterViewportManager::ShouldRenderFinalColor() const
```

AST · строки 865–869

```
868 Возвращает !Configuration->GetRenderFrameSettings().IsPostProcessDisabled()
```

<a id="sym-801201"></a>

## FDisplayClusterViewportManager::ConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 871 · function

```
void FDisplayClusterViewportManager::ConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & ViewFamily)
```

AST · строки 871–892

```
877 Записывает в ViewFamily.SceneCaptureCompositeMode значение ESceneCaptureCompositeMode::SCCM_Overwrite
878 Если (!ShouldRenderFinalColor() || InFrameTarget.CaptureMode == EDisplayClusterViewportCaptureMode::Lightcard)
880   Записывает в ViewFamily.SceneCaptureSource значение ESceneCaptureSource::SCS_SceneColorHDR
885 Записывает в ViewFamily.ViewExtensions значение InFrameViewFamily.ViewExtensions
888 Перебор — for (FSceneViewExtensionRef& ViewExt : ViewFamily.ViewExtensions)
890   Вызывает ViewExt->SetupViewFamily(ViewFamily)
```

<a id="sym-801202"></a>

## FDisplayClusterViewportManager::PostConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 894 · function

```
void FDisplayClusterViewportManager::PostConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & ViewFamily,const TArray<FSceneView * > & Views,const EDisplayClusterViewportRenderingFlags InRenderingFlags,const float InDPIScale)
```

AST · строки 894–927

```
903 Объявляет — const FName CustomUpscalerName = FDisplayClusterUpscaler::PostConfigureViewFamily(InFrameViewFamily.UpscalerSettings, InFrameViewFamily.CustomBufferRatio, InDPIScale, ViewFamily, Views);
906 Если (!CustomUpscalerName.IsNone() && InFrameViewFamily.UpscalerSettings.CustomUpscalerName == CustomUpscalerName)
909   Перебор — for (const FDisplayClusterRenderFrameTargetView& FrameTargetViewIt : InFrameViewFamily.Views)
911     Если (FrameTargetViewIt.Viewport.IsValid())
913       Объявляет — TArray<FSceneViewExtensionRef> ViewExtensions = FrameTargetViewIt.Viewport->ToSharedRef()->GatherActiveExtensions(FrameTargetViewIt.ContextNum, InFrameTarget.Viewport);
916       Перебор — for (FSceneViewExtensionRef& ViewExtensionIt : ViewExtensions)
918         Если (!ViewFamily.ViewExtensions.Contains(ViewExtensionIt))
920           Вызывает ViewFamily.ViewExtensions.Add(ViewExtensionIt)
921           Вызывает ViewExtensionIt->SetupViewFamily(ViewFamily)
```

<a id="sym-801203"></a>

## FDisplayClusterViewportManager::RenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 929 · function

```
void FDisplayClusterViewportManager::RenderFrame(FViewport * InViewport)
```

AST · строки 929–934

```
931 Вызывает LightCardManager->RenderFrame()
933 Вызывает ViewportManagerProxy->ImplRenderFrame_GameThread(InViewport)
```

<a id="sym-801204"></a>

## FDisplayClusterViewportManager::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 936 · function

```
FDisplayClusterViewport * FDisplayClusterViewportManager::CreateViewport(const FString & InViewportBaseId,const class UDisplayClusterConfigurationViewport & ConfigurationViewport)
```

AST · строки 936–972

```
938 Вызывает check(IsInGameThread())
941 Если (InViewportBaseId.IsEmpty())
943   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Wrong viewport ID")
944   Возвращает nullptr
948 Если (FindViewport(InViewportBaseId) != nullptr)
950   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Viewport '%ls' already exists", *InViewportBaseId)
952   Возвращает nullptr
956 Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> NewProjectionPolicy = CreateProjectionPolicy(InViewportBaseId, &ConfigurationViewport.ProjectionPolicy);
957 Если (NewProjectionPolicy.IsValid())
960   Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> NewViewport = ImplCreateViewport(InViewportBaseId, NewProjectionPolicy);
961   Если (NewViewport.IsValid())
963     Вызывает FDisplayClusterViewportConfiguration_Viewport::UpdateViewportConfiguration(*NewViewport , ConfigurationViewport)
965     Возвращает NewViewport.Get()
969 Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Viewports '%ls' not created.", *InViewportBaseId)
971 Возвращает nullptr
```

<a id="sym-801205"></a>

## FDisplayClusterViewportManager::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 974 · function

```
IDisplayClusterViewport * FDisplayClusterViewportManager::FindViewport(const FString & InViewportId) const
```

AST · строки 974–978

```
976 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> ExistViewport = ImplFindViewport(InViewportId);
977 Возвращает ExistViewport.IsValid() ? ExistViewport.Get() : nullptr
```

<a id="sym-801206"></a>

## FDisplayClusterViewportManager::ImplFindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 980 · function

```
TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ImplFindViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos) const
```

AST · строки 980–998

```
985 Вызывает check(IsInGameThread())
988 Объявляет — const FString ViewportId = Configuration->BuildViewportName(InViewportBaseId, InViewportFlags, InOptTilePos);
991 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> const* DesiredViewport = ImplGetEntireClusterViewports().FindByPredicate( [ViewportId](const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ItemViewport) { return ItemViewport.IsValid() && ViewportId.Equals(ItemViewport->ViewportId, ESearchCase::IgnoreCase); });
997 Возвращает (DesiredViewport && DesiredViewport->IsValid()) ? *DesiredViewport : nullptr
```

<a id="sym-801207"></a>

## FDisplayClusterViewportManager::ImplFindViewport::__anon345dc42f0602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 993 · function

```
FDisplayClusterViewportManager::ImplFindViewport::__anon345dc42f0602(const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ItemViewport)
```

Лямбда AST · строки 993–995

```
992 Захват лямбды — [ViewportId]
994 Возвращает ItemViewport.IsValid() && ViewportId.Equals(ItemViewport->ViewportId, ESearchCase::IgnoreCase)
```

<a id="sym-801208"></a>

## FDisplayClusterViewportManager::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1000 · function

```
FDisplayClusterViewport * FDisplayClusterViewportManager::CreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

AST · строки 1000–1014

```
1002 Вызывает check(IsInGameThread())
1004 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> ExistViewport = ImplFindViewport(InViewportBaseId);
1005 Если (ExistViewport.IsValid())
1008   Возвращает nullptr
1011 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> NewViewport = ImplCreateViewport(InViewportBaseId, InProjectionPolicy);
1013 Возвращает NewViewport.IsValid() ? NewViewport.Get() : nullptr
```

<a id="sym-801209"></a>

## FDisplayClusterViewportManager::DeleteViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1016 · function

```
bool FDisplayClusterViewportManager::DeleteViewport(const FString & ViewportId)
```

AST · строки 1016–1029

```
1018 Вызывает check(IsInGameThread())
1020 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> ExistViewport = ImplFindViewport(ViewportId);
1021 Если (ExistViewport.IsValid())
1023   Вызывает ImplDeleteViewport(ExistViewport)
1025   Возвращает true
1028 Возвращает false
```

<a id="sym-801210"></a>

## FDisplayClusterViewportManager::ImplCreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1031 · function

```
TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ImplCreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos)
```

AST · строки 1031–1061

```
1037 Вызывает check(IsInGameThread())
1038 Вызывает check(InProjectionPolicy.IsValid())
1041 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> NewViewport = MakeShared<FDisplayClusterViewport>( Configuration, InViewportBaseId, InViewportFlags, InProjectionPolicy, InOptTilePos);
1043 Если (NewViewport.IsValid())
1045   Вызывает NewViewport->Initialize()
1048   Вызывает EntireClusterViewports.Add(NewViewport)
1051   Вызывает Configuration->MarkCurrentRenderFrameViewportsOutOfDate()
1053   Если (Configuration->IsSceneOpened())
1056     Вызывает NewViewport->OnHandleStartScene()
1060 Возвращает NewViewport
```

<a id="sym-801211"></a>

## FDisplayClusterViewportManager::ImplDeleteViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1063 · function

```
void FDisplayClusterViewportManager::ImplDeleteViewport(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & ExistViewport)
```

AST · строки 1063–1083

```
1065 Вызывает check(ExistViewport.IsValid())
1068 Вызывает ExistViewport->ReleaseProjectionPolicy()
1071 Объявляет — int32 ViewportIndex = EntireClusterViewports.Find(ExistViewport);
1072 Если (ViewportIndex != INDEX_NONE)
1074   Записывает в EntireClusterViewports[ViewportIndex] значение nullptr
1075   Вызывает EntireClusterViewports.RemoveAt(ViewportIndex)
1079 Вызывает Configuration->MarkCurrentRenderFrameViewportsOutOfDate()
1082 Вызывает ResetSceneRenderTargetSize()
```

<a id="sym-801212"></a>

## FDisplayClusterViewportManager::ImplFindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1085 · function

```
FDisplayClusterViewport * FDisplayClusterViewportManager::ImplFindViewport(const int32 StereoViewIndex,uint32 * OutContextNum) const
```

AST · строки 1085–1104

```
1087 Вызывает check(IsInGameThread())
1089 Если (!FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
1091   Возвращает nullptr
1094 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
1096   Если (ViewportIt.IsValid() && ViewportIt->FindContext(StereoViewIndex, OutContextNum))
1098     Возвращает ViewportIt.Get()
1103 Возвращает nullptr
```

<a id="sym-801213"></a>

## FDisplayClusterViewportManager::CreateProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1106 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportManager::CreateProjectionPolicy(const FString & InViewportId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 1106–1136

```
1108 Вызывает check(IsInGameThread())
1109 Вызывает check(InConfigurationProjectionPolicy != nullptr)
1112 Объявляет — const FString ProjectionPolicyId = FString::Printf(TEXT("prj_%s"), *InViewportId);
1114 Объявляет — IDisplayClusterRenderManager* const DCRenderManager = IDisplayCluster::Get().GetRenderMgr();
1115 Вызывает check(DCRenderManager)
1117 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicyFactory> ProjPolicyFactory = DCRenderManager->GetProjectionPolicyFactory(InConfigurationProjectionPolicy->Type);
1118 Если (ProjPolicyFactory.IsValid())
1120   Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> ProjPolicy = ProjPolicyFactory->Create(ProjectionPolicyId, InConfigurationProjectionPolicy);
1121   Если (ProjPolicy.IsValid())
1123     Возвращает ProjPolicy
1125   Иначе
1127     Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Invalid projection policy: type '%ls', RHI '%ls', viewport '%ls'", *InConfigurationProjectionPolicy->Type, GDynamicRHI->GetName(), *ProjectionPolicyId)
1130 Иначе
1132   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "No projection factory found for projection type '%ls'", *InConfigurationProjectionPolicy->Type)
1135 Возвращает nullptr
```

<a id="sym-801214"></a>

## FDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1138 · function

```
TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy(const TSharedPtr<IDisplayClusterWarpPolicy> & InWarpPolicy) const
```

AST · строки 1138–1151

```
1140 Объявляет — TArray<TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>> WarpPolicyViewports;
1142 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ImplGetEntireClusterViewports())
1144   Если (Viewport.IsValid() && Viewport->GetProjectionPolicy().IsValid() && Viewport->GetProjectionPolicy()->GetWarpPolicy() == InWarpPolicy.Get())
1146     Вызывает WarpPolicyViewports.Add(Viewport)
1150 Возвращает WarpPolicyViewports
```

<a id="sym-801215"></a>

## FDisplayClusterViewportManager::MarkComponentGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1153 · function

```
void FDisplayClusterViewportManager::MarkComponentGeometryDirty(const FName InComponentName)
```

AST · строки 1153–1182

```
1155 Вызывает check(IsInGameThread())
1159 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
1161   Если (ViewportIt.IsValid())
1163     Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& ProjectionPolicy = ViewportIt->GetProjectionPolicy();
1164     Если (ProjectionPolicy.IsValid())
1166       Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlendInterface;
1167       Если (ProjectionPolicy->GetWarpBlendInterface(WarpBlendInterface) && WarpBlendInterface.IsValid())
1170         Если (WarpBlendInterface->GetWarpGeometryType() == EDisplayClusterWarpGeometryType::WarpProceduralMesh)
1173           Вызывает WarpBlendInterface->MarkWarpGeometryComponentDirty(InComponentName)
1181 Вызывает PostProcessManager->GetOutputRemap()->MarkProceduralMeshComponentGeometryDirty(InComponentName)
```

<a id="sym-801216"></a>

## FDisplayClusterViewportManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1184 · function

```
void FDisplayClusterViewportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1184–1193

```
1186 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
1188   Если (ViewportIt.IsValid())
1190     Вызывает ViewportIt->AddReferencedObjects(Collector)
```

<a id="sym-801217"></a>

## FDisplayClusterViewportManager::SetCurrentStereoViewIndexForViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1195 · function

```
void FDisplayClusterViewportManager::SetCurrentStereoViewIndexForViewPointExtension(const int32 InStereoViewIndex) const
```

AST · строки 1195–1201

```
1197 Если (ViewportManagerViewPointExtension.IsValid())
1199   Вызывает ViewportManagerViewPointExtension->SetCurrentStereoViewIndex(InStereoViewIndex)
```

<a id="sym-801218"></a>

## FDisplayClusterViewportManager::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1203 · function

```
FSceneView * FDisplayClusterViewportManager::CalcSceneView(ULocalPlayer * LocalPlayer,FSceneViewFamily * ViewFamily,FVector & OutViewLocation,FRotator & OutViewRotation,FViewport * InViewport,FViewElementDrawer * InViewDrawer,int32 InStereoViewIndex)
```

AST · строки 1203–1220

```
1205 Вызывает check(ViewportManagerViewPointExtension.IsValid())
1206 Вызывает check(LocalPlayer)
1211 Вызывает SetCurrentStereoViewIndexForViewPointExtension(InStereoViewIndex)
1214 Объявляет — FSceneView* View = LocalPlayer->CalcSceneView(ViewFamily, OutViewLocation, OutViewRotation, InViewport, InViewDrawer, InStereoViewIndex);
1217 Вызывает SetCurrentStereoViewIndexForViewPointExtension(INDEX_NONE)
1219 Возвращает View
```

<a id="sym-801219"></a>

## FDisplayClusterViewportManager::OnPreGarbageCollect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.cpp, строка 1222 · function

```
void FDisplayClusterViewportManager::OnPreGarbageCollect()
```

AST · строки 1222–1232

```
1225 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ImplGetEntireClusterViewports())
1227   Если (ViewportIt.IsValid())
1229     Вызывает ViewportIt->CleanupViewState()
```

<a id="sym-801220"></a>

## FDisplayClusterViewportManager::FDisplayClusterViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 31 · prototype

```
FDisplayClusterViewportManager::FDisplayClusterViewportManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801170)

<a id="sym-801221"></a>

## FDisplayClusterViewportManager::~FDisplayClusterViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 32 · prototype

```
FDisplayClusterViewportManager::~FDisplayClusterViewportManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801173)

<a id="sym-801222"></a>

## FDisplayClusterViewportManager::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 36 · prototype

```
void FDisplayClusterViewportManager::HandleStartScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801181)

Комментарий исходника

```
Game thread funcs
```

<a id="sym-801223"></a>

## FDisplayClusterViewportManager::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 37 · prototype

```
void FDisplayClusterViewportManager::HandleEndScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801182)

<a id="sym-801224"></a>

## FDisplayClusterViewportManager::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 39 · prototype

```
void FDisplayClusterViewportManager::Initialize()
```

[Разбор связанной реализации](symbols-0802.md#sym-801171)

<a id="sym-801225"></a>

## FDisplayClusterViewportManager::ReleaseAllResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 46 · prototype

```
void FDisplayClusterViewportManager::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-0802.md#sym-801175)

Комментарий исходника

```
Release all resources.
After that, the BeginNewFrame() function should be called for a new resource allocation.

Note: This function has been renamed; its previous name was 'ReleaseTextures'.
```

<a id="sym-801226"></a>

## FDisplayClusterViewportManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 50 · prototype

```
void FDisplayClusterViewportManager::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801172)

<a id="sym-801227"></a>

## FDisplayClusterViewportManager::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 52 · function

```
TSharedPtr<IDisplayClusterViewportManager,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает AsShared()
```

<a id="sym-801228"></a>

## FDisplayClusterViewportManager::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 57 · function

```
TSharedPtr<const IDisplayClusterViewportManager,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает AsShared()
```

<a id="sym-801229"></a>

## FDisplayClusterViewportManager::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 62 · function

```
TSharedRef<FDisplayClusterViewportManager,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ToSharedRef()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает AsShared()
```

<a id="sym-801230"></a>

## FDisplayClusterViewportManager::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 67 · function

```
TSharedRef<const FDisplayClusterViewportManager,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ToSharedRef() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает AsShared()
```

<a id="sym-801231"></a>

## FDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 73 · prototype

```
IDisplayClusterViewportManagerPreview & FDisplayClusterViewportManager::GetViewportManagerPreview()
```

[Разбор связанной реализации](symbols-0802.md#sym-801177)

Комментарий исходника

```
Get viewport manager preview API
```

<a id="sym-801232"></a>

## FDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 74 · prototype

```
const IDisplayClusterViewportManagerPreview & FDisplayClusterViewportManager::GetViewportManagerPreview() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801178)

<a id="sym-801233"></a>

## FDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 77 · prototype

```
const IDisplayClusterViewportManagerProxy * FDisplayClusterViewportManager::GetProxy() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801179)

<a id="sym-801234"></a>

## FDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 78 · prototype

```
IDisplayClusterViewportManagerProxy * FDisplayClusterViewportManager::GetProxy()
```

[Разбор связанной реализации](symbols-0802.md#sym-801180)

<a id="sym-801235"></a>

## FDisplayClusterViewportManager::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 80 · function

```
IDisplayClusterViewportConfiguration & FDisplayClusterViewportManager::GetConfiguration()
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает Configuration.Get()
```

<a id="sym-801236"></a>

## FDisplayClusterViewportManager::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 84 · function

```
const IDisplayClusterViewportConfiguration & FDisplayClusterViewportManager::GetConfiguration() const
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–87

```
86 Возвращает Configuration.Get()
```

<a id="sym-801237"></a>

## FDisplayClusterViewportManager::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 89 · function

```
const TSharedRef<IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> FDisplayClusterViewportManager::GetConfigurationRef()
```

AST · строки 89–92

```
91 Возвращает Configuration
```

<a id="sym-801238"></a>

## FDisplayClusterViewportManager::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 93 · function

```
const TSharedRef<const IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> FDisplayClusterViewportManager::GetConfigurationRef() const
```

AST · строки 93–96

```
95 Возвращает Configuration
```

<a id="sym-801239"></a>

## FDisplayClusterViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 98 · prototype

```
bool FDisplayClusterViewportManager::BeginNewFrame(FViewport * InViewport,FDisplayClusterRenderFrame & OutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801195)

<a id="sym-801240"></a>

## FDisplayClusterViewportManager::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 99 · prototype

```
void FDisplayClusterViewportManager::InitializeNewFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801196)

<a id="sym-801241"></a>

## FDisplayClusterViewportManager::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 100 · prototype

```
void FDisplayClusterViewportManager::FinalizeNewFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801197)

<a id="sym-801242"></a>

## FDisplayClusterViewportManager::CreateViewFamilyConstructionValues

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 102 · prototype

```
FSceneViewFamily::ConstructionValues FDisplayClusterViewportManager::CreateViewFamilyConstructionValues(const FDisplayClusterRenderFrameTarget & InFrameTarget,FSceneInterface * InScene,FEngineShowFlags InEngineShowFlags,const bool bInAdditionalViewFamily) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801199)

<a id="sym-801243"></a>

## FDisplayClusterViewportManager::ConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 109 · prototype

```
void FDisplayClusterViewportManager::ConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & InOutViewFamily)
```

[Разбор связанной реализации](symbols-0802.md#sym-801201)

<a id="sym-801244"></a>

## FDisplayClusterViewportManager::PostConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 115 · prototype

```
void FDisplayClusterViewportManager::PostConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & InOutViewFamily,const TArray<FSceneView * > & InOutViews,const EDisplayClusterViewportRenderingFlags InRenderingFlags=EDisplayClusterViewportRenderingFlags::None,const float InDPIScale=1.f)
```

[Разбор связанной реализации](symbols-0802.md#sym-801202)

<a id="sym-801245"></a>

## FDisplayClusterViewportManager::RenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 124 · prototype

```
void FDisplayClusterViewportManager::RenderFrame(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801203)

<a id="sym-801246"></a>

## FDisplayClusterViewportManager::OnPreGarbageCollect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 128 · prototype

```
void FDisplayClusterViewportManager::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-0802.md#sym-801219)

Комментарий исходника

```
Called before garbage collection is run
```

<a id="sym-801247"></a>

## FDisplayClusterViewportManager::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 131 · prototype

```
IDisplayClusterViewport * FDisplayClusterViewportManager::FindViewport(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801205)

<a id="sym-801248"></a>

## FDisplayClusterViewportManager::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 132 · function

```
IDisplayClusterViewport * FDisplayClusterViewportManager::FindViewport(const int32 ViewIndex,uint32 * OutContextNum=nullptr) const
```

Возвращает результат ImplFindViewport с аргументами ViewIndex, OutContextNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ImplFindViewport(ViewIndex, OutContextNum)
```

<a id="sym-801249"></a>

## FDisplayClusterViewportManager::GetCurrentRenderFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 137 · function

```
const TArrayView<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportManager::GetCurrentRenderFrameViewports() const
```

AST · строки 137–141

```
139 Объявляет — const TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>>& OutViewports = ImplGetCurrentRenderFrameViewports();
140 Возвращает TArrayView<TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>>((TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>*)(OutViewports.GetData()), OutViewports.Num())
```

<a id="sym-801250"></a>

## FDisplayClusterViewportManager::GetEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 143 · function

```
const TArrayView<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportManager::GetEntireClusterViewports() const
```

AST · строки 143–146

```
145 Возвращает TArrayView<TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>>((TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>*)(EntireClusterViewports.GetData()), EntireClusterViewports.Num())
```

<a id="sym-801251"></a>

## FDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 148 · prototype

```
TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy(const TSharedPtr<IDisplayClusterWarpPolicy> & InWarpPolicy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801214)

<a id="sym-801252"></a>

## FDisplayClusterViewportManager::MarkComponentGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 150 · prototype

```
void FDisplayClusterViewportManager::MarkComponentGeometryDirty(const FName InComponentName=NAME_None)
```

[Разбор связанной реализации](symbols-0802.md#sym-801215)

<a id="sym-801253"></a>

## FDisplayClusterViewportManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 151 · prototype

```
void FDisplayClusterViewportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0802.md#sym-801216)

<a id="sym-801254"></a>

## FDisplayClusterViewportManager::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 153 · prototype

```
class:FSceneView * FDisplayClusterViewportManager::CalcSceneView(class ULocalPlayer * LocalPlayer,class FSceneViewFamily * ViewFamily,FVector & OutViewLocation,FRotator & OutViewRotation,class FViewport * Viewport,class FViewElementDrawer * ViewDrawer,int32 StereoViewIndex)
```

[Разбор связанной реализации](symbols-0802.md#sym-801218)

<a id="sym-801255"></a>

## FDisplayClusterViewportManager::ImplGetCurrentRenderFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 158 · function

```
const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & FDisplayClusterViewportManager::ImplGetCurrentRenderFrameViewports() const
```

Границы Ctags · строки 158–167

```
161 Если (Configuration->IsCurrentRenderFrameViewportsOutOfDate())
163   Вызывает UpdateCurrentRenderFrameViewports()
166 Возвращает CurrentRenderFrameViewports
```

<a id="sym-801256"></a>

## FDisplayClusterViewportManager::ImplGetEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 169 · function

```
const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & FDisplayClusterViewportManager::ImplGetEntireClusterViewports() const
```

Границы Ctags · строки 169–172

```
171 Возвращает EntireClusterViewports
```

<a id="sym-801257"></a>

## FDisplayClusterViewportManager::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 175 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportManager::CreateViewport(const FString & InViewportBaseId,const class UDisplayClusterConfigurationViewport & ConfigurationViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801204)

Комментарий исходника

```
internal use only
```

<a id="sym-801258"></a>

## FDisplayClusterViewportManager::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 176 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportManager::CreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801208)

<a id="sym-801259"></a>

## FDisplayClusterViewportManager::DeleteViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 177 · prototype

```
bool FDisplayClusterViewportManager::DeleteViewport(const FString & ViewportId)
```

[Разбор связанной реализации](symbols-0802.md#sym-801209)

<a id="sym-801260"></a>

## FDisplayClusterViewportManager::ImplFindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 179 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportManager::ImplFindViewport(const int32 ViewIndex,uint32 * OutContextNum=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801212)

<a id="sym-801261"></a>

## FDisplayClusterViewportManager::ImplCreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 191 · prototype

```
TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ImplCreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const EDisplayClusterViewportFlags InViewportFlags=EDisplayClusterViewportFlags::None,const FIntPoint * InOptTilePos=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801210)

Комментарий исходника

```
Creates and initializes a new nDisplay viewport instance.

@param InViewportBaseId    The base viewport identifier (before ICVFX unique naming).
@param InProjectionPolicy  Projection policy assigned to the viewport
                           (defines how the scene is projected/rendered).
@param InViewportFlags     Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InOptTilePos        Optional parameter for tile viewport position

@return A thread-safe shared pointer to the created FDisplayClusterViewport.
```

<a id="sym-801262"></a>

## FDisplayClusterViewportManager::ImplFindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 207 · prototype

```
TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportManager::ImplFindViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags=EDisplayClusterViewportFlags::None,const FIntPoint * InOptTilePos=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801206)

Комментарий исходника

```
Finds a viewport instance by identifier and usage type.

@param InViewportBaseId The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags  Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InOptTilePos     Optional parameter for tile viewport position

@return A thread-safe shared pointer to the matching FDisplayClusterViewport,
        or nullptr if no viewport matches the given criteria.
```

<a id="sym-801263"></a>

## FDisplayClusterViewportManager::ImplDeleteViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 212 · prototype

```
void FDisplayClusterViewportManager::ImplDeleteViewport(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InExistViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801211)

<a id="sym-801264"></a>

## FDisplayClusterViewportManager::CreateProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 214 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportManager::CreateProjectionPolicy(const FString & InViewportId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801213)

<a id="sym-801265"></a>

## FDisplayClusterViewportManager::GetViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 219 · function

```
TSharedPtr<FDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> FDisplayClusterViewportManager::GetViewportManagerProxy() const
```

AST · строки 219–222

```
221 Возвращает ViewportManagerProxy
```

<a id="sym-801266"></a>

## FDisplayClusterViewportManager::GetViewportStereoViewIndexBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 233 · prototype

```
int32 FDisplayClusterViewportManager::GetViewportStereoViewIndexBase(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801194)

Комментарий исходника

```
Gets the unique StereoViewIndex base for the viewport.
Each StereoViewIndexBase has a distance to others equal to ViewPerViewportAmount.

Note: This function has been renamed. Its previous name was FindFirstViewportStereoViewIndex().

@param InViewport - viewport asked for a StereoViewIndex base
@return StereoViewIndex base or INDEX_NONE, if the viewport cannot be rendered.
```

<a id="sym-801267"></a>

## FDisplayClusterViewportManager::ShouldRenderFinalColor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 236 · prototype

```
bool FDisplayClusterViewportManager::ShouldRenderFinalColor() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801200)

Комментарий исходника

```
Returns true if the final color is renderable (to support preview in scene).
```

<a id="sym-801268"></a>

## FDisplayClusterViewportManager::GetViewportManagerViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 239 · function

```
const TSharedPtr<class FDisplayClusterViewportManagerViewExtension,ESPMode::ThreadSafe> & FDisplayClusterViewportManager::GetViewportManagerViewExtension() const
```

Границы Ctags · строки 239–240

```
240 Возвращает ViewportManagerViewExtension
```

<a id="sym-801269"></a>

## FDisplayClusterViewportManager::GetViewportManagerViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 243 · function

```
const TSharedPtr<class FDisplayClusterViewportManagerViewPointExtension,ESPMode::ThreadSafe> & FDisplayClusterViewportManager::GetViewportManagerViewPointExtension() const
```

Границы Ctags · строки 243–244

```
244 Возвращает ViewportManagerViewPointExtension
```

<a id="sym-801270"></a>

## FDisplayClusterViewportManager::SetCurrentStereoViewIndexForViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 247 · prototype

```
void FDisplayClusterViewportManager::SetCurrentStereoViewIndexForViewPointExtension(const int32 InStereoViewIndex) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801217)

Комментарий исходника

```
Set current view index for FDisplayClusterViewportManagerViewPointExtension
```

<a id="sym-801271"></a>

## FDisplayClusterViewportManager::ShouldUseOutputFrameTargetableResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 250 · prototype

```
bool FDisplayClusterViewportManager::ShouldUseOutputFrameTargetableResources() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801187)

Комментарий исходника

```
Returns true if at least one of the viewports are visible on the frame RTT.
```

<a id="sym-801272"></a>

## FDisplayClusterViewportManager::ShouldUseAdditionalFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 251 · prototype

```
bool FDisplayClusterViewportManager::ShouldUseAdditionalFrameTargetableResource() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801188)

<a id="sym-801273"></a>

## FDisplayClusterViewportManager::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 252 · prototype

```
bool FDisplayClusterViewportManager::ShouldUseFullSizeFrameTargetableResource() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801186)

<a id="sym-801274"></a>

## FDisplayClusterViewportManager::ResetSceneRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 254 · prototype

```
void FDisplayClusterViewportManager::ResetSceneRenderTargetSize()
```

[Разбор связанной реализации](symbols-0802.md#sym-801184)

<a id="sym-801275"></a>

## FDisplayClusterViewportManager::OnEntireClusterPreviewRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 257 · prototype

```
void FDisplayClusterViewportManager::OnEntireClusterPreviewRendered()
```

[Разбор связанной реализации](symbols-0802.md#sym-801198)

Комментарий исходника

```
Called every time previews for all cluster nodes are rendered.
```

<a id="sym-801276"></a>

## FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 261 · prototype

```
void FDisplayClusterViewportManager::UpdateCurrentRenderFrameViewports() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801189)

Комментарий исходника

```
This function updates CurrentRenderFrameViewports according to the current rendering settings.
```

<a id="sym-801277"></a>

## FDisplayClusterViewportManager::UpdateSceneRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 263 · prototype

```
void FDisplayClusterViewportManager::UpdateSceneRenderTargetSize()
```

[Разбор связанной реализации](symbols-0802.md#sym-801185)

<a id="sym-801278"></a>

## FDisplayClusterViewportManager::HandleViewportRTTChanges

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 264 · prototype

```
void FDisplayClusterViewportManager::HandleViewportRTTChanges(const TArray<FDisplayClusterViewport_Context> & PrevContexts,const TArray<FDisplayClusterViewport_Context> & Contexts)
```

[Разбор связанной реализации](symbols-0802.md#sym-801183)

<a id="sym-801279"></a>

## FDisplayClusterViewportManager::RegisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 267 · prototype

```
void FDisplayClusterViewportManager::RegisterCallbacks()
```

[Разбор связанной реализации](symbols-0802.md#sym-801192)

Комментарий исходника

```
Register any callbacks
```

<a id="sym-801280"></a>

## FDisplayClusterViewportManager::UnregisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManager.h, строка 270 · prototype

```
void FDisplayClusterViewportManager::UnregisterCallbacks()
```

[Разбор связанной реализации](symbols-0802.md#sym-801193)

Комментарий исходника

```
Unregister any callbacks used
```

<a id="sym-801281"></a>

## FDisplayClusterViewportManagerProxy::FDisplayClusterViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 54 · function

```
FDisplayClusterViewportManagerProxy::FDisplayClusterViewportManagerProxy(const FDisplayClusterViewportManager & InViewportManager)
```

AST · строки 54–61

```
55 Инициализирует — : ConfigurationProxy(InViewportManager.Configuration->Proxy) , RenderTargetManager(InViewportManager.RenderTargetManager) , PostProcessManager(InViewportManager.PostProcessManager) , LightCardManagerProxy(InViewportManager.LightCardManager->LightCardManagerProxy) , AutoExposure(InViewportManager.AutoExposure) , ViewportManagerViewExtension(InViewportManager.GetViewportManagerViewExtension())
61 Пустое тело функции.
```

<a id="sym-801282"></a>

## FDisplayClusterViewportManagerProxy::~FDisplayClusterViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 63 · function

```
FDisplayClusterViewportManagerProxy::~FDisplayClusterViewportManagerProxy()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-801283"></a>

## FDisplayClusterViewportManagerProxy::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 66 · function

```
void FDisplayClusterViewportManagerProxy::Release_RenderThread()
```

AST · строки 66–81

```
68 Вызывает check(IsInRenderingThread())
71 Вызывает EntireClusterViewportProxies.Empty()
72 Вызывает CurrentRenderFrameViewportProxies.Empty()
74 Если (ViewportManagerViewExtension.IsValid())
78   Вызывает ViewportManagerViewExtension->Release_RenderThread()
79   Вызывает ViewportManagerViewExtension.Reset()
```

<a id="sym-801284"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 83 · function

```
void FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread()
```

AST · строки 83–110

```
85 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>>& OutViewports = (TArray<TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>>&)CurrentRenderFrameViewportProxies;
87 Если (ConfigurationProxy->GetClusterNodeId_RenderThread().IsEmpty())
90   Записывает в OutViewports значение ImplGetEntireClusterViewportProxies_RenderThread()
92 Иначе
95   Вызывает OutViewports.Reset()
96   Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ImplGetEntireClusterViewportProxies_RenderThread())
98     Если (ViewportProxyIt.IsValid() && (ViewportProxyIt->GetClusterNodeId() == ConfigurationProxy->GetClusterNodeId_RenderThread()))
100       Вызывает OutViewports.Add(ViewportProxyIt)
106 Вызывает OutViewports.Sort([](const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& InViewportProxy1, const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& InViewportProxy2) { return InViewportProxy1->GetPriority_RenderThread() < InViewportProxy2->GetPriority_RenderThread(); })
```

<a id="sym-801285"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread::__anon35f4bf910102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 107 · function

```
FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread::__anon35f4bf910102(const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& InViewportProxy1, const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& InViewportProxy2)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает InViewportProxy1->GetPriority_RenderThread() < InViewportProxy2->GetPriority_RenderThread()
```

<a id="sym-801286"></a>

## FDisplayClusterViewportManagerProxy::CreateViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 112 · function

```
void FDisplayClusterViewportManagerProxy::CreateViewport_RenderThread(const TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InViewportProxy)
```

AST · строки 112–119

```
114 Вызывает check(IsInRenderingThread())
116 Вызывает EntireClusterViewportProxies.Add(InViewportProxy)
118 Вызывает ImplUpdateClusterNodeViewportProxies_RenderThread()
```

<a id="sym-801287"></a>

## FDisplayClusterViewportManagerProxy::DeleteViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 121 · function

```
void FDisplayClusterViewportManagerProxy::DeleteViewport_RenderThread(const TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InViewportProxy)
```

AST · строки 121–137

```
123 Вызывает check(IsInRenderingThread())
126 Объявляет — const int32 ViewportProxyIndex = EntireClusterViewportProxies.Find(InViewportProxy);
127 Если (ViewportProxyIndex != INDEX_NONE)
129   Вызывает EntireClusterViewportProxies.RemoveAt(ViewportProxyIndex)
132 Объявляет — const int32 ClusterViewportProxyIndex = CurrentRenderFrameViewportProxies.Find(InViewportProxy);
133 Если (ClusterViewportProxyIndex != INDEX_NONE)
135   Вызывает CurrentRenderFrameViewportProxies.RemoveAt(ClusterViewportProxyIndex)
```

<a id="sym-801288"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 141 · function

```
void FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread(const FDisplayClusterViewportManager & InViewportManager)
```

AST · строки 141–161

```
143 Вызывает check(IsInGameThread())
146 Вызывает ConfigurationProxy->UpdateConfigurationProxy_GameThread(*InViewportManager.Configuration)
149 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterUpdateViewportManagerProxy)( [ ViewportManagerProxy = SharedThis(this) , ViewExtension = InViewportManager.GetViewportManagerViewExtension() ](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateViewportManagerProxy, "nDisplay_ViewportManager_UpdateViewportManagerProxy"); ViewportManagerProxy->ViewportManagerViewExtension = ViewExtension; // After updated settings we need update cluster node viewports ViewportManagerProxy->ImplUpdateClusterNodeViewportProxies_RenderThread(); })
```

<a id="sym-801289"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread::__anon35f4bf910202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 153 · function

```
FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread::__anon35f4bf910202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 153–160

```
150 Захват лямбды — [ ViewportManagerProxy = SharedThis(this) , ViewExtension = InViewportManager.GetViewportManagerViewExtension() ]
154 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateViewportManagerProxy, "nDisplay_ViewportManager_UpdateViewportManagerProxy")
156 Записывает в ViewportManagerProxy->ViewportManagerViewExtension значение ViewExtension
159 Вызывает ViewportManagerProxy->ImplUpdateClusterNodeViewportProxies_RenderThread()
```

<a id="sym-801290"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 165 · function

```
void FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread(const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InCurrentRenderFrameViewports)
```

AST · строки 165–191

```
167 Вызывает check(IsInGameThread())
169 Объявляет — TArray<FDisplayClusterViewportProxyData*> ViewportProxiesData;
170 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InCurrentRenderFrameViewports)
172   Если (FDisplayClusterViewportProxyData* NewData = ViewportIt.IsValid() ? ViewportIt->CreateViewportProxyData() : nullptr)
174     Вызывает ViewportProxiesData.Add(NewData)
179 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterUpdateViewports)( [ProxiesData = std::move(ViewportProxiesData)](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateViewports, "nDisplay_ViewportManager_UpdateViewports"); // Update game on rendering thread: for (FDisplayClusterViewportProxyData* ProxyDataIt : ProxiesData) { ProxyDataIt->DestViewportProxy->UpdateViewportProxyData_RenderThread(*ProxyDataIt); delete ProxyDataIt; } })
```

<a id="sym-801291"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread::__anon35f4bf910302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 181 · function

```
FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread::__anon35f4bf910302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 181–190

```
180 Захват лямбды — [ProxiesData = std::move(ViewportProxiesData)]
182 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateViewports, "nDisplay_ViewportManager_UpdateViewports")
185 Перебор — for (FDisplayClusterViewportProxyData* ProxyDataIt : ProxiesData)
187   Вызывает ProxyDataIt->DestViewportProxy->UpdateViewportProxyData_RenderThread(*ProxyDataIt)
188   Операция — delete ProxyDataIt
```

<a id="sym-801292"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 198 · function

```
void FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread(FViewport * InViewport)
```

AST с фрагментами · строки 198–293

```
200 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderFrame_Setup)( [InViewportManagerProxy = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_RenderFrame, "nDisplay_ViewportManager_RenderFrame"); const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get(); // Handle render setup ViewportManagerProxy->PostProcessManager->HandleRenderFrameSetup_RenderThread(RHICmdList, ViewportManagerProxy); // Collects AutoExposure (Eye Adaptation) data from the viewports ViewportManagerProxy->AutoExposure->GatherMeterViewportsAutoExposureDataAndSync_RenderThread( ViewportManagerProxy->ImplGetCurrentRenderFrameViewportProxies_RenderThread()); })
215 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderFrame_CrossGPUTransfer)( [InViewportManagerProxy = SharedThis(this), OutputViewport = InViewport](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_CrossGPUTransfer, "nDisplay_ViewportManager_CrossGPUTransfer"); const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get(); // mGPU not used for in-editor rendering if(ViewportManagerProxy->ConfigurationProxy->GetRenderFrameSettings().ShouldUseCrossGPUTransfers()) { // Move all render target cross gpu ViewportManagerProxy->DoCrossGPUTransfers_RenderThread(RHICmdList); // Now all resources on GPU#0 } // PostCrossGpuTransfer notification IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostCrossGpuTransfer_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport); // Another capture+playback round for media passthrough IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaCapture_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy); IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaInput_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy); // Latency processing IDisplayCluster::Get().GetCallbacks().OnDisplayClusterProcessLatency_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport); })
241 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderFrame_UpdateDeferredResources)( [ViewportManagerProxy = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateDeferredResources, "nDisplay_ViewportManager_UpdateDeferredResources"); // Update viewports resources: vp/texture overlay, OCIO, blur, nummips, etc ViewportManagerProxy->UpdateDeferredResources_RenderThread(RHICmdList); })
250 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderFrame_WarpBlend)( [InViewportManagerProxy = SharedThis(this), OutputViewport = InViewport](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_WarpBlend, "nDisplay_ViewportManager_WarpBlend"); const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get(); ViewportManagerProxy->PostProcessManager->HandleBeginUpdateFrameResources_RenderThread(RHICmdList, ViewportManagerProxy); // Update the frame resources: post-processing, warping, and finally resolving everything to the frame resource ViewportManagerProxy->UpdateFrameResources_RenderThread(RHICmdList); ViewportManagerProxy->PostProcessManager->HandleEndUpdateFrameResources_RenderThread(RHICmdList, ViewportManagerProxy); // Postrender notification before copying final image to the backbuffer IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostFrameRender_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport); if (OutputViewport) { if (FRHITexture* FrameOutputRTT = OutputViewport->GetRenderTargetTexture()) { // For quadbuf stereo copy only left eye, right copy from OutputFrameTarget //@todo Copy QuadBuf_LeftEye/(mono,sbs,tp) to separate rtt, before UI and debug rendering //@todo QuadBuf_LeftEye copied latter, before present if(ViewportManagerProxy->ConfigurationProxy->GetRenderFrameSettings().ShouldUseStereoRenderingOnMonoscopicDisplay()) { ViewportManagerProxy->ResolveFrameTargetToBackBuffer_RenderThread(RHICmdList, 1, 0, FrameOutputRTT, FrameOutputRTT->GetSizeXY()); } ViewportManagerProxy->ResolveFrameTargetToBackBuffer_RenderThread(RHICmdList, 0, 0, FrameOutputRTT, FrameOutputRTT->GetSizeXY()); // Finally, notify about backbuffer update IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().Broadcast(RHICmdList, OutputViewport); PRAGMA_DISABLE_DEPRECATION_WARNINGS IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdate_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport); PRAGMA_ENABLE_DEPRECATION_WARNINGS } } // At the end, some resources may be filled with black, etc. // This is useful because the resources are reused and the image from the previous frame goes into the new one. ViewportManagerProxy->CleanupResources_RenderThread(RHICmdList); })
```

<a id="sym-801293"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 202 · function

```
FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 202–213

```
201 Захват лямбды — [InViewportManagerProxy = SharedThis(this)]
203 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_RenderFrame, "nDisplay_ViewportManager_RenderFrame")
205 Объявляет — const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get();
208 Вызывает ViewportManagerProxy->PostProcessManager->HandleRenderFrameSetup_RenderThread(RHICmdList, ViewportManagerProxy)
211 Вызывает ViewportManagerProxy->AutoExposure->GatherMeterViewportsAutoExposureDataAndSync_RenderThread( ViewportManagerProxy->ImplGetCurrentRenderFrameViewportProxies_RenderThread())
```

<a id="sym-801294"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 217 · function

```
FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 217–239

```
216 Захват лямбды — [InViewportManagerProxy = SharedThis(this), OutputViewport = InViewport]
218 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_CrossGPUTransfer, "nDisplay_ViewportManager_CrossGPUTransfer")
220 Объявляет — const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get();
223 Если (ViewportManagerProxy->ConfigurationProxy->GetRenderFrameSettings().ShouldUseCrossGPUTransfers())
226   Вызывает ViewportManagerProxy->DoCrossGPUTransfers_RenderThread(RHICmdList)
231 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostCrossGpuTransfer_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport)
234 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaCapture_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy)
235 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaInput_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy)
238 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterProcessLatency_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport)
```

<a id="sym-801295"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 243 · function

```
FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 243–248

```
242 Захват лямбды — [ViewportManagerProxy = SharedThis(this)]
244 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_UpdateDeferredResources, "nDisplay_ViewportManager_UpdateDeferredResources")
247 Вызывает ViewportManagerProxy->UpdateDeferredResources_RenderThread(RHICmdList)
```

<a id="sym-801296"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910702

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 252 · function

```
FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread::__anon35f4bf910702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 252–292

```
251 Захват лямбды — [InViewportManagerProxy = SharedThis(this), OutputViewport = InViewport]
253 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportManager_WarpBlend, "nDisplay_ViewportManager_WarpBlend")
255 Объявляет — const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = &InViewportManagerProxy.Get();
257 Вызывает ViewportManagerProxy->PostProcessManager->HandleBeginUpdateFrameResources_RenderThread(RHICmdList, ViewportManagerProxy)
260 Вызывает ViewportManagerProxy->UpdateFrameResources_RenderThread(RHICmdList)
262 Вызывает ViewportManagerProxy->PostProcessManager->HandleEndUpdateFrameResources_RenderThread(RHICmdList, ViewportManagerProxy)
265 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostFrameRender_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport)
267 Если (OutputViewport)
269   Если (FRHITexture* FrameOutputRTT = OutputViewport->GetRenderTargetTexture())
274     Если (ViewportManagerProxy->ConfigurationProxy->GetRenderFrameSettings().ShouldUseStereoRenderingOnMonoscopicDisplay())
276       Вызывает ViewportManagerProxy->ResolveFrameTargetToBackBuffer_RenderThread(RHICmdList, 1, 0, FrameOutputRTT, FrameOutputRTT->GetSizeXY())
279     Вызывает ViewportManagerProxy->ResolveFrameTargetToBackBuffer_RenderThread(RHICmdList, 0, 0, FrameOutputRTT, FrameOutputRTT->GetSizeXY())
282     Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().Broadcast(RHICmdList, OutputViewport)
283     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdate_RenderThread().Broadcast(RHICmdList, ViewportManagerProxy, OutputViewport);
285     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
291 Вызывает ViewportManagerProxy->CleanupResources_RenderThread(RHICmdList)
```

<a id="sym-801297"></a>

## FDisplayClusterViewportManagerProxy::UpdateDeferredResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 295 · function

```
void FDisplayClusterViewportManagerProxy::UpdateDeferredResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 295–307

```
297 Вызывает check(IsInRenderingThread())
300 Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxy : ImplGetCurrentRenderFrameViewportProxies_RenderThread())
302   Если (ViewportProxy.IsValid())
304     Вызывает ViewportProxy->UpdateDeferredResources(RHICmdList)
```

<a id="sym-801298"></a>

## FDisplayClusterViewportManagerProxy::ImplClearFrameTargets_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 309 · function

```
void FDisplayClusterViewportManagerProxy::ImplClearFrameTargets_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 309–321

```
311 Объявляет — TArray<FRHITexture*> FrameResources;
312 Объявляет — TArray<FRHITexture*> AdditionalFrameResources;
313 Объявляет — TArray<FIntPoint> TargetOffset;
314 Если (GetFrameTargets_RenderThread(FrameResources, TargetOffset, &AdditionalFrameResources))
316   Перебор — for (FRHITexture* FrameResourceIt : FrameResources)
318     Вызывает FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(RHICmdList, FrameResourceIt, FLinearColor::Black)
```

<a id="sym-801299"></a>

## FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 334 · function

```
void FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 334–425

```
336 Вызывает check(IsInRenderingThread())
339 Вызывает PostProcessManager->PerformPostProcessViewBeforeWarpBlend_RenderThread(RHICmdList, this)
342 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>> SortedViewportProxy = ImplGetCurrentRenderFrameViewportProxies_RenderThread();
343 Вызывает SortedViewportProxy.Sort( [](const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& VP1, const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& VP2) { return VP1->GetRenderSettings_RenderThread().OverlapOrder < VP2->GetRenderSettings_RenderThread().OverlapOrder; } )
351 Объявляет — const bool bClearFrameRTTEnabled = CVarClearFrameRTTEnabled.GetValueOnRenderThread() != 0;
352 Если (bClearFrameRTTEnabled)
354   Вызывает ImplClearFrameTargets_RenderThread(RHICmdList)
357 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreWarp_RenderThread().Broadcast(RHICmdList, this)
360 Цикл — for (uint8 WarpPass = 0; WarpPass < (uint8)EWarpPass::COUNT; WarpPass++)
363   Перебор — for (TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : SortedViewportProxy)
366     Если (ViewportProxyIt.IsValid() && ViewportProxyIt->GetRenderSettings_RenderThread().bVisible)
368       Если (ViewportProxyIt->ShouldApplyWarpBlend_RenderThread())
370         Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& PrjPolicy = ViewportProxyIt->GetProjectionPolicy_RenderThread();
371         Выбор ветви — switch ((EWarpPass)WarpPass)
373           Ветка EWarpPass::Begin
374             Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreWarpViewport_RenderThread().Broadcast(RHICmdList, ViewportProxyIt.Get())
375             Вызывает PrjPolicy->BeginWarpBlend_RenderThread(RHICmdList, ViewportProxyIt.Get())
376             Выходит из ближайшего цикла или switch — break;
378           Ветка EWarpPass::Render
379             Вызывает PrjPolicy->ApplyWarpBlend_RenderThread(RHICmdList, ViewportProxyIt.Get())
380             Выходит из ближайшего цикла или switch — break;
382           Ветка EWarpPass::End
383             Вызывает PrjPolicy->EndWarpBlend_RenderThread(RHICmdList, ViewportProxyIt.Get())
384             Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostWarpViewport_RenderThread().Broadcast(RHICmdList, ViewportProxyIt.Get())
385             Выходит из ближайшего цикла или switch — break;
387           Ветка default
388             Выходит из ближайшего цикла или switch — break;
396 Вызывает PostProcessManager->HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(RHICmdList, this)
399 Вызывает PostProcessManager->PerformPostProcessViewAfterWarpBlend_RenderThread(RHICmdList, this)
403 Перебор — for (TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : SortedViewportProxy)
406   Если (ViewportProxyIt.IsValid() && ViewportProxyIt->GetRenderSettings_RenderThread().bVisible)
408     Вызывает ViewportProxyIt->PostResolveViewport_RenderThread(RHICmdList)
414     Объявляет — const bool bOverridden = ViewportProxyIt->GetRenderSettings_RenderThread().IsViewportOverridden();
415     Если (bOverridden)
417       Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostResolveOverridden_RenderThread().Broadcast(RHICmdList, ViewportProxyIt.Get())
422 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostWarp_RenderThread().Broadcast(RHICmdList, this)
424 Вызывает PostProcessManager->PerformPostProcessFrameAfterWarpBlend_RenderThread(RHICmdList, this)
```

<a id="sym-801300"></a>

## FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread::__anon35f4bf910802

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 345 · function

```
FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread::__anon35f4bf910802(const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& VP1, const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& VP2)
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — []
346 Возвращает VP1->GetRenderSettings_RenderThread().OverlapOrder < VP2->GetRenderSettings_RenderThread().OverlapOrder
```

<a id="sym-801301"></a>

## FDisplayClusterViewportManagerProxy::CleanupResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 427 · function

```
void FDisplayClusterViewportManagerProxy::CleanupResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 427–439

```
429 Вызывает check(IsInRenderingThread())
432 Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxy : ImplGetCurrentRenderFrameViewportProxies_RenderThread())
434   Если (ViewportProxy.IsValid())
436     Вызывает ViewportProxy->CleanupResources_RenderThread(RHICmdList)
```

<a id="sym-801302"></a>

## FDisplayClusterViewportManagerProxy::DoCrossGPUTransfers_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 441 · function

```
void FDisplayClusterViewportManagerProxy::DoCrossGPUTransfers_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 441–534

```
443 Вызывает check(IsInRenderingThread())
445 Ветка препроцессора — #if WITH_MGPU
446   Если (GNumExplicitGPUsForRendering < 2)
449     Завершает вызов без значения
453   Объявляет — TArray<FTransferResourceParams> TransferResources;
455   Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ImplGetCurrentRenderFrameViewportProxies_RenderThread())
457     Если (!ViewportProxyIt.IsValid())
459       Переходит к следующей итерации — continue;
462     Если (!ViewportProxyIt->GetRenderSettings_RenderThread().bEnableCrossGPUTransfer || ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::RenderTargets].IsEmpty())
466       Переходит к следующей итерации — continue;
470     Перебор — for (const FDisplayClusterViewport_Context& ViewportContext : ViewportProxyIt->GetContexts_RenderThread())
472       Если (!ViewportContext.bOverrideCrossGPUTransfer)
475         Переходит к следующей итерации — continue;
478       Объявляет — const int32 SrcGPUIndex = ViewportContext.RenderThreadData.GPUIndex;
479       Если (SrcGPUIndex < 0)
482         Переходит к следующей итерации — continue;
485       Если (!ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::RenderTargets].IsValidIndex(ViewportContext.ContextNum))
488         Переходит к следующей итерации — continue;
492       Объявляет — const FIntRect TransferRect = ViewportContext.RenderTargetRect;
493       Если (TransferRect.Width() <= 0 || TransferRect.Height() <= 0)
496         Переходит к следующей итерации — continue;
499       Объявляет — const FDisplayClusterRenderFrameSettings& RenderFrameSettings = ConfigurationProxy->GetRenderFrameSettings();
502       Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> ViewportRenderTargetResource = ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::RenderTargets][ViewportContext.ContextNum];
504       Если (FRenderTarget* RenderTarget = ViewportRenderTargetResource.IsValid() ? ViewportRenderTargetResource->GetViewportResourceRenderTarget() : nullptr)
506         Если (FRHITexture* TextureRHI = ViewportRenderTargetResource->GetViewportResourceRHI_RenderThread())
508           Объявляет — const FRHIGPUMask RenderTargetGPUMask = RenderTarget->GetGPUMask(RHICmdList);
510           Перебор — for (uint32 DestGPUIndex : RenderTargetGPUMask)
512             Если (DestGPUIndex != SrcGPUIndex)
514               Вызывает TransferResources.Add(FTransferResourceParams( TextureRHI, TransferRect, SrcGPUIndex, DestGPUIndex, RenderFrameSettings.CrossGPUTransfer.bPullData, RenderFrameSettings.CrossGPUTransfer.bLockSteps ))
528   Если (TransferResources.Num() > 0)
530     Вызывает RHICmdList.TransferResources(TransferResources)
```

<a id="sym-801303"></a>

## FDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 536 · function

```
bool FDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread(TArray<FRHITexture * > & OutFrameResources,TArray<FIntPoint> & OutTargetOffsets,TArray<FRHITexture * > * OutAdditionalFrameResources) const
```

AST · строки 536–585

```
538 Вызывает check(IsInRenderingThread())
541 Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ImplGetCurrentRenderFrameViewportProxies_RenderThread())
544   Если (ViewportProxyIt.IsValid() && !ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::OutputFrameTargetableResources].IsEmpty())
546     Объявляет — const TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>& Frames = ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::OutputFrameTargetableResources];
547     Объявляет — const TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>& AdditionalFrames = ViewportProxyIt->GetResources_RenderThread()[EDisplayClusterViewportResource::AdditionalFrameTargetableResources];
549     Цикл — for (int32 FrameIt = 0; FrameIt < Frames.Num(); FrameIt++)
551       Если (FRHITexture* FrameTexture = Frames[FrameIt].IsValid() ? Frames[FrameIt]->GetViewportResourceRHI_RenderThread() : nullptr)
553         Вызывает OutFrameResources.Add(FrameTexture)
554         Вызывает OutTargetOffsets.Add(Frames[FrameIt]->GetBackbufferFrameOffset())
556         Если (OutAdditionalFrameResources && AdditionalFrames.IsValidIndex(FrameIt))
558           Если (FRHITexture* AdditionalFrameTexture = AdditionalFrames[FrameIt].IsValid() ? AdditionalFrames[FrameIt]->GetViewportResourceRHI_RenderThread() : nullptr)
560             Вызывает OutAdditionalFrameResources->Add(AdditionalFrameTexture)
567     Объявляет — const bool bValidAdditionalFrameResources = !OutAdditionalFrameResources || AdditionalFrames.IsEmpty() || (OutAdditionalFrameResources && OutAdditionalFrameResources->Num() == Frames.Num());
568     Если (OutFrameResources.Num() == Frames.Num() && bValidAdditionalFrameResources)
570       Возвращает true
575   Вызывает OutFrameResources.Reset()
576   Вызывает OutTargetOffsets.Reset()
577   Если (OutAdditionalFrameResources)
579     Вызывает OutAdditionalFrameResources->Reset()
584 Возвращает false
```

<a id="sym-801304"></a>

## FDisplayClusterViewportManagerProxy::ImplResolveFrameTargetToBackBuffer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 587 · function

```
bool FDisplayClusterViewportManagerProxy::ImplResolveFrameTargetToBackBuffer_RenderThread(FRDGBuilder & GraphBuilder,const uint32 InContextNum,const int32 DestArrayIndex,FRDGTextureRef DestTexture,FVector2f WindowSize) const
```

AST · строки 587–651

```
589 Вызывает check(IsInRenderingThread())
591 Если (!DestTexture)
593   Возвращает false
597 Если (DestArrayIndex > 0)
600   Объявляет — const bool bStereoTexture = DestTexture->Desc.Dimension == ETextureDimension::Texture2DArray && DestTexture->Desc.ArraySize > 1;
601   Если (!bStereoTexture)
603     Если (!bHasLoggedBackbufferStereoUnsupported)
605       Вызывает UE_LOGF(LogDisplayClusterRender, Error, "Backbuffer does not support stereo rendering.")
606       Записывает в bHasLoggedBackbufferStereoUnsupported значение 1
609     Возвращает false
613 Объявляет — TArray<FRHITexture*> FrameResources;
614 Объявляет — TArray<FIntPoint> TargetOffsets;
615 Если (GetFrameTargets_RenderThread(FrameResources, TargetOffsets) && FrameResources.IsValidIndex(InContextNum))
618   Если (FRHITexture* FrameTexture = FrameResources[InContextNum])
620     Объявляет — FIntRect SrcRect(FIntPoint::ZeroValue, FrameTexture->GetDesc().Extent);
622     Объявляет — const FIntPoint& DestOffset = TargetOffsets[InContextNum];
623     Объявляет — FIntRect DestRect(DestOffset, DestOffset + FrameTexture->GetDesc().Extent);
626     Если (!FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve(FrameTexture->GetDesc().Extent, DestTexture->Desc.Extent, SrcRect, DestRect))
629       Возвращает false
632     Объявляет — FRHICopyTextureInfo CopyInfo;
634     Записывает в CopyInfo.SourceSliceIndex значение 0
635     Записывает в CopyInfo.DestSliceIndex значение DestArrayIndex
637     Записывает в CopyInfo.SourcePosition значение FIntVector(SrcRect.Min.X, SrcRect.Min.Y, 0)
638     Записывает в CopyInfo.DestPosition значение FIntVector(DestRect.Min.X, DestRect.Min.Y, 0)
640     Записывает в CopyInfo.Size значение FIntVector(DestRect.Width(), DestRect.Height(), 1)
642     Объявляет — FRDGTextureRef SrcTexture = RegisterExternalTexture(GraphBuilder, FrameTexture->GetTexture2D(), TEXT("DisplayClusterStereoTexture"));
644     Вызывает AddCopyTexturePass(GraphBuilder, SrcTexture, DestTexture, CopyInfo)
646     Возвращает true
650 Возвращает false
```

<a id="sym-801305"></a>

## FDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 653 · function

```
bool FDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread(FRHICommandListImmediate & RHICmdList,const uint32 InContextNum,const int32 DestArrayIndex,FRHITexture * DestTexture,FVector2D WindowSize) const
```

AST · строки 653–709

```
655 Вызывает check(IsInRenderingThread())
657 Если (!DestTexture)
659   Возвращает false
663 Если (DestArrayIndex > 0)
666   Объявляет — const bool bStereoTexture = DestTexture->GetDesc().Dimension == ETextureDimension::Texture2DArray && DestTexture->GetDesc().ArraySize > 1;
667   Если (!bStereoTexture)
669     Возвращает false
673 Объявляет — TArray<FRHITexture*> FrameResources;
674 Объявляет — TArray<FIntPoint> TargetOffsets;
675 Если (GetFrameTargets_RenderThread(FrameResources, TargetOffsets) && FrameResources.IsValidIndex(InContextNum))
678   Если (FRHITexture* FrameTexture = FrameResources[InContextNum])
680     Объявляет — FIntRect SrcRect(FIntPoint::ZeroValue, FrameTexture->GetDesc().Extent);
682     Объявляет — const FIntPoint& DestOffset = TargetOffsets[InContextNum];
683     Объявляет — FIntRect DestRect(DestOffset, DestOffset + FrameTexture->GetDesc().Extent);
686     Если (!FDisplayClusterViewportHelpers::GetValidResourceRectsForResolve(FrameTexture->GetDesc().Extent, DestTexture->GetDesc().Extent, SrcRect, DestRect))
689       Возвращает false
692     Объявляет — FRHICopyTextureInfo CopyInfo;
694     Записывает в CopyInfo.SourceSliceIndex значение 0
695     Записывает в CopyInfo.DestSliceIndex значение DestArrayIndex
697     Записывает в CopyInfo.SourcePosition значение FIntVector(SrcRect.Min.X, SrcRect.Min.Y, 0)
698     Записывает в CopyInfo.DestPosition значение FIntVector(DestRect.Min.X, DestRect.Min.Y, 0)
700     Записывает в CopyInfo.Size значение FIntVector(DestRect.Width(), DestRect.Height(), 1)
702     Вызывает TransitionAndCopyTexture(RHICmdList, FrameTexture, DestTexture, CopyInfo)
704     Возвращает true
708 Возвращает false
```

<a id="sym-801306"></a>

## FDisplayClusterViewportManagerProxy::ReleaseAllResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 711 · function

```
void FDisplayClusterViewportManagerProxy::ReleaseAllResources_RenderThread()
```

AST · строки 711–720

```
713 Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ImplGetEntireClusterViewportProxies_RenderThread())
715   Если (ViewportProxyIt.IsValid())
717     Вызывает ViewportProxyIt->ReleaseAllResources_RenderThread()
```

<a id="sym-801307"></a>

## FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 722 · function

```
FDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread(const FString & ViewportId) const
```

AST · строки 722–733

```
724 Вызывает check(IsInRenderingThread())
727 Объявляет — TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe> const* DesiredViewport = ImplGetEntireClusterViewportProxies_RenderThread().FindByPredicate([ViewportId](const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ItemViewport) { return ViewportId.Equals(ItemViewport->GetId(), ESearchCase::IgnoreCase); });
732 Возвращает (DesiredViewport != nullptr) ? DesiredViewport->Get() : nullptr
```

<a id="sym-801308"></a>

## FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread::__anon35f4bf910902

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 728 · function

```
FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread::__anon35f4bf910902(const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ItemViewport)
```

Лямбда AST · строки 728–730

```
727 Захват лямбды — [ViewportId]
729 Возвращает ViewportId.Equals(ItemViewport->GetId(), ESearchCase::IgnoreCase)
```

<a id="sym-801309"></a>

## FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.cpp, строка 735 · function

```
FDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread(const int32 StereoViewIndex,uint32 * OutContextNum) const
```

AST · строки 735–754

```
737 Вызывает check(IsInRenderingThread())
739 Если (!FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
741   Возвращает nullptr
744 Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ImplGetEntireClusterViewportProxies_RenderThread())
746   Если (ViewportProxyIt.IsValid() && ViewportProxyIt->FindContext_RenderThread(StereoViewIndex, OutContextNum))
748     Возвращает ViewportProxyIt.Get()
753 Возвращает nullptr
```

<a id="sym-801310"></a>

## FDisplayClusterViewportManagerProxy::FDisplayClusterViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 36 · prototype

```
FDisplayClusterViewportManagerProxy::FDisplayClusterViewportManagerProxy(const FDisplayClusterViewportManager & InViewportManager)
```

[Разбор связанной реализации](symbols-0802.md#sym-801281)

<a id="sym-801311"></a>

## FDisplayClusterViewportManagerProxy::~FDisplayClusterViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 37 · prototype

```
FDisplayClusterViewportManagerProxy::~FDisplayClusterViewportManagerProxy()
```

[Разбор связанной реализации](symbols-0802.md#sym-801282)

<a id="sym-801312"></a>

## FDisplayClusterViewportManagerProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 41 · function

```
TSharedPtr<IDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> FDisplayClusterViewportManagerProxy::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает AsShared()
```

<a id="sym-801313"></a>

## FDisplayClusterViewportManagerProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 46 · function

```
TSharedPtr<const IDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> FDisplayClusterViewportManagerProxy::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает AsShared()
```

<a id="sym-801314"></a>

## FDisplayClusterViewportManagerProxy::GetConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 52 · function

```
const IDisplayClusterViewportConfigurationProxy & FDisplayClusterViewportManagerProxy::GetConfigurationProxy() const
```

Границы Ctags · строки 52–55

```
54 Возвращает *ConfigurationProxy
```

<a id="sym-801315"></a>

## FDisplayClusterViewportManagerProxy::FindViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 57 · function

```
IDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::FindViewport_RenderThread(const FString & InViewportId) const
```

Возвращает результат ImplFindViewportProxy_RenderThread с аргументами InViewportId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ImplFindViewportProxy_RenderThread(InViewportId)
```

<a id="sym-801316"></a>

## FDisplayClusterViewportManagerProxy::FindViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 62 · function

```
IDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::FindViewport_RenderThread(const int32 StereoViewIndex,uint32 * OutContextNum=nullptr) const
```

Возвращает результат ImplFindViewportProxy_RenderThread с аргументами StereoViewIndex, OutContextNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает ImplFindViewportProxy_RenderThread(StereoViewIndex, OutContextNum)
```

<a id="sym-801317"></a>

## FDisplayClusterViewportManagerProxy::GetViewports_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 67 · function

```
const TArrayView<TSharedPtr<IDisplayClusterViewportProxy,ESPMode::ThreadSafe>> FDisplayClusterViewportManagerProxy::GetViewports_RenderThread() const
```

AST · строки 67–70

```
69 Возвращает TArrayView<TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>>((TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>*)(CurrentRenderFrameViewportProxies.GetData()), CurrentRenderFrameViewportProxies.Num())
```

<a id="sym-801318"></a>

## FDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 72 · prototype

```
bool FDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread(TArray<FRHITexture * > & OutFrameResources,TArray<FIntPoint> & OutTargetOffsets,TArray<FRHITexture * > * OutAdditionalFrameResources=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801303)

<a id="sym-801319"></a>

## FDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 73 · prototype

```
bool FDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread(FRHICommandListImmediate & RHICmdList,const uint32 InContextNum,const int32 DestArrayIndex,FRHITexture * DestTexture,FVector2D WindowSize) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801305)

<a id="sym-801320"></a>

## FDisplayClusterViewportManagerProxy::ImplResolveFrameTargetToBackBuffer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 88 · prototype

```
bool FDisplayClusterViewportManagerProxy::ImplResolveFrameTargetToBackBuffer_RenderThread(FRDGBuilder & GraphBuilder,const uint32 InContextNum,const int32 DestArrayIndex,FRDGTextureRef DestTexture,FVector2f WindowSize) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801304)

Комментарий исходника

```
Resolve to backbuffer
[RDG version]

@param GraphBuilder   - Render Graph interface
@param InContextNum   - renderframe source context num
@param DestArrayIndex - dest array index on backbuffer
@param DestTexture    - dest RDG texture
@param WindowSize     - dest backbuffer window size

@return - true if success
```

<a id="sym-801321"></a>

## FDisplayClusterViewportManagerProxy::ReleaseAllResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 94 · prototype

```
void FDisplayClusterViewportManagerProxy::ReleaseAllResources_RenderThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801306)

Комментарий исходника

```
Release all resources on render thread.

Note: This function has been renamed; its previous name was 'ReleaseTextures_RenderThread()'
```

<a id="sym-801322"></a>

## FDisplayClusterViewportManagerProxy::DoCrossGPUTransfers_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 97 · prototype

```
void FDisplayClusterViewportManagerProxy::DoCrossGPUTransfers_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801302)

Комментарий исходника

```
Custom cross-GPU implementation for mGPU. Applyed for viewports with bOverrideCrossGPUTransfer=true.
```

<a id="sym-801323"></a>

## FDisplayClusterViewportManagerProxy::UpdateDeferredResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 100 · prototype

```
void FDisplayClusterViewportManagerProxy::UpdateDeferredResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801297)

Комментарий исходника

```
UpdateDeferredResources for all viewports (OCIO, PP, mips, etc).
```

<a id="sym-801324"></a>

## FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 103 · prototype

```
void FDisplayClusterViewportManagerProxy::UpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801299)

Комментарий исходника

```
Apply WarpBlend and resolve to frame resources.
```

<a id="sym-801325"></a>

## FDisplayClusterViewportManagerProxy::CleanupResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 109 · prototype

```
void FDisplayClusterViewportManagerProxy::CleanupResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801301)

Комментарий исходника

```
Called at the end of the frame, after all callbacks.
At the end, some resources may be filled with black, etc.
This is useful because the resources are reused and the image from the previous frame goes into the new one.
```

<a id="sym-801326"></a>

## FDisplayClusterViewportManagerProxy::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 112 · prototype

```
void FDisplayClusterViewportManagerProxy::Release_RenderThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801283)

Комментарий исходника

```
Release all referenced objects and resources.
```

<a id="sym-801327"></a>

## FDisplayClusterViewportManagerProxy::CreateViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 115 · prototype

```
void FDisplayClusterViewportManagerProxy::CreateViewport_RenderThread(const TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InViewportProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801286)

Комментарий исходника

```
Register new viewport proxy.
```

<a id="sym-801328"></a>

## FDisplayClusterViewportManagerProxy::DeleteViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 118 · prototype

```
void FDisplayClusterViewportManagerProxy::DeleteViewport_RenderThread(const TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InViewportProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801287)

Комментарий исходника

```
Unregister exist viewport proxy.
```

<a id="sym-801329"></a>

## FDisplayClusterViewportManagerProxy::GetLightCardManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 121 · function

```
TSharedPtr<FDisplayClusterViewportLightCardManagerProxy,ESPMode::ThreadSafe> FDisplayClusterViewportManagerProxy::GetLightCardManagerProxy_RenderThread() const
```

AST · строки 121–122

```
122 Возвращает LightCardManagerProxy
```

<a id="sym-801330"></a>

## FDisplayClusterViewportManagerProxy::ImplGetCurrentRenderFrameViewportProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 125 · function

```
const TArray<TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe>> & FDisplayClusterViewportManagerProxy::ImplGetCurrentRenderFrameViewportProxies_RenderThread() const
```

Границы Ctags · строки 125–126

```
126 Возвращает CurrentRenderFrameViewportProxies
```

<a id="sym-801331"></a>

## FDisplayClusterViewportManagerProxy::ImplGetEntireClusterViewportProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 129 · function

```
const TArray<TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe>> & FDisplayClusterViewportManagerProxy::ImplGetEntireClusterViewportProxies_RenderThread() const
```

Границы Ctags · строки 129–130

```
130 Возвращает EntireClusterViewportProxies
```

<a id="sym-801332"></a>

## FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 133 · prototype

```
FDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801307)

Комментарий исходника

```
Find viewport by name.
```

<a id="sym-801333"></a>

## FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 136 · prototype

```
FDisplayClusterViewportProxy * FDisplayClusterViewportManagerProxy::ImplFindViewportProxy_RenderThread(const int32 StereoViewIndex,uint32 * OutContextNum=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801309)

Комментарий исходника

```
Find viewport and context index by StereoViewIndex.
```

<a id="sym-801334"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 139 · prototype

```
void FDisplayClusterViewportManagerProxy::ImplUpdateViewportProxies_GameThread(const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InCurrentRenderFrameViewports)
```

[Разбор связанной реализации](symbols-0802.md#sym-801290)

Комментарий исходника

```
Sending viewport data from the game stream to the viewport proxy that is in the rendering stream.
```

<a id="sym-801335"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 142 · prototype

```
void FDisplayClusterViewportManagerProxy::ImplUpdateViewportManagerProxy_GameThread(const FDisplayClusterViewportManager & InViewportManager)
```

[Разбор связанной реализации](symbols-0802.md#sym-801288)

Комментарий исходника

```
Sending viewport manager data from the game stream to the viewport manager proxy that is in the rendering stream.
```

<a id="sym-801336"></a>

## FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 145 · prototype

```
void FDisplayClusterViewportManagerProxy::ImplRenderFrame_GameThread(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801292)

Комментарий исходника

```
Rendering the final frame of nDisplay. Called after all viewports have been rendered in RTT.
```

<a id="sym-801337"></a>

## FDisplayClusterViewportManagerProxy::ImplClearFrameTargets_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 148 · prototype

```
void FDisplayClusterViewportManagerProxy::ImplClearFrameTargets_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801298)

Комментарий исходника

```
Rendering black color in all frame textures.
```

<a id="sym-801338"></a>

## FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerProxy.h, строка 152 · prototype

```
void FDisplayClusterViewportManagerProxy::ImplUpdateClusterNodeViewportProxies_RenderThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801284)

Комментарий исходника

```
Update ClusterNodeViewportProxies from ViewportProxies for the current cluster node.
```

<a id="sym-801339"></a>

## FDisplayClusterViewportManagerViewExtension::FDisplayClusterViewportManagerViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 27 · function

```
FDisplayClusterViewportManagerViewExtension::FDisplayClusterViewportManagerViewExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 27–32

```
28 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , Configuration(InConfiguration)
31 Вызывает RegisterCallbacks()
```

<a id="sym-801340"></a>

## FDisplayClusterViewportManagerViewExtension::~FDisplayClusterViewportManagerViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 34 · function

```
FDisplayClusterViewportManagerViewExtension::~FDisplayClusterViewportManagerViewExtension()
```

Передаёт управление UnregisterCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UnregisterCallbacks()
```

<a id="sym-801341"></a>

## FDisplayClusterViewportManagerViewExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 39 · function

```
bool FDisplayClusterViewportManagerViewExtension::IsActive() const
```

AST · строки 39–42

```
41 Возвращает !bReleased && (Configuration->Proxy->GetViewportManagerProxyImpl() != nullptr)
```

<a id="sym-801342"></a>

## FDisplayClusterViewportManagerViewExtension::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 44 · function

```
void FDisplayClusterViewportManagerViewExtension::Release_RenderThread()
```

AST · строки 44–52

```
46 Вызывает check(IsInRenderingThread())
48 Записывает в bReleased значение true
50 Вызывает ViewportProxies.Empty()
51 Вызывает UnregisterCallbacks()
```

<a id="sym-801343"></a>

## FDisplayClusterViewportManagerViewExtension::PreRenderView_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 54 · function

```
void FDisplayClusterViewportManagerViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 54–61

```
56 Если (InView.bIsViewInfo)
59   Записывает в InView.bHMDHiddenAreaMaskActive значение false
```

<a id="sym-801344"></a>

## FDisplayClusterViewportManagerViewExtension::SubscribeToPostProcessingPass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 63 · function

```
void FDisplayClusterViewportManagerViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 63–117

```
65 Если (!IsActive())
67   Завершает вызов без значения
70 Выбор ветви — switch (PassId)
72   Ветка EPostProcessingPass::SSRInput
73     Перебор — for (const FViewportProxy& ViewportIt : ViewportProxies)
75       Если (FDisplayClusterViewportProxy* ViewportProxy = ViewportIt.GetViewportProxy())
77         Если (ViewportProxy->ShouldUsePostProcessPassAfterSSRInput())
79           Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterSSRInput_RenderThread))
80           Выходит из ближайшего цикла или switch — break;
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EPostProcessingPass::FXAA
87     Перебор — for (const FViewportProxy& ViewportIt : ViewportProxies)
89       Если (FDisplayClusterViewportProxy* ViewportProxy = ViewportIt.GetViewportProxy())
91         Если (ViewportProxy->ShouldUsePostProcessPassAfterFXAA())
93           Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterFXAA_RenderThread))
94           Выходит из ближайшего цикла или switch — break;
98     Выходит из ближайшего цикла или switch — break;
100   Ветка EPostProcessingPass::Tonemap
101     Перебор — for (const FViewportProxy& ViewportIt : ViewportProxies)
103       Если (FDisplayClusterViewportProxy* ViewportProxy = ViewportIt.GetViewportProxy())
105         Если (ViewportProxy->ShouldUsePostProcessPassTonemap())
107           Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterTonemap_RenderThread))
108           Выходит из ближайшего цикла или switch — break;
112     Выходит из ближайшего цикла или switch — break;
114   Ветка default
115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801345"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 119 · function

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterFXAA_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

AST · строки 119–139

```
121 Если (!IsActive())
123   Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
126 Если (const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
128   Объявляет — uint32 ContextNum = 0;
129   Если (FDisplayClusterViewportProxy* ViewportProxyPtr = ViewportManagerProxy->ImplFindViewportProxy_RenderThread(View.StereoViewIndex, &ContextNum))
131     Если (ViewportProxyPtr->ShouldUsePostProcessPassAfterFXAA())
133       Возвращает ViewportProxyPtr->OnPostProcessPassAfterFXAA_RenderThread(GraphBuilder, View, Inputs, ContextNum)
138 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-801346"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterSSRInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 141 · function

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterSSRInput_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

AST · строки 141–161

```
143 Если (!IsActive())
145   Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
148 Если (const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
150   Объявляет — uint32 ContextNum = 0;
151   Если (FDisplayClusterViewportProxy* ViewportProxyPtr = ViewportManagerProxy->ImplFindViewportProxy_RenderThread(View.StereoViewIndex, &ContextNum))
153     Если (ViewportProxyPtr->ShouldUsePostProcessPassAfterSSRInput())
155       Возвращает ViewportProxyPtr->OnPostProcessPassAfterSSRInput_RenderThread(GraphBuilder, View, Inputs, ContextNum)
160 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-801347"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 163 · function

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

AST · строки 163–180

```
165 Если (!IsActive())
167   Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
170 Если (const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
172   Объявляет — uint32 ContextNum = 0;
173   Если (FDisplayClusterViewportProxy* ViewportProxyPtr = ViewportManagerProxy->ImplFindViewportProxy_RenderThread(View.StereoViewIndex, &ContextNum))
175     Возвращает ViewportProxyPtr->OnPostProcessPassAfterTonemap_RenderThread(GraphBuilder, View, Inputs, ContextNum)
179 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-801348"></a>

## FDisplayClusterViewportManagerViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 182 · function

```
bool FDisplayClusterViewportManagerViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 182–201

```
184 Если (!IsActive())
186   Возвращает false
189 Объявляет — static const FDisplayClusterSceneViewExtensionContext DCViewExtensionContext;
190 Если (Context.IsA(MoveTempIfPossible(DCViewExtensionContext)))
192   Объявляет — const FDisplayClusterSceneViewExtensionContext& DisplayContext = static_cast<const FDisplayClusterSceneViewExtensionContext&>(Context);
193   Если (DisplayContext.IsSameDisplayClusterViewportConfiguration(Configuration))
196     Возвращает true
200 Возвращает false
```

<a id="sym-801349"></a>

## FDisplayClusterViewportManagerViewExtension::PreRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 203 · function

```
void FDisplayClusterViewportManagerViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 203–233

```
205 Если (!IsActive())
207   Завершает вызов без значения
210 Вызывает ViewportProxies.Empty()
213 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViewFamily.Views.Num(); ViewIndex++)
215   Если (const FSceneView* SceneView = InViewFamily.Views[ViewIndex])
217     Объявляет — FViewportProxy NewViewportProxy;
219     Если (const FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
221       Если (FDisplayClusterViewportProxy* ViewportProxyPtr = static_cast<FDisplayClusterViewportProxy*>(ViewportManagerProxy->FindViewport_RenderThread(SceneView->StereoViewIndex, &NewViewportProxy.ViewportProxyContext.ContextNum)))
223         Записывает в NewViewportProxy.ViewportProxyContext.ViewFamilyProfileDescription значение InViewFamily.ProfileDescription
225         Записывает в NewViewportProxy.ViewportProxyWeakPtr значение ViewportProxyPtr->AsWeak()
226         Записывает в NewViewportProxy.ViewIndex значение ViewIndex
228         Вызывает ViewportProxies.Add(NewViewportProxy)
```

<a id="sym-801350"></a>

## FDisplayClusterViewportManagerViewExtension::PostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 235 · function

```
void FDisplayClusterViewportManagerViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 235–254

```
237 Если (!IsActive())
239   Завершает вызов без значения
242 Перебор — for (FViewportProxy& ViewportIt : ViewportProxies)
244   Если (const FSceneView* SceneView = InViewFamily.Views[ViewportIt.ViewIndex])
246     Если (FDisplayClusterViewportProxy* ViewportProxy = ViewportIt.GetViewportProxy())
248       Вызывает ViewportProxy->OnPostRenderViewFamily_RenderThread(GraphBuilder, InViewFamily, *SceneView, ViewportIt.ViewportProxyContext)
253 Вызывает ViewportProxies.Empty()
```

<a id="sym-801351"></a>

## FDisplayClusterViewportManagerViewExtension::OnResolvedSceneColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 257 · function

```
void FDisplayClusterViewportManagerViewExtension::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

AST · строки 257–271

```
259 Если (!IsActive())
261   Завершает вызов без значения
264 Перебор — for (FViewportProxy& ViewportIt : ViewportProxies)
266   Если (FDisplayClusterViewportProxy* ViewportProxy = ViewportIt.GetViewportProxy())
268     Вызывает ViewportProxy->OnResolvedSceneColor_RenderThread(GraphBuilder, SceneTextures, ViewportIt.ViewportProxyContext)
```

<a id="sym-801352"></a>

## FDisplayClusterViewportManagerViewExtension::RegisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 273 · function

```
void FDisplayClusterViewportManagerViewExtension::RegisterCallbacks()
```

AST · строки 273–282

```
275 Если (!ResolvedSceneColorCallbackHandle.IsValid())
277   Если (IRendererModule* RendererModule = FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName))
279     Записывает в ResolvedSceneColorCallbackHandle значение RendererModule->GetResolvedSceneColorCallbacks().AddRaw(this, &FDisplayClusterViewportManagerViewExtension::OnResolvedSceneColor_RenderThread)
```

<a id="sym-801353"></a>

## FDisplayClusterViewportManagerViewExtension::UnregisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.cpp, строка 284 · function

```
void FDisplayClusterViewportManagerViewExtension::UnregisterCallbacks()
```

AST · строки 284–295

```
286 Если (ResolvedSceneColorCallbackHandle.IsValid())
288   Если (IRendererModule* RendererModule = FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName))
290     Вызывает RendererModule->GetResolvedSceneColorCallbacks().Remove(ResolvedSceneColorCallbackHandle)
293   Вызывает ResolvedSceneColorCallbackHandle.Reset()
```

<a id="sym-801354"></a>

## FDisplayClusterViewportManagerViewExtension::FDisplayClusterViewportManagerViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 19 · prototype

```
FDisplayClusterViewportManagerViewExtension::FDisplayClusterViewportManagerViewExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801339)

<a id="sym-801355"></a>

## FDisplayClusterViewportManagerViewExtension::~FDisplayClusterViewportManagerViewExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 20 · prototype

```
FDisplayClusterViewportManagerViewExtension::~FDisplayClusterViewportManagerViewExtension()
```

[Разбор связанной реализации](symbols-0802.md#sym-801340)

<a id="sym-801356"></a>

## FDisplayClusterViewportManagerViewExtension::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 24 · function

```
int32 FDisplayClusterViewportManagerViewExtension::GetPriority() const
```

AST · строки 24–27

```
26 Возвращает DISPLAYCLUSTER_SCENE_VIEW_EXTENSION_PRIORITY
```

<a id="sym-801357"></a>

## FDisplayClusterViewportManagerViewExtension::PreRenderView_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 29 · prototype

```
void FDisplayClusterViewportManagerViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0802.md#sym-801343)

<a id="sym-801358"></a>

## FDisplayClusterViewportManagerViewExtension::SubscribeToPostProcessingPass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 31 · prototype

```
void FDisplayClusterViewportManagerViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0802.md#sym-801344)

<a id="sym-801359"></a>

## FDisplayClusterViewportManagerViewExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 33 · prototype

```
bool FDisplayClusterViewportManagerViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801348)

<a id="sym-801360"></a>

## FDisplayClusterViewportManagerViewExtension::PreRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 35 · prototype

```
void FDisplayClusterViewportManagerViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0802.md#sym-801349)

<a id="sym-801361"></a>

## FDisplayClusterViewportManagerViewExtension::PostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 36 · prototype

```
void FDisplayClusterViewportManagerViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0802.md#sym-801350)

<a id="sym-801362"></a>

## FDisplayClusterViewportManagerViewExtension::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 40 · prototype

```
void FDisplayClusterViewportManagerViewExtension::Release_RenderThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801342)

Комментарий исходника

```
Release from render thread.
```

<a id="sym-801363"></a>

## FDisplayClusterViewportManagerViewExtension::OnResolvedSceneColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 50 · prototype

```
void FDisplayClusterViewportManagerViewExtension::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-0802.md#sym-801351)

Комментарий исходника

```
nDisplay VE Callback [subscribed to Renderer:ResolvedSceneColorCallbacks].

@param GraphBuilder   - RDG interface
@param SceneTextures  - Scene textures (SceneColor, Depth, etc)

@return - none
```

<a id="sym-801364"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 60 · prototype

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterFXAA_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0802.md#sym-801345)

Комментарий исходника

```
Callback OnPostProcessPassAfterFXAA.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources

@return - Screen pass texture
```

<a id="sym-801365"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterSSRInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 70 · prototype

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterSSRInput_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0802.md#sym-801346)

Комментарий исходника

```
Callback OnPostProcessPassAfterSSRInput.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources

@return - Screen pass texture
```

<a id="sym-801366"></a>

## FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 80 · prototype

```
FScreenPassTexture FDisplayClusterViewportManagerViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0802.md#sym-801347)

Комментарий исходника

```
Callback OnPostProcessPassAfterTonemap.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources

@return - Screen pass texture
```

<a id="sym-801367"></a>

## FDisplayClusterViewportManagerViewExtension::RegisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 83 · prototype

```
void FDisplayClusterViewportManagerViewExtension::RegisterCallbacks()
```

[Разбор связанной реализации](symbols-0802.md#sym-801352)

Комментарий исходника

```
Register callbacks to external modules (Renderer:ResolvedSceneColor).
```

<a id="sym-801368"></a>

## FDisplayClusterViewportManagerViewExtension::UnregisterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 86 · prototype

```
void FDisplayClusterViewportManagerViewExtension::UnregisterCallbacks()
```

[Разбор связанной реализации](symbols-0802.md#sym-801353)

Комментарий исходника

```
UnRegister callbacks to external modules (Renderer:ResolvedSceneColor).
```

<a id="sym-801369"></a>

## FDisplayClusterViewportManagerViewExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 89 · prototype

```
bool FDisplayClusterViewportManagerViewExtension::IsActive() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801341)

Комментарий исходника

```
Return true if the VE is safe to use.
```

<a id="sym-801370"></a>

## FDisplayClusterViewportManagerViewExtension::FViewportProxy::GetViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewExtension.h, строка 100 · function

```
FDisplayClusterViewportProxy * FDisplayClusterViewportManagerViewExtension::FViewportProxy::GetViewportProxy() const
```

AST · строки 100–103

```
102 Возвращает ViewportProxyWeakPtr.IsValid() ? ViewportProxyWeakPtr.Pin().Get() : nullptr
```

<a id="sym-801371"></a>

## FDisplayClusterViewportManagerViewPointExtension::FDisplayClusterViewportManagerViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.cpp, строка 11 · function

```
FDisplayClusterViewportManagerViewPointExtension::FDisplayClusterViewportManagerViewPointExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 11–14

```
12 Инициализирует — : FSceneViewExtensionBase(AutoRegister) , Configuration(InConfiguration)
14 Пустое тело функции.
```

<a id="sym-801372"></a>

## FDisplayClusterViewportManagerViewPointExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.cpp, строка 16 · function

```
bool FDisplayClusterViewportManagerViewPointExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

Возвращает результат IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–20

```
19 Возвращает IsActive()
```

<a id="sym-801373"></a>

## FDisplayClusterViewportManagerViewPointExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.cpp, строка 22 · function

```
bool FDisplayClusterViewportManagerViewPointExtension::IsActive() const
```

AST · строки 22–25

```
24 Возвращает Configuration->GetViewportManager() != nullptr && CurrentStereoViewIndex != INDEX_NONE
```

<a id="sym-801374"></a>

## FDisplayClusterViewportManagerViewPointExtension::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.cpp, строка 27 · function

```
void FDisplayClusterViewportManagerViewPointExtension::SetupViewPoint(APlayerController * Player,FMinimalViewInfo & InOutViewInfo)
```

AST · строки 27–34

```
29 Объявляет — uint32 ContextNum = 0;
30 Если (IDisplayClusterViewport* DCViewport = IsActive() ? Configuration->GetViewportManager()->FindViewport(CurrentStereoViewIndex, &ContextNum) : nullptr)
32   Вызывает DCViewport->SetupViewPoint(ContextNum, InOutViewInfo)
```

<a id="sym-801375"></a>

## FDisplayClusterViewportManagerViewPointExtension::SetupView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.cpp, строка 36 · function

```
void FDisplayClusterViewportManagerViewPointExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 36–52

```
38 Объявляет — uint32 ContextNum = 0;
39 Если (IDisplayClusterViewport* DCViewport = IsActive() ? Configuration->GetViewportManager()->FindViewport(CurrentStereoViewIndex, &ContextNum) : nullptr)
41   Объявляет — UWorld* CurrentWorld = InViewFamily.Scene ? InViewFamily.Scene->GetWorld() : nullptr;
42   Если (!CurrentWorld)
44     Записывает в CurrentWorld значение Configuration->GetCurrentWorld()
46   Если (CurrentWorld)
49     Вызывает DCViewport->SetupSceneView(ContextNum, CurrentWorld, InViewFamily, InView)
```

<a id="sym-801376"></a>

## FDisplayClusterViewportManagerViewPointExtension::FDisplayClusterViewportManagerViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 16 · prototype

```
FDisplayClusterViewportManagerViewPointExtension::FDisplayClusterViewportManagerViewPointExtension(const FAutoRegister & AutoRegister,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801371)

<a id="sym-801377"></a>

## FDisplayClusterViewportManagerViewPointExtension::~FDisplayClusterViewportManagerViewPointExtension

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 17 · prototype

```
FDisplayClusterViewportManagerViewPointExtension::~FDisplayClusterViewportManagerViewPointExtension()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801378"></a>

## FDisplayClusterViewportManagerViewPointExtension::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 21 · prototype

```
void FDisplayClusterViewportManagerViewPointExtension::SetupViewPoint(APlayerController * Player,FMinimalViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0802.md#sym-801374)

Комментарий исходника

```
~ Begin ISceneViewExtension interface
```

<a id="sym-801379"></a>

## FDisplayClusterViewportManagerViewPointExtension::SetupView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 22 · prototype

```
void FDisplayClusterViewportManagerViewPointExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0802.md#sym-801375)

<a id="sym-801380"></a>

## FDisplayClusterViewportManagerViewPointExtension::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 24 · function

```
int32 FDisplayClusterViewportManagerViewPointExtension::GetPriority() const
```

AST · строки 24–24

```
24 Возвращает DISPLAYCLUSTER_SCENE_VIEWPOINT_EXTENSION_PRIORITY
```

<a id="sym-801381"></a>

## FDisplayClusterViewportManagerViewPointExtension::SetCurrentStereoViewIndex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 31 · function

```
void FDisplayClusterViewportManagerViewPointExtension::SetCurrentStereoViewIndex(const int32 InStereoViewIndex)
```

Выполняет присваивание CurrentStereoViewIndex из InStereoViewIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в CurrentStereoViewIndex значение InStereoViewIndex
```

<a id="sym-801382"></a>

## FDisplayClusterViewportManagerViewPointExtension::IsActiveThisFrame_Internal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 37 · prototype

```
bool FDisplayClusterViewportManagerViewPointExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801372)

<a id="sym-801383"></a>

## FDisplayClusterViewportManagerViewPointExtension::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportManagerViewPointExtension.h, строка 41 · prototype

```
bool FDisplayClusterViewportManagerViewPointExtension::IsActive() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801373)

Комментарий исходника

```
True, if VE can be used at the moment.
```

<a id="sym-801384"></a>

## UE::DisplayCluster::ViewportProxy::GetEyeAdaptationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 37 · function

```
FDisplayClusterViewport_EyeAdaptationData UE::DisplayCluster::ViewportProxy::GetEyeAdaptationData(const FSceneView & InSceneView)
```

AST · строки 37–47

```
40 Объявляет — FDisplayClusterViewport_EyeAdaptationData OutEyeAdaptationData;
41 Если (InSceneView.HasEyeAdaptationViewState())
43   Записывает в OutEyeAdaptationData.LastAverageSceneLuminance значение InSceneView.GetLastAverageSceneLuminance()
46 Возвращает OutEyeAdaptationData
```

<a id="sym-801385"></a>

## FDisplayClusterViewportProxy::GetShadersAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 51 · function

```
IDisplayClusterShaders & FDisplayClusterViewportProxy::GetShadersAPI()
```

Границы Ctags · строки 51–56

```
53 Объявляет — static IDisplayClusterShaders& ShadersAPISingleton = IDisplayClusterShaders::Get();
55 Возвращает ShadersAPISingleton
```

<a id="sym-801386"></a>

## FDisplayClusterViewportProxy::FDisplayClusterViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 59 · function

```
FDisplayClusterViewportProxy::FDisplayClusterViewportProxy(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FString & InViewportId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

AST · строки 59–74

```
65 Инициализирует — : ConfigurationProxy(InConfiguration->Proxy) , ViewportBaseId(InViewportBaseId) , ViewportFlags(InViewportFlags) , ViewportId(InViewportId) , ClusterNodeId(InConfiguration->GetClusterNodeId()) , ProjectionPolicy(InProjectionPolicy) , Contexts(CurrentFrameData.Contexts)
73 Вызывает check(ProjectionPolicy.IsValid())
```

<a id="sym-801387"></a>

## FDisplayClusterViewportProxy::~FDisplayClusterViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 76 · function

```
FDisplayClusterViewportProxy::~FDisplayClusterViewportProxy()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-801388"></a>

## FDisplayClusterViewportProxy::UpdateViewportProxyData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 79 · function

```
void FDisplayClusterViewportProxy::UpdateViewportProxyData_RenderThread(const FDisplayClusterViewportProxyData & InViewportProxyData)
```

AST · строки 79–130

```
81 Записывает в OpenColorIO значение InViewportProxyData.OpenColorIO
83 Записывает в DisplayDeviceProxy значение InViewportProxyData.DisplayDeviceProxy
85 Записывает в OverscanRuntimeSettings значение InViewportProxyData.OverscanRuntimeSettings
87 Записывает в RemapMesh значение InViewportProxyData.RemapMesh
89 Записывает в RenderSettings значение InViewportProxyData.RenderSettings
91 Вызывает RenderSettingsICVFX.SetParameters(InViewportProxyData.RenderSettingsICVFX)
92 Вызывает PostRenderSettings.SetParameters(InViewportProxyData.PostRenderSettings)
94 Записывает в ProjectionPolicy значение InViewportProxyData.ProjectionPolicy
99 Объявляет — uint32 CurrentFrameNumber = InViewportProxyData.CurrentFrameData.FrameNumber;
100 Если (CurrentFrameData.FrameNumber != CurrentFrameNumber)
102   Записывает в PreviousFrameData значение CurrentFrameData
106 Записывает в CurrentFrameData значение InViewportProxyData.CurrentFrameData
110 Если (!CapturedRenderThreadData.IsEmpty())
112   Перебор — for (FDisplayClusterViewport_Context& ContextIt : Contexts)
114     Если (const FDisplayClusterViewport_Context::FRenderThreadData* CaptureData = CapturedRenderThreadData.Find(ContextIt.ContextNum))
116       Записывает в ContextIt.RenderThreadData значение *CaptureData
120   Вызывает CapturedRenderThreadData.Reset()
125 Записывает в Resources значение InViewportProxyData.Resources
126 Записывает в ViewStates значение InViewportProxyData.ViewStates
129 Вызывает TransientRHIOverrides.Reset()
```

<a id="sym-801389"></a>

## FDisplayClusterViewportProxy::GetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 133 · function

```
bool FDisplayClusterViewportProxy::GetResources_RenderThread(const EDisplayClusterViewportResourceType InExtResourceType,TArray<FRHITexture * > & OutResources) const
```

AST · строки 133–142

```
136 Если (GetResourcesOverride_RenderThread(InExtResourceType, OutResources))
138   Возвращает true
141 Возвращает ImplGetResources_RenderThread(InExtResourceType, OutResources, false)
```

<a id="sym-801390"></a>

## FDisplayClusterViewportProxy::GetRenderingViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 144 · function

```
const FDisplayClusterViewportProxy & FDisplayClusterViewportProxy::GetRenderingViewportProxy() const
```

Границы Ctags · строки 144–157

```
146 Если (RenderSettings.GetViewportOverrideMode() != EDisplayClusterViewportOverrideMode::None)
148   Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = ConfigurationProxy->GetViewportManagerProxyImpl())
150     Если (FDisplayClusterViewportProxy const* OverrideViewportProxy = ViewportManagerProxy->ImplFindViewportProxy_RenderThread(RenderSettings.GetViewportOverrideId()))
152       Возвращает *OverrideViewportProxy
156 Возвращает *this
```

<a id="sym-801391"></a>

## FDisplayClusterViewportProxy::IsPostProcessDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 159 · function

```
bool FDisplayClusterViewportProxy::IsPostProcessDisabled() const
```

AST · строки 159–172

```
161 Если (ConfigurationProxy->GetRenderFrameSettings().IsPostProcessDisabled())
163   Возвращает true
166 Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard | EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::Chromakey))
168   Возвращает true
171 Возвращает false
```

<a id="sym-801392"></a>

## FDisplayClusterViewportProxy::GetOpenColorIOMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 174 · function

```
EDisplayClusterViewportOpenColorIOMode FDisplayClusterViewportProxy::GetOpenColorIOMode() const
```

AST · строки 174–189

```
176 Если (OpenColorIO.IsValid() && OpenColorIO->IsValid_RenderThread())
178   Если (IsPostProcessDisabled())
181     Возвращает EDisplayClusterViewportOpenColorIOMode::Resolved
185   Возвращает EDisplayClusterViewportOpenColorIOMode::PostProcess
188 Возвращает EDisplayClusterViewportOpenColorIOMode::None
```

<a id="sym-801393"></a>

## FDisplayClusterViewportProxy::PostResolveViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 191 · function

```
void FDisplayClusterViewportProxy::PostResolveViewport_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 191–198

```
194 Вызывает ResolveResources_RenderThread(RHICmdList, EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource, EDisplayClusterViewportResourceType::OutputTargetableResource)
197 Вызывает ImplViewportRemap_RenderThread(RHICmdList)
```

<a id="sym-801394"></a>

## FDisplayClusterViewportProxy::ImplViewportRemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 200 · function

```
void FDisplayClusterViewportProxy::ImplViewportRemap_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 200–234

```
203 Если (ConfigurationProxy->IsPreviewRendering_RenderThread())
205   Завершает вызов без значения
208 Если (RemapMesh.IsValid())
210   Объявляет — const IDisplayClusterRender_MeshComponentProxy* MeshProxy = RemapMesh->GetMeshComponentProxy_RenderThread();
211   Если (MeshProxy!=nullptr && MeshProxy->IsEnabled_RenderThread())
213     Если (Resources[EDisplayClusterViewportResource::AdditionalFrameTargetableResources].Num() != Resources[EDisplayClusterViewportResource::OutputFrameTargetableResources].Num())
216       Завершает вызов без значения
219     Цикл — for (int32 ContextIt = 0; ContextIt < Resources[EDisplayClusterViewportResource::AdditionalFrameTargetableResources].Num(); ContextIt++)
221       Объявляет — const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& Src = Resources[EDisplayClusterViewportResource::AdditionalFrameTargetableResources][ContextIt];
222       Объявляет — const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& Dst = Resources[EDisplayClusterViewportResource::OutputFrameTargetableResources][ContextIt];
224       Объявляет — FRHITexture* Input = Src.IsValid() ? Src->GetViewportResourceRHI_RenderThread() : nullptr;
225       Объявляет — FRHITexture* Output = Dst.IsValid() ? Dst->GetViewportResourceRHI_RenderThread() : nullptr;
227       Если (Input && Output)
229         Вызывает GetShadersAPI().RenderPostprocess_OutputRemap(RHICmdList, Input, Output, *MeshProxy)
```

<a id="sym-801395"></a>

## FDisplayClusterViewportProxy::SetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 236 · function

```
bool FDisplayClusterViewportProxy::SetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,const TArray<FRHITexture * > & InResources,const TArray<FIntRect> * InOptRects) const
```

AST · строки 236–275

```
239 Если (InResources.IsEmpty())
241   Вызывает TransientRHIOverrides.Remove(InResourceType)
243   Возвращает true
246 Объявляет — TArray<FResourceWithRect> OverridenResourcesWithRects;
251 Перебор — for(const FDisplayClusterViewport_Context& ContextIt : Contexts)
253   Объявляет — const uint32 ContextNum = ContextIt.ContextNum;
255   Если (!InResources.IsValidIndex(ContextNum) || !InResources[ContextNum])
257     Возвращает false
260   Объявляет — FResourceWithRect ContextResource;
261   Записывает в ContextResource.Texture значение InResources[ContextNum]
264   Записывает в ContextResource.Rect значение InOptRects && InOptRects->IsValidIndex(ContextNum) && !(*InOptRects)[ContextNum].IsEmpty() ? (*InOptRects)[ContextNum] : FIntRect(FIntPoint::ZeroValue, ContextResource.Texture->GetDesc().Extent)
268   Вызывает OverridenResourcesWithRects.Add(ContextResource)
272 Вызывает TransientRHIOverrides.Emplace(InResourceType, OverridenResourcesWithRects)
274 Возвращает true
```

<a id="sym-801396"></a>

## FDisplayClusterViewportProxy::GetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 277 · function

```
bool FDisplayClusterViewportProxy::GetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> * OutOptRects) const
```

AST · строки 277–314

```
279 Объявляет — const TArray<FResourceWithRect>* Overrides = TransientRHIOverrides.Find(InResourceType);
280 Если (!Overrides || Overrides->IsEmpty())
282   Возвращает false
286 Вызывает OutResources.Empty()
288 Если (OutOptRects)
290   Вызывает OutOptRects->Empty()
293 Перебор — for(const FResourceWithRect& ResourceIt : *Overrides)
296   Если (!ResourceIt.Texture)
298     Вызывает OutResources.Empty()
299     Если (OutOptRects)
301       Вызывает OutOptRects->Empty()
303     Возвращает false
306   Вызывает OutResources.Add(ResourceIt.Texture)
307   Если (OutOptRects)
309     Вызывает OutOptRects->Add(ResourceIt.Rect)
313 Возвращает true
```

<a id="sym-801397"></a>

## FDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 316 · function

```
bool FDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread(const EDisplayClusterViewportResourceType InExtResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> & OutResourceRects) const
```

AST · строки 316–325

```
319 Если (GetResourcesOverride_RenderThread(InExtResourceType, OutResources, &OutResourceRects))
321   Возвращает true
324 Возвращает ImplGetResourcesWithRects_RenderThread(InExtResourceType, OutResources, OutResourceRects, false)
```

<a id="sym-801398"></a>

## FDisplayClusterViewportProxy::UpdateDeferredResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 327 · function

```
void FDisplayClusterViewportProxy::UpdateDeferredResources(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 327–428

```
329 Вызывает check(IsInRenderingThread())
331 Если (RenderSettings.bFreezeRendering || RenderSettings.bSkipRendering)
334   Завершает вызов без значения
338 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
340   Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = ConfigurationProxy->GetViewportManagerProxyImpl())
342     Если (FDisplayClusterViewportProxy const* SourceViewportProxy = ViewportManagerProxy->ImplFindViewportProxy_RenderThread(RenderSettings.TileSettings.GetSourceViewportId()))
345       Вызывает ImplResolveTileResource_RenderThread(RHICmdList, SourceViewportProxy)
351   Завершает вызов без значения
354 Выбор ветви — switch (RenderSettings.GetViewportOverrideMode())
356   Ветка EDisplayClusterViewportOverrideMode::All
357   Ветка EDisplayClusterViewportOverrideMode::InternalViewportResources
359     Завершает вызов без значения
361   Ветка default
362     Выходит из ближайшего цикла или switch — break;
365 Объявляет — const FDisplayClusterViewportProxy& SourceViewportProxy = GetRenderingViewportProxy();
366 Если (!SourceViewportProxy.IsInputRenderTargetResourceExists())
369   Завершает вызов без значения
372 Объявляет — EDisplayClusterViewportResourceType SrcResourceType = EDisplayClusterViewportResourceType::InternalRenderTargetResource;
375 Если (ProjectionPolicy.IsValid() && ProjectionPolicy->ResolveInternalRenderTargetResource_RenderThread(RHICmdList, this, &SourceViewportProxy))
377   Записывает в SrcResourceType значение EDisplayClusterViewportResourceType::InputShaderResource
380 Если (GetOpenColorIOMode() == EDisplayClusterViewportOpenColorIOMode::Resolved)
384   Вызывает OpenColorIO->AddPass_RenderThread( FDisplayClusterShadersTextureUtilsSettings(), GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList) ->SetInput(&SourceViewportProxy, SrcResourceType) ->SetOutput(this, EDisplayClusterViewportResourceType::InputShaderResource))
390 Иначе
393   Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList) ->SetInput(&SourceViewportProxy, SrcResourceType) ->SetOutput(this, EDisplayClusterViewportResourceType::InputShaderResource) ->Resolve()
400 Если (PostRenderSettings.PostprocessBlur.IsEnabled())
402   Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList) ->SetOutput(this, EDisplayClusterViewportResourceType::InputShaderResource) ->ForEachContextByPredicate(EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput, [&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { GetShadersAPI().RenderPostprocess_Blur(RHICmdList, Input.TextureRHI, Output.TextureRHI, PostRenderSettings.PostprocessBlur); })
414 Если (PostRenderSettings.GenerateMips.IsEnabled())
416   Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList) ->SetInput(&SourceViewportProxy, EDisplayClusterViewportResourceType::InputShaderResource) ->SetOutput(this, EDisplayClusterViewportResourceType::MipsShaderResource) ->Resolve() // Copy `Input`->`Mips` ->ForEachContextByPredicate([&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { // Generate mips GetShadersAPI().GenerateMips(RHICmdList, Output.TextureRHI, PostRenderSettings.GenerateMips); })
```

<a id="sym-801399"></a>

## FDisplayClusterViewportProxy::UpdateDeferredResources::__anondd1ec7b60102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 408 · function

```
FDisplayClusterViewportProxy::UpdateDeferredResources::__anondd1ec7b60102( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 408–410

```
405 Захват лямбды — [&]
409 Вызывает GetShadersAPI().RenderPostprocess_Blur(RHICmdList, Input.TextureRHI, Output.TextureRHI, PostRenderSettings.PostprocessBlur)
```

<a id="sym-801400"></a>

## FDisplayClusterViewportProxy::UpdateDeferredResources::__anondd1ec7b60202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 423 · function

```
FDisplayClusterViewportProxy::UpdateDeferredResources::__anondd1ec7b60202( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 423–426

```
420 Захват лямбды — [&]
425 Вызывает GetShadersAPI().GenerateMips(RHICmdList, Output.TextureRHI, PostRenderSettings.GenerateMips)
```

<a id="sym-801401"></a>

## FDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 431 · function

```
bool FDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,const EDisplayClusterViewportResourceType InExtResourceType,const EDisplayClusterViewportResourceType OutExtResourceType,const int32 InContextNum) const
```

Возвращает результат ImplResolveResources_RenderThread с аргументами RHICmdList, this, InExtResourceType, OutExtResourceType, InContextNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает ImplResolveResources_RenderThread(RHICmdList, this, InExtResourceType, OutExtResourceType, InContextNum)
```

<a id="sym-801402"></a>

## FDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 436 · function

```
bool FDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,IDisplayClusterViewportProxy * InputResourceViewportProxy,const EDisplayClusterViewportResourceType InExtResourceType,const EDisplayClusterViewportResourceType OutExtResourceType,const int32 InContextNum) const
```

AST · строки 436–441

```
438 Объявляет — const FDisplayClusterViewportProxy* SourceProxy = static_cast<FDisplayClusterViewportProxy*>(InputResourceViewportProxy);
440 Возвращает ImplResolveResources_RenderThread(RHICmdList, SourceProxy , InExtResourceType, OutExtResourceType, InContextNum)
```

<a id="sym-801403"></a>

## FDisplayClusterViewportProxy::OnResolvedSceneColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 443 · function

```
void FDisplayClusterViewportProxy::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FDisplayClusterViewportProxy_Context & InProxyContext)
```

AST · строки 443–467

```
445 Объявляет — const uint32 InContextNum = InProxyContext.ContextNum;
446 Если (ShouldUseAlphaChannel_RenderThread())
448   Выбор ветви — switch (ConfigurationProxy->GetRenderFrameSettings().AlphaChannelCaptureMode)
450     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::FXAA
451     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::Copy
452     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::CopyAA
454       Объявляет — const FIntRect SrcRect = GetResourceRect_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetResource, InContextNum);
456       Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(GraphBuilder) ->SetInput({ SceneTextures.Color.Resolve, SrcRect }, InContextNum) ->SetOutput(this, EDisplayClusterViewportResourceType::InputShaderResource, InContextNum) ->Resolve(EColorWriteMask::CW_ALPHA)
461       Выходит из ближайшего цикла или switch — break;
463     Ветка default
464       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801404"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterSSRInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 469 · function

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterSSRInput_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

AST · строки 469–483

```
471 Объявляет — FScreenPassTexture OutScreenPassTexture = Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder);
472 Если (OutScreenPassTexture.IsValid())
475   Объявляет — const FIntRect SrcRect = GetResourceRect_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetResource, ContextNum);
476   Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(GraphBuilder) ->SetInput({ OutScreenPassTexture.Texture, SrcRect }, ContextNum) ->SetOutput(this, EDisplayClusterViewportResourceType::InputShaderResource, ContextNum) ->Resolve(EColorWriteMask::CW_ALPHA)
482 Возвращает OutScreenPassTexture
```

<a id="sym-801405"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 485 · function

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterFXAA_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

AST · строки 485–500

```
487 Объявляет — FScreenPassTexture OutScreenPassTexture = Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder);
488 Если (OutScreenPassTexture.IsValid())
492   Объявляет — const FIntRect DestRect = GetResourceRect_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetResource, ContextNum);
493   Вызывает GetShadersAPI().CreateTextureUtils_RenderThread(GraphBuilder) ->SetInput(this, EDisplayClusterViewportResourceType::InputShaderResource, ContextNum) ->SetOutput({ OutScreenPassTexture.Texture, DestRect }, ContextNum) ->Resolve(EColorWriteMask::CW_ALPHA)
499 Возвращает OutScreenPassTexture
```

<a id="sym-801406"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 502 · function

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

AST · строки 502–515

```
505 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTonemapPass_RenderThread().Broadcast(GraphBuilder, this, View, Inputs, ContextNum)
508 Если (GetOpenColorIOMode() == EDisplayClusterViewportOpenColorIOMode::PostProcess)
511   Возвращает OpenColorIO->PostProcessPassAfterTonemap_RenderThread(GraphBuilder, GetResourceColorEncoding_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetResource), View, Inputs)
514 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-801407"></a>

## FDisplayClusterViewportProxy::GetEffectiveRenderThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 517 · function

```
const FDisplayClusterViewport_Context::FRenderThreadData & FDisplayClusterViewportProxy::GetEffectiveRenderThreadData(const int32 InContextNum) const
```

Границы Ctags · строки 517–536

```
521 Если (CapturedRenderThreadData.Contains(InContextNum))
523   Возвращает CapturedRenderThreadData[InContextNum]
527 Если (Contexts.IsValidIndex(InContextNum))
529   Возвращает Contexts[InContextNum].RenderThreadData
533 Объявляет — static const FDisplayClusterViewport_Context::FRenderThreadData UndefinedRenderThreadData;
535 Возвращает UndefinedRenderThreadData
```

<a id="sym-801408"></a>

## FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 538 · function

```
void FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily,const FSceneView & InSceneView,const FDisplayClusterViewportProxy_Context & InProxyContext)
```

AST · строки 538–618

```
540 Объявляет — const uint32 InContextNum = InProxyContext.ContextNum;
543 Объявляет — FDisplayClusterViewport_Context::FRenderThreadData ContextData;
545 Ветка препроцессора — #if WITH_MGPU
547   Объявляет — const uint32 GPUIndex = InSceneView.GPUMask.GetFirstIndex();
548   Записывает в ContextData.GPUIndex значение (GPUIndex < GNumExplicitGPUsForRendering) ? GPUIndex : -1
551 Записывает в ContextData.EngineDisplayGamma значение InSceneView.Family->RenderTarget->GetDisplayGamma()
552 Записывает в ContextData.EngineShowFlags значение InSceneView.Family->EngineShowFlags
553 Записывает в ContextData.FrameNumber значение InSceneView.Family->FrameNumber
556 Записывает в ContextData.EyeAdaptationData значение UE::DisplayCluster::ViewportProxy::GetEyeAdaptationData(InSceneView)
558 Вызывает CapturedRenderThreadData.Emplace(InContextNum, ContextData)
562 Вызывает FDisplayClusterGuiLayerController::Get().ProcessPostRenderViewFamily_RenderThread(GraphBuilder, InViewFamily, this)
564 Если (!InProxyContext.ViewFamilyProfileDescription.IsEmpty())
566   Объявляет — static IDisplayClusterCallbacks& DCCallbacksAPI = IDisplayCluster::Get().GetCallbacks();
567   Если (DCCallbacksAPI.OnDisplayClusterPostRenderViewFamily_RenderThread().IsBound())
570     Вызывает DCCallbacksAPI.OnDisplayClusterPostRenderViewFamily_RenderThread().Broadcast(GraphBuilder, InViewFamily, this)
574 Если (ShouldUseAlphaChannel_RenderThread())
576   Объявляет — const EDisplayClusterRenderFrameAlphaChannelCaptureMode AlphaChannelCaptureMode = ConfigurationProxy->GetRenderFrameSettings().AlphaChannelCaptureMode;
577   Выбор ветви — switch (AlphaChannelCaptureMode)
579     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::Copy
580     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::CopyAA
581     Ветка EDisplayClusterRenderFrameAlphaChannelCaptureMode::FXAA
584       Объявляет — TSharedRef<IDisplayClusterShadersTextureUtils> Resolver = GetShadersAPI().CreateTextureUtils_RenderThread(GraphBuilder) ->SetInput(this, EDisplayClusterViewportResourceType::InputShaderResource, InContextNum) ->SetOutput(this, EDisplayClusterViewportResourceType::InternalRenderTargetResource, InContextNum) ->Resolve(EColorWriteMask::CW_ALPHA);
589       Объявляет — EFXAAQuality FXAAQuality = EFXAAQuality::Q0;
590       Если (AlphaChannelCaptureMode == EDisplayClusterRenderFrameAlphaChannelCaptureMode::FXAA && ShouldApplyFXAA_RenderThread(FXAAQuality))
593         Вызывает Resolver ->ForEachContextByPredicate([&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { // RenderPass 2: Do FXAA with 'InternalRenderTargetResource' as input FFXAAInputs PassInputs; PassInputs.SceneColor = Output.ToScreenPassTexture(); PassInputs.Quality = FXAAQuality; FScreenPassTexture FXAAColorTexture = AddFXAAPass(GraphBuilder, InSceneView, PassInputs); // RenderPass 3: Copy FXAA result(RGB) back to the 'InternalRenderTargetResource' Resolver->ResolveTextureContext( EColorWriteMask::CW_RGB, { {FXAAColorTexture}, Output.ColorEncoding }, Output); })
612       Выходит из ближайшего цикла или switch — break;
614     Ветка default
615       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801409"></a>

## FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread::__anondd1ec7b60302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 597 · function

```
FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread::__anondd1ec7b60302( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 597–609

```
594 Захват лямбды — [&]
599 Объявляет — FFXAAInputs PassInputs;
600 Записывает в PassInputs.SceneColor значение Output.ToScreenPassTexture()
601 Записывает в PassInputs.Quality значение FXAAQuality
602 Объявляет — FScreenPassTexture FXAAColorTexture = AddFXAAPass(GraphBuilder, InSceneView, PassInputs);
605 Вызывает Resolver->ResolveTextureContext( EColorWriteMask::CW_RGB, { {FXAAColorTexture}, Output.ColorEncoding }, Output)
```

<a id="sym-801410"></a>

## FDisplayClusterViewportProxy::ReleaseAllResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 620 · function

```
void FDisplayClusterViewportProxy::ReleaseAllResources_RenderThread()
```

AST · строки 620–627

```
623 Вызывает Resources.ReleaseAllResources()
626 Вызывает ViewStates.Reset()
```

<a id="sym-801411"></a>

## FDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.cpp, строка 629 · function

```
FDisplayClusterColorEncoding FDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread(const EDisplayClusterViewportResourceType InResourceType) const
```

AST · строки 629–701

```
631 Объявляет — const EDisplayClusterViewportResourceType ResourceType = GetResourceType_RenderThread(InResourceType);
632 Выбор ветви — switch (ResourceType)
634   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
635   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
637     Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard | EDisplayClusterViewportRuntimeICVFXFlags::Lightcard))
641       Возвращает { EDisplayClusterColorEncoding::Linear, EDisplayClusterColorPremultiply::InvertPremultiply }
644     Если (!Contexts.IsEmpty())
647       Объявляет — const FEngineShowFlags& EngineShowFlags = Contexts[0].RenderThreadData.EngineShowFlags;
648       Если (EngineShowFlags.Tonemapper == 0 || EngineShowFlags.PostProcessing == 0)
650         Возвращает { EDisplayClusterColorEncoding::Linear }
653       Объявляет — const float DefaultDisplayGamma = UTextureRenderTarget::GetDefaultDisplayGamma();
654       Объявляет — const float DisplayGamma = GetEffectiveRenderThreadData(0).EngineDisplayGamma;
655       Если (FMath::IsNearlyEqual(DisplayGamma, DefaultDisplayGamma))
657         Возвращает { EDisplayClusterColorEncoding::Gamma }
661       Возвращает { DisplayGamma }
664     Выходит из ближайшего цикла или switch — break;
667   Ветка EDisplayClusterViewportResourceType::OutputPreviewTargetableResource
668     Если (ConfigurationProxy->GetRenderFrameSettings().ShouldUseHoldout())
671       Возвращает { EDisplayClusterColorEncoding::Linear }
673     Выходит из ближайшего цикла или switch — break;
675   Ветка default
676     Выходит из ближайшего цикла или switch — break;
679 Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard | EDisplayClusterViewportRuntimeICVFXFlags::Lightcard))
682   Возвращает { EDisplayClusterColorEncoding::Gamma, EDisplayClusterColorPremultiply::InvertPremultiply }
685 Если (IsPostProcessDisabled())
687   Возвращает { EDisplayClusterColorEncoding::Linear }
690 Если (!Contexts.IsEmpty())
692   Объявляет — const float DefaultDisplayGamma = UTextureRenderTarget::GetDefaultDisplayGamma();
693   Объявляет — const float DisplayGamma = GetEffectiveRenderThreadData(0).EngineDisplayGamma;
694   Если (!FMath::IsNearlyEqual(DisplayGamma, DefaultDisplayGamma))
696     Возвращает { DisplayGamma }
700 Возвращает { EDisplayClusterColorEncoding::Gamma }
```

<a id="sym-801412"></a>

## FDisplayClusterViewportProxy::FDisplayClusterViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 63 · prototype

```
FDisplayClusterViewportProxy::FDisplayClusterViewportProxy(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FString & InViewportId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801386)

Комментарий исходника

```
Creates a viewport proxy instance.

@param InConfiguration    Viewport configuration object (thread-safe).
@param InViewportBaseId   The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags    Usage type of the viewport (e.g. InCamera, Chromakey, LightCard).
@param InViewportId       A viewport name string unique within the cluster.
@param InProjectionPolicy Projection policy assigned to the viewport
                          (defines how the scene is projected/rendered).
```

<a id="sym-801413"></a>

## FDisplayClusterViewportProxy::~FDisplayClusterViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 70 · prototype

```
FDisplayClusterViewportProxy::~FDisplayClusterViewportProxy()
```

[Разбор связанной реализации](symbols-0802.md#sym-801387)

<a id="sym-801414"></a>

## FDisplayClusterViewportProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 74 · function

```
TSharedPtr<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewportProxy::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает AsShared()
```

<a id="sym-801415"></a>

## FDisplayClusterViewportProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 79 · function

```
TSharedPtr<const IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewportProxy::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает AsShared()
```

<a id="sym-801416"></a>

## FDisplayClusterViewportProxy::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 84 · function

```
TSharedRef<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewportProxy::ToSharedRef()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает AsShared()
```

<a id="sym-801417"></a>

## FDisplayClusterViewportProxy::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 89 · function

```
TSharedRef<const IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewportProxy::ToSharedRef() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает AsShared()
```

<a id="sym-801418"></a>

## FDisplayClusterViewportProxy::GetConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 94 · function

```
const IDisplayClusterViewportConfigurationProxy & FDisplayClusterViewportProxy::GetConfigurationProxy() const
```

Границы Ctags · строки 94–97

```
96 Возвращает *ConfigurationProxy
```

<a id="sym-801419"></a>

## FDisplayClusterViewportProxy::GetViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 99 · function

```
EDisplayClusterViewportFlags FDisplayClusterViewportProxy::GetViewportFlags() const
```

AST · строки 99–102

```
101 Возвращает ViewportFlags
```

<a id="sym-801420"></a>

## FDisplayClusterViewportProxy::GetBaseId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 104 · function

```
FString FDisplayClusterViewportProxy::GetBaseId() const
```

AST · строки 104–107

```
106 Возвращает ViewportBaseId
```

<a id="sym-801421"></a>

## FDisplayClusterViewportProxy::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 109 · function

```
FString FDisplayClusterViewportProxy::GetId() const
```

AST · строки 109–113

```
111 Вызывает check(IsInRenderingThread())
112 Возвращает ViewportId
```

<a id="sym-801422"></a>

## FDisplayClusterViewportProxy::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 115 · function

```
FString FDisplayClusterViewportProxy::GetClusterNodeId() const
```

AST · строки 115–119

```
117 Вызывает check(IsInRenderingThread())
118 Возвращает ClusterNodeId
```

<a id="sym-801423"></a>

## FDisplayClusterViewportProxy::GetRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 121 · function

```
const FDisplayClusterViewport_RenderSettings & FDisplayClusterViewportProxy::GetRenderSettings_RenderThread() const
```

Границы Ctags · строки 121–125

```
123 Вызывает check(IsInRenderingThread())
124 Возвращает RenderSettings
```

<a id="sym-801424"></a>

## FDisplayClusterViewportProxy::GetRenderSettingsICVFX_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 127 · function

```
const FDisplayClusterViewport_RenderSettingsICVFX & FDisplayClusterViewportProxy::GetRenderSettingsICVFX_RenderThread() const
```

Границы Ctags · строки 127–131

```
129 Вызывает check(IsInRenderingThread())
130 Возвращает RenderSettingsICVFX
```

<a id="sym-801425"></a>

## FDisplayClusterViewportProxy::GetPostRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 133 · function

```
const FDisplayClusterViewport_PostRenderSettings & FDisplayClusterViewportProxy::GetPostRenderSettings_RenderThread() const
```

Границы Ctags · строки 133–137

```
135 Вызывает check(IsInRenderingThread())
136 Возвращает PostRenderSettings
```

<a id="sym-801426"></a>

## FDisplayClusterViewportProxy::GetProjectionPolicy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 139 · function

```
const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & FDisplayClusterViewportProxy::GetProjectionPolicy_RenderThread() const
```

Границы Ctags · строки 139–143

```
141 Вызывает check(IsInRenderingThread())
142 Возвращает ProjectionPolicy
```

<a id="sym-801427"></a>

## FDisplayClusterViewportProxy::GetContexts_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 145 · function

```
const TArray<FDisplayClusterViewport_Context> & FDisplayClusterViewportProxy::GetContexts_RenderThread() const
```

Границы Ctags · строки 145–149

```
147 Вызывает check(IsInRenderingThread())
148 Возвращает Contexts
```

<a id="sym-801428"></a>

## FDisplayClusterViewportProxy::GetFrameData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 151 · function

```
const FDisplayClusterViewportFrameData & FDisplayClusterViewportProxy::GetFrameData_RenderThread() const
```

Границы Ctags · строки 151–155

```
153 Вызывает check(IsInRenderingThread())
154 Возвращает CurrentFrameData
```

<a id="sym-801429"></a>

## FDisplayClusterViewportProxy::GetPrevFrameData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 157 · function

```
const FDisplayClusterViewportFrameData & FDisplayClusterViewportProxy::GetPrevFrameData_RenderThread() const
```

Границы Ctags · строки 157–161

```
159 Вызывает check(IsInRenderingThread())
160 Возвращает PreviousFrameData
```

<a id="sym-801430"></a>

## FDisplayClusterViewportProxy::SetRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 163 · function

```
void FDisplayClusterViewportProxy::SetRenderSettings_RenderThread(const FDisplayClusterViewport_RenderSettings & InRenderSettings) const
```

AST · строки 163–167

```
165 Вызывает check(IsInRenderingThread())
166 Записывает в RenderSettings значение InRenderSettings
```

<a id="sym-801431"></a>

## FDisplayClusterViewportProxy::SetContexts_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 169 · function

```
void FDisplayClusterViewportProxy::SetContexts_RenderThread(const TArray<FDisplayClusterViewport_Context> & InContexts) const
```

AST · строки 169–174

```
171 Вызывает check(IsInRenderingThread())
172 Вызывает Contexts.Empty()
173 Вызывает Contexts.Append(InContexts)
```

<a id="sym-801432"></a>

## FDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 176 · prototype

```
FDisplayClusterColorEncoding FDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread(const EDisplayClusterViewportResourceType InResourceType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801411)

<a id="sym-801433"></a>

## FDisplayClusterViewportProxy::GetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 179 · prototype

```
bool FDisplayClusterViewportProxy::GetResources_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801389)

Комментарий исходника

```
Return viewport scene proxy resources by type
```

<a id="sym-801434"></a>

## FDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 180 · prototype

```
bool FDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> & OutRects) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801397)

<a id="sym-801435"></a>

## FDisplayClusterViewportProxy::SetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 183 · prototype

```
bool FDisplayClusterViewportProxy::SetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,const TArray<FRHITexture * > & InResources,const TArray<FIntRect> * InOptRects=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801395)

Комментарий исходника

```
Per-frame resource overrides; shadow the normal resource-fetch path and are cleared each frame.
```

<a id="sym-801436"></a>

## FDisplayClusterViewportProxy::GetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 184 · prototype

```
bool FDisplayClusterViewportProxy::GetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> * OutOptRects=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801396)

<a id="sym-801437"></a>

## FDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 187 · prototype

```
bool FDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,const EDisplayClusterViewportResourceType InputResourceType,const EDisplayClusterViewportResourceType OutputResourceType,const int32 InContextNum=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801401)

Комментарий исходника

```
Resolve resource contexts
```

<a id="sym-801438"></a>

## FDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 188 · prototype

```
bool FDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,IDisplayClusterViewportProxy * InputResourceViewportProxy,const EDisplayClusterViewportResourceType InputResourceType,const EDisplayClusterViewportResourceType OutputResourceType,const int32 InContextNum=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801402)

<a id="sym-801439"></a>

## FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 199 · prototype

```
void FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InRenderTargetTexture,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0802.md#sym-801474)

Комментарий исходника

```
Fill the entire texture with the specified color.

@param InRenderTargetTexture - texture,  must be RTT.
@param InColor - the texture will be filled with this color.
```

<a id="sym-801440"></a>

## FDisplayClusterViewportProxy::GetResourceType_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 207 · prototype

```
EDisplayClusterViewportResourceType FDisplayClusterViewportProxy::GetResourceType_RenderThread(const EDisplayClusterViewportResourceType & InResourceType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801483)

Комментарий исходника

```
Get valid resource type

@param InResourceType - the requested resource type from the entire namespace

@return - the type of resource actually used, depending on the current configuration of the rendering pipeline
```

<a id="sym-801441"></a>

## FDisplayClusterViewportProxy::GetResourceRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 216 · prototype

```
FIntRect FDisplayClusterViewportProxy::GetResourceRect_RenderThread(const EDisplayClusterViewportResourceType InResourceType,const uint32 InContextNum) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801492)

Комментарий исходника

```
Get actual region for viewport context

@param InResourceType - the requested resource type from the entire namespace
@param InContextNum - context num (eye)

@return - InRect with applied overscan for RTT
```

<a id="sym-801442"></a>

## FDisplayClusterViewportProxy::UpdateDeferredResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 224 · prototype

```
void FDisplayClusterViewportProxy::UpdateDeferredResources(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801398)

Комментарий исходника

```
Resolve viewport RTT: render OCIO, PP, generate MIPS, etc.

@param RHICmdList - RHI interface

@return - none
```

<a id="sym-801443"></a>

## FDisplayClusterViewportProxy::CleanupResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 230 · prototype

```
void FDisplayClusterViewportProxy::CleanupResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801481)

Комментарий исходника

```
Called at the end of the frame, after all callbacks.
At the end, some resources may be filled with black, etc.
This is useful because the resources are reused and the image from the previous frame goes into the new one.
```

<a id="sym-801444"></a>

## FDisplayClusterViewportProxy::OnResolvedSceneColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 240 · prototype

```
void FDisplayClusterViewportProxy::OnResolvedSceneColor_RenderThread(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FDisplayClusterViewportProxy_Context & InProxyContext)
```

[Разбор связанной реализации](symbols-0802.md#sym-801403)

Комментарий исходника

```
nDisplay VE Callback [subscribed to Renderer:ResolvedSceneColorCallbacks].

@param GraphBuilder   - RDG interface
@param SceneTextures  - Scene textures (SceneColor, Depth, etc)
@param InProxyContext - Saved from game thread context for this proxy

@return - none
```

<a id="sym-801445"></a>

## FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 251 · prototype

```
void FDisplayClusterViewportProxy::OnPostRenderViewFamily_RenderThread(FRDGBuilder & InGraphBuilder,FSceneViewFamily & InViewFamily,const FSceneView & InSceneView,const FDisplayClusterViewportProxy_Context & InProxyContext)
```

[Разбор связанной реализации](symbols-0802.md#sym-801408)

Комментарий исходника

```
nDisplay VE Callback [PostRenderViewFamily_RenderThread()].

@param GraphBuilder   - RDG interface
@param InViewFamily   - Scene View Family
@param InSceneView    - Scene View
@param InProxyContext - Saved from game thread context for this proxy

@return - none
```

<a id="sym-801446"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterFXAA

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 254 · prototype

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterFXAA() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801488)

Комментарий исходника

```
Allow callback OnPostProcessPassAfterFXAA.
```

<a id="sym-801447"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 265 · prototype

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterFXAA_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801405)

Комментарий исходника

```
Callback OnPostProcessPassAfterFXAA.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources
@param ContextNum   - viewport context index

@return - Screen pass texture
```

<a id="sym-801448"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterSSRInput

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 268 · prototype

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterSSRInput() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801487)

Комментарий исходника

```
Allow callback OnPostProcessPassAfterSSRInput.
```

<a id="sym-801449"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterSSRInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 279 · prototype

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterSSRInput_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801404)

Комментарий исходника

```
Callback OnPostProcessPassAfterSSRInput.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources
@param ContextNum   - viewport context index

@return - Screen pass texture
```

<a id="sym-801450"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassTonemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 282 · prototype

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassTonemap() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801489)

Комментарий исходника

```
Allow callback OnPostProcessPassAfterTonemap.
```

<a id="sym-801451"></a>

## FDisplayClusterViewportProxy::OnPostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 293 · prototype

```
FScreenPassTexture FDisplayClusterViewportProxy::OnPostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801406)

Комментарий исходника

```
Callback OnPostProcessPassAfterTonemap.

@param GraphBuilder - RDG interface
@param View         - Scene View
@param Inputs       - PP Input resources
@param ContextNum   - viewport context index

@return - Screen pass texture
```

<a id="sym-801452"></a>

## FDisplayClusterViewportProxy::ShouldUseAlphaChannel_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 296 · prototype

```
bool FDisplayClusterViewportProxy::ShouldUseAlphaChannel_RenderThread() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801486)

Комментарий исходника

```
Enable alpha channel for this viewport (useful for overlays with alpha channel: ChromaKey, LightCard).
```

<a id="sym-801453"></a>

## FDisplayClusterViewportProxy::PostResolveViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 304 · prototype

```
void FDisplayClusterViewportProxy::PostResolveViewport_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801393)

Комментарий исходника

```
Finally, resolve the viewport to the output RTT and apply the last PPs (ViewportRemap, etc.)

@param RHICmdList - RHI interface

@return - none
```

<a id="sym-801454"></a>

## FDisplayClusterViewportProxy::ReleaseAllResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 307 · prototype

```
void FDisplayClusterViewportProxy::ReleaseAllResources_RenderThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801410)

Комментарий исходника

```
Release all resources on the rendering thread.
```

<a id="sym-801455"></a>

## FDisplayClusterViewportProxy::FindContext_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 309 · function

```
bool FDisplayClusterViewportProxy::FindContext_RenderThread(const int32 ViewIndex,uint32 * OutContextNum)
```

AST · строки 309–327

```
311 Вызывает check(IsInRenderingThread())
313 Перебор — for (const FDisplayClusterViewport_Context& ContextIt : Contexts)
315   Если (ViewIndex == ContextIt.StereoViewIndex)
317     Если (OutContextNum != nullptr)
319       Записывает в *OutContextNum значение ContextIt.ContextNum
322     Возвращает true
326 Возвращает false
```

<a id="sym-801456"></a>

## FDisplayClusterViewportProxy::ShouldApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 331 · prototype

```
bool FDisplayClusterViewportProxy::ShouldApplyWarpBlend_RenderThread() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801484)

Комментарий исходника

```
Returns true if the warp can be applied to this viewport.
```

<a id="sym-801457"></a>

## FDisplayClusterViewportProxy::GetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 333 · function

```
const FDisplayClusterViewportResources & FDisplayClusterViewportProxy::GetResources_RenderThread() const
```

Границы Ctags · строки 333–336

```
335 Возвращает Resources
```

<a id="sym-801458"></a>

## FDisplayClusterViewportProxy::UpdateViewportProxyData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 338 · prototype

```
void FDisplayClusterViewportProxy::UpdateViewportProxyData_RenderThread(const class FDisplayClusterViewportProxyData & InViewportProxyData)
```

[Разбор связанной реализации](symbols-0802.md#sym-801388)

<a id="sym-801459"></a>

## FDisplayClusterViewportProxy::GetPriority_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 343 · prototype

```
uint8 FDisplayClusterViewportProxy::GetPriority_RenderThread() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801491)

Комментарий исходника

```
Viewports should be processed in the appropriate order.
Viewports with lower priority values will be processed earlier.
```

<a id="sym-801460"></a>

## FDisplayClusterViewportProxy::GetOpenColorIOMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 346 · prototype

```
EDisplayClusterViewportOpenColorIOMode FDisplayClusterViewportProxy::GetOpenColorIOMode() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801392)

Комментарий исходника

```
Returns the OCIO rendering type for the given viewport.
```

<a id="sym-801461"></a>

## FDisplayClusterViewportProxy::GetShadersAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 349 · prototype

```
class:IDisplayClusterShaders & FDisplayClusterViewportProxy::GetShadersAPI()
```

[Разбор связанной реализации](symbols-0802.md#sym-801385)

Комментарий исходника

```
Return shaders API.
```

<a id="sym-801462"></a>

## FDisplayClusterViewportProxy::ImplGetResourcesWithRects_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 352 · prototype

```
bool FDisplayClusterViewportProxy::ImplGetResourcesWithRects_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> & OutResourceRects,const int32 InRecursionDepth) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801476)

<a id="sym-801463"></a>

## FDisplayClusterViewportProxy::ImplGetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 353 · prototype

```
bool FDisplayClusterViewportProxy::ImplGetResources_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,const int32 InRecursionDepth) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801475)

<a id="sym-801464"></a>

## FDisplayClusterViewportProxy::ImplViewportRemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 355 · prototype

```
void FDisplayClusterViewportProxy::ImplViewportRemap_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801394)

<a id="sym-801465"></a>

## FDisplayClusterViewportProxy::ImplResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 357 · prototype

```
bool FDisplayClusterViewportProxy::ImplResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,FDisplayClusterViewportProxy const * SourceProxy,const EDisplayClusterViewportResourceType InputResourceType,const EDisplayClusterViewportResourceType OutputResourceType,const int32 InContextNum=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801477)

<a id="sym-801466"></a>

## FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 360 · prototype

```
void FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread(FRHICommandListImmediate & RHICmdList,FDisplayClusterViewportProxy const * InDestViewportProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801478)

Комментарий исходника

```
Copy the tile to the target viewport.
```

<a id="sym-801467"></a>

## FDisplayClusterViewportProxy::ShouldApplyFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 366 · prototype

```
bool FDisplayClusterViewportProxy::ShouldApplyFXAA_RenderThread(EFXAAQuality & OutFXAAQuality) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801482)

Комментарий исходника

```
Returns true if this viewport requires FXAA to be applied.

@param OutFXAAQuality - (out) FXAA shader parameter that define quality level.
```

<a id="sym-801468"></a>

## FDisplayClusterViewportProxy::ShouldOverrideViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 369 · prototype

```
bool FDisplayClusterViewportProxy::ShouldOverrideViewportResource(const EDisplayClusterViewportResourceType InResourceType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801485)

Комментарий исходника

```
When a resource by type can be overridden from another viewport, true is returned.
```

<a id="sym-801469"></a>

## FDisplayClusterViewportProxy::GetRenderingViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 375 · prototype

```
const FDisplayClusterViewportProxy & FDisplayClusterViewportProxy::GetRenderingViewportProxy() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801390)

Комментарий исходника

```
Return viewport used to render RTT (support ViewportOverride)

@return - viewport proxy with valid render resources
```

<a id="sym-801470"></a>

## FDisplayClusterViewportProxy::IsInputRenderTargetResourceExists

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 378 · prototype

```
bool FDisplayClusterViewportProxy::IsInputRenderTargetResourceExists() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801490)

Комментарий исходника

```
Check if there is an RTT source (internal or external) in this viewport proxy.
```

<a id="sym-801471"></a>

## FDisplayClusterViewportProxy::IsPostProcessDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 381 · prototype

```
bool FDisplayClusterViewportProxy::IsPostProcessDisabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801391)

Комментарий исходника

```
Return true if postprocess is disbled for this viewport.
```

<a id="sym-801472"></a>

## FDisplayClusterViewportProxy::GetEffectiveRenderThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy.h, строка 384 · prototype

```
const FDisplayClusterViewport_Context::FRenderThreadData & FDisplayClusterViewportProxy::GetEffectiveRenderThreadData(const int32 InContextNum) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801407)

Комментарий исходника

```
Returns the render thread data for the given context, preferring captured data over current frame data.
```

<a id="sym-801473"></a>

## UE::DisplayCluster::ViewportProxy::GetTileEdgeBlendMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 90 · function

```
EDisplayClusterRenderTileEdgeBlendMode UE::DisplayCluster::ViewportProxy::GetTileEdgeBlendMode()
```

AST · строки 90–105

```
92 Выбор ветви — switch (GDisplayClusterRenderTileEdgeBlendMode)
94   Ветка static_cast<int32>(EDisplayClusterRenderTileEdgeBlendMode::Linear)
95     Возвращает EDisplayClusterRenderTileEdgeBlendMode::Linear
97   Ветка static_cast<int32>(EDisplayClusterRenderTileEdgeBlendMode::Smooth)
98     Возвращает EDisplayClusterRenderTileEdgeBlendMode::Smooth
100   Ветка default
101     Выходит из ближайшего цикла или switch — break;
104 Возвращает EDisplayClusterRenderTileEdgeBlendMode::None
```

<a id="sym-801474"></a>

## FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 108 · function

```
void FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InRenderTargetTexture,const FLinearColor & InColor)
```

AST · строки 108–123

```
110 Если (InRenderTargetTexture)
112   Объявляет — FRHIRenderPassInfo RPInfo(InRenderTargetTexture, ERenderTargetActions::DontLoad_Store);
113   Вызывает RHICmdList.Transition(FRHITransitionInfo(InRenderTargetTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
114   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_FillTextureWithColor"))
116   Объявляет — const FIntPoint Size = InRenderTargetTexture->GetSizeXY();
117   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, Size.X, Size.Y, 1.0f)
118   Вызывает DrawClearQuad(RHICmdList, FLinearColor::Black)
120   Вызывает RHICmdList.EndRenderPass()
121   Вызывает RHICmdList.Transition(FRHITransitionInfo(InRenderTargetTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-801475"></a>

## FDisplayClusterViewportProxy::ImplGetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 125 · function

```
bool FDisplayClusterViewportProxy::ImplGetResources_RenderThread(const EDisplayClusterViewportResourceType InExtResourceType,TArray<FRHITexture * > & OutResources,const int32 InRecursionDepth) const
```

AST · строки 125–234

```
127 Объявляет — using namespace UE::DisplayCluster::ViewportProxy;
128 Вызывает check(IsInRenderingThread())
130 Объявляет — const EDisplayClusterViewportResourceType InResourceType = GetResourceType_RenderThread(InExtResourceType);
133 Если (ShouldOverrideViewportResource(InResourceType))
135   Если (InRecursionDepth < DisplayClusterViewportProxyResourcesOverrideRecursionDepthMax)
137     Возвращает GetRenderingViewportProxy().ImplGetResources_RenderThread(InExtResourceType, OutResources, InRecursionDepth + 1)
140   Возвращает false
143 Вызывает OutResources.Empty()
145 Выбор ветви — switch (InResourceType)
147   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
148   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
150     Объявляет — bool bResult = false;
152     Если (Contexts.Num() > 0)
156       Если (!bResult && PostRenderSettings.Replace.IsEnabled())
158         Записывает в bResult значение true
161         Если (FRHITexture* ReplaceTextureRHI = PostRenderSettings.Replace.TextureRHI->GetTexture2D())
163           Цикл — for (int32 ContextIndex = 0; ContextIndex < Contexts.Num(); ContextIndex++)
165             Вызывает OutResources.Add(ReplaceTextureRHI)
171       Если (!bResult && EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
173         Записывает в bResult значение true
176         Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = ConfigurationProxy->GetViewportManagerProxyImpl())
178           Объявляет — TSharedPtr<FDisplayClusterViewportLightCardManagerProxy, ESPMode::ThreadSafe> LightCardManager = ViewportManagerProxy->GetLightCardManagerProxy_RenderThread();
179           Если (LightCardManager.IsValid())
181             Объявляет — const EDisplayClusterUVLightCardType UVLightCardType = EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum) ? EDisplayClusterUVLightCardType::Over : EDisplayClusterUVLightCardType::Under;
185             Если (FRHITexture* UVLightCardRHIResource = LightCardManager->GetUVLightCardRHIResource_RenderThread(UVLightCardType))
187               Цикл — for (int32 ContextIndex = 0; ContextIndex < Contexts.Num(); ContextIndex++)
189                 Вызывает OutResources.Add(UVLightCardRHIResource)
197       Если (!bResult)
199         Записывает в bResult значение Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::RenderTargets, OutResources)
203     Если (!bResult || Contexts.Num() != OutResources.Num())
205       Вызывает OutResources.Empty()
208     Возвращает OutResources.Num() > 0
211   Ветка EDisplayClusterViewportResourceType::InputShaderResource
212     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::InputShaderResources, OutResources)
214   Ветка EDisplayClusterViewportResourceType::AdditionalTargetableResource
215     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::AdditionalTargetableResources, OutResources)
217   Ветка EDisplayClusterViewportResourceType::MipsShaderResource
218     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::MipsShaderResources, OutResources)
220   Ветка EDisplayClusterViewportResourceType::OutputFrameTargetableResource
221     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::OutputFrameTargetableResources, OutResources)
223   Ветка EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource
224     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::AdditionalFrameTargetableResources, OutResources)
226   Ветка EDisplayClusterViewportResourceType::OutputPreviewTargetableResource
227     Возвращает Resources.GetRHIResources_RenderThread(EDisplayClusterViewportResource::OutputPreviewTargetableResources, OutResources)
229   Ветка default
230     Выходит из ближайшего цикла или switch — break;
233 Возвращает false
```

<a id="sym-801476"></a>

## FDisplayClusterViewportProxy::ImplGetResourcesWithRects_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 236 · function

```
bool FDisplayClusterViewportProxy::ImplGetResourcesWithRects_RenderThread(const EDisplayClusterViewportResourceType InExtResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> & OutResourceRects,const int32 InRecursionDepth) const
```

AST · строки 236–273

```
238 Объявляет — using namespace UE::DisplayCluster::ViewportProxy;
239 Вызывает check(IsInRenderingThread())
242 Если (ShouldOverrideViewportResource(InExtResourceType))
244   Если (InRecursionDepth < DisplayClusterViewportProxyResourcesOverrideRecursionDepthMax)
246     Возвращает GetRenderingViewportProxy().ImplGetResourcesWithRects_RenderThread(InExtResourceType, OutResources, OutResourceRects, InRecursionDepth + 1)
249   Возвращает false
252 Объявляет — const EDisplayClusterViewportResourceType InResourceType = GetResourceType_RenderThread(InExtResourceType);
253 Если (!GetResources_RenderThread(InResourceType, OutResources))
255   Возвращает false
259 Цикл — for (int32 ContextIt = 0; ContextIt < OutResources.Num(); ContextIt++)
261   Объявляет — FIntRect ResourceRect = GetResourceRect_RenderThread(InResourceType, ContextIt);
264   Если (ResourceRect.IsEmpty() && OutResources[ContextIt])
266     Записывает в ResourceRect.Max значение OutResources[ContextIt]->GetDesc().Extent
269   Вызывает OutResourceRects.Add(ResourceRect)
272 Возвращает true
```

<a id="sym-801477"></a>

## FDisplayClusterViewportProxy::ImplResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 275 · function

```
bool FDisplayClusterViewportProxy::ImplResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,FDisplayClusterViewportProxy const * SourceProxy,const EDisplayClusterViewportResourceType InExtResourceType,const EDisplayClusterViewportResourceType OutExtResourceType,const int32 InContextNum) const
```

AST · строки 275–320

```
277 Объявляет — using namespace UE::DisplayCluster::ViewportProxy;
279 Вызывает check(IsInRenderingThread())
280 Вызывает check(SourceProxy)
282 Объявляет — const EDisplayClusterViewportResourceType InResourceType = SourceProxy->GetResourceType_RenderThread(InExtResourceType);
283 Объявляет — const EDisplayClusterViewportResourceType OutResourceType = GetResourceType_RenderThread(OutExtResourceType);
285 Если (InResourceType == EDisplayClusterViewportResourceType::MipsShaderResource)
288   Возвращает false
291 Объявляет — FDisplayClusterShadersTextureUtilsSettings TextureUtilsSettings;
293 Если (OutResourceType == EDisplayClusterViewportResourceType::OutputPreviewTargetableResource)
297   Записывает в TextureUtilsSettings.OverrideAlpha значение EDisplayClusterShaderTextureUtilsOverrideAlpha::Set_Alpha_One
300 Объявляет — TSharedRef<IDisplayClusterShadersTextureUtils> TextureUtils = GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList) ->SetInput(SourceProxy, InExtResourceType) ->SetOutput(this, OutExtResourceType);
305 Если (InExtResourceType == EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource && OutExtResourceType == EDisplayClusterViewportResourceType::OutputTargetableResource && DisplayDeviceProxy.IsValid() && DisplayDeviceProxy->HasFinalPass_RenderThread())
311   Вызывает DisplayDeviceProxy->AddFinalPass_RenderThread(TextureUtilsSettings, TextureUtils)
313 Иначе
316   Вызывает TextureUtils->Resolve(TextureUtilsSettings)
319 Возвращает true
```

<a id="sym-801478"></a>

## FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 322 · function

```
void FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread(FRHICommandListImmediate & RHICmdList,FDisplayClusterViewportProxy const * InDestViewportProxy) const
```

AST · строки 322–494

```
324 Вызывает check(InDestViewportProxy)
326 Объявляет — using namespace UE::DisplayCluster::ViewportProxy;
336 Объявляет — const FIntPoint InTilePos = RenderSettings.TileSettings.GetPos();
337 Объявляет — const FIntPoint InTileSize = RenderSettings.TileSettings.GetSize();
340 Объявляет — const EDisplayClusterRenderTileEdgeBlendMode TileEdgeBlendMode = GetTileEdgeBlendMode();
344 Объявляет — const FDisplayClusterViewport_OverscanSettings& DestOverscanSettings = InDestViewportProxy->GetRenderSettings_RenderThread().TileSettings.GetOverscanSettings();
347 Объявляет — bool bApplyTileEdgeBlend = DestOverscanSettings.bApplyTileEdgeBlend && TileEdgeBlendMode != EDisplayClusterRenderTileEdgeBlendMode::None;
351 Объявляет — FIntMarginSet InputRectEdgeBlendMargins;
352 Объявляет — FIntMarginSet OutputRectEdgeBlendMargins;
353 Если (bApplyTileEdgeBlend)
356   Объявляет — const float OverscanPercentage = FMath::Clamp(DestOverscanSettings.TileEdgeBlendPercentage, 0.0f, 1.0f);
359   Записывает в InputRectEdgeBlendMargins значение (FMarginSet(static_cast<FIntMarginSet>(OverscanRuntimeSettings.OverscanPixels)) * OverscanPercentage).GetCeilToInt()
360   Записывает в OutputRectEdgeBlendMargins значение (FMarginSet(static_cast<FIntMarginSet>(OverscanRuntimeSettings.BaseOverscanPixels)) * OverscanPercentage).GetCeilToInt()
364   Операция — using EMarginSide = UE::Math::EMarginSetSideIndex;
365   Объявляет — auto OptimizeSize = [&](const EMarginSide InSideIndex) { InputRectEdgeBlendMargins[InSideIndex] = 0; OutputRectEdgeBlendMargins[InSideIndex] = 0; };
371   Если (InTilePos.X == 0)
373     Вызывает OptimizeSize(EMarginSide::Left)
375   Если (InTilePos.Y == 0)
377     Вызывает OptimizeSize(EMarginSide::Top)
379   Если (InTilePos.X == (InTileSize.X - 1))
381     Вызывает OptimizeSize(EMarginSide::Right)
383   Если (InTilePos.Y == (InTileSize.Y - 1))
385     Вызывает OptimizeSize(EMarginSide::Bottom)
390   Если (InputRectEdgeBlendMargins.IsZero() || OutputRectEdgeBlendMargins.IsZero())
393     Записывает в InputRectEdgeBlendMargins значение 0
394     Записывает в OutputRectEdgeBlendMargins значение 0
395     Записывает в bApplyTileEdgeBlend значение false
399 Объявляет — const TArray<FDisplayClusterViewport_Context>& DestContexts = InDestViewportProxy->GetContexts_RenderThread();
400 Объявляет — const TArray<FDisplayClusterViewport_Context>& SrcContexts = Contexts;
401 Объявляет — TSharedRef<IDisplayClusterShadersTextureUtils> TextureUtils = GetShadersAPI().CreateTextureUtils_RenderThread(RHICmdList);
403 Вызывает TextureUtils ->SetInput(this, EDisplayClusterViewportResourceType::InternalRenderTargetResource) ->SetOutput(InDestViewportProxy, EDisplayClusterViewportResourceType::InternalRenderTargetResource) ->ForEachContextByPredicate( EDisplayClusterShaderTextureUtilsFlags::DisableUpdateResourcesRectsForResolve, [&]( const FDisplayClusterShadersTextureViewportContext& InputContext, const FDisplayClusterShadersTextureViewportContext& OutputContext) { const uint32 ContextNum = InputContext.ContextNum; if(!SrcContexts.IsValidIndex(ContextNum) || !DestContexts.IsValidIndex(ContextNum) || OutputContext.ContextNum != ContextNum) { return; } FDisplayClusterShadersTextureViewport Input(InputContext); FDisplayClusterShadersTextureViewport Output(OutputContext); Output.Rect = SrcContexts[ContextNum].TileDestRect; // By default, we just copy part of the tile texture into dest. EDisplayClusterShaderTextureUtilsFlags Flags = EDisplayClusterShaderTextureUtilsFlags::None; if (GDisplayClusterRenderTileBorder > 0) { // The maximum border is 1/4 of the minimum side of the rectangle. const int32 MaxBorderSize = FMath::Min(Input.Rect.Size().GetMin(), Output.Rect.Size().GetMin()) / 4; const int32 TileBorderSize = FMath::Min(GDisplayClusterRenderTileBorder, MaxBorderSize); FIntMarginSet InputBorderMargins = 0; if (InTilePos.X > 0) { InputBorderMargins.Left = TileBorderSize; } if (InTilePos.Y > 0) { InputBorderMargins.Top = TileBorderSize; } if ((InTilePos.X + 1) < InTileSize.X) { InputBorderMargins.Right = TileBorderSize; } if ((InTilePos.Y + 1) < InTileSize.Y) { InputBorderMargins.Bottom = TileBorderSize; } // Scale border margins from input rect space to output rect space. // Falls back to (1,1) if input size is zero (avoid division by zero). const FVector2D Scale = (Input.Rect.Size().GetMin() > 0) ? FVector2D(Output.Rect.Size()) / Input.Rect.Size() : FVector2D(1.f, 1.f); const FIntMarginSet OutputBorderMargins = (FMarginSet(InputBorderMargins) * Scale).GetRoundToInt(); // Set rect smaller to show gaps between tiles: InputBorderMargins.ApplyClampedInsetToRect(Input.Rect); OutputBorderMargins.ApplyClampedInsetToRect(Output.Rect); } // When we don't need to show tile borders, we can blend them together else if (bApplyTileEdgeBlend) { // Configure rendering flags that define how tile edge blending is applied switch (TileEdgeBlendMode) { case EDisplayClusterRenderTileEdgeBlendMode::Smooth: // Enables smooth (cubic Hermite) alpha feathering(fade - out) on all sides of the rectangle. // When set, alpha transitions smoothly from opaque to transparent along each edge using a smoothstep(S - curve) function. Flags |= EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather; break; case EDisplayClusterRenderTileEdgeBlendMode::Linear: // Applies a linear alpha fade(feathering) to all edges of the rectangle. Flags |= EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather; break; default: check(false); // This case indicates an invalid value and should not occur if bApplyTileEdgeBlend was validated beforehand. break; }; // Add margins to input and output rects InputRectEdgeBlendMargins.ApplyExpandToRect(Input.Rect); OutputRectEdgeBlendMargins.ApplyExpandToRect(Output.Rect); } // Copy texture region TextureUtils->ResolveTextureContext( { Flags, InputRectEdgeBlendMargins * 2}, Input, Output); })
```

<a id="sym-801479"></a>

## FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread::__anonae68ba900102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 366 · function

```
FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread::__anonae68ba900102(const EMarginSide InSideIndex)
```

Лямбда AST · строки 366–369

```
365 Захват лямбды — [&]
367 Записывает в InputRectEdgeBlendMargins[InSideIndex] значение 0
368 Записывает в OutputRectEdgeBlendMargins[InSideIndex] значение 0
```

<a id="sym-801480"></a>

## FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread::__anonae68ba900202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 410 · function

```
FDisplayClusterViewportProxy::ImplResolveTileResource_RenderThread::__anonae68ba900202( const FDisplayClusterShadersTextureViewportContext& InputContext, const FDisplayClusterShadersTextureViewportContext& OutputContext)
```

Лямбда AST · строки 410–493

```
407 Захват лямбды — [&]
411 Объявляет — const uint32 ContextNum = InputContext.ContextNum;
412 Если (!SrcContexts.IsValidIndex(ContextNum) || !DestContexts.IsValidIndex(ContextNum) || OutputContext.ContextNum != ContextNum)
414   Завершает вызов без значения
417 Объявляет — FDisplayClusterShadersTextureViewport Input(InputContext);
418 Объявляет — FDisplayClusterShadersTextureViewport Output(OutputContext);
420 Записывает в Output.Rect значение SrcContexts[ContextNum].TileDestRect
423 Объявляет — EDisplayClusterShaderTextureUtilsFlags Flags = EDisplayClusterShaderTextureUtilsFlags::None;
425 Если (GDisplayClusterRenderTileBorder > 0)
428   Объявляет — const int32 MaxBorderSize = FMath::Min(Input.Rect.Size().GetMin(), Output.Rect.Size().GetMin()) / 4;
429   Объявляет — const int32 TileBorderSize = FMath::Min(GDisplayClusterRenderTileBorder, MaxBorderSize);
431   Объявляет — FIntMarginSet InputBorderMargins = 0;
432   Если (InTilePos.X > 0)
434     Записывает в InputBorderMargins.Left значение TileBorderSize
436   Если (InTilePos.Y > 0)
438     Записывает в InputBorderMargins.Top значение TileBorderSize
440   Если ((InTilePos.X + 1) < InTileSize.X)
442     Записывает в InputBorderMargins.Right значение TileBorderSize
444   Если ((InTilePos.Y + 1) < InTileSize.Y)
446     Записывает в InputBorderMargins.Bottom значение TileBorderSize
451   Объявляет — const FVector2D Scale = (Input.Rect.Size().GetMin() > 0) ? FVector2D(Output.Rect.Size()) / Input.Rect.Size() : FVector2D(1.f, 1.f);
456   Объявляет — const FIntMarginSet OutputBorderMargins = (FMarginSet(InputBorderMargins) * Scale).GetRoundToInt();
459   Вызывает InputBorderMargins.ApplyClampedInsetToRect(Input.Rect)
460   Вызывает OutputBorderMargins.ApplyClampedInsetToRect(Output.Rect)
463 Иначе
463   Если (bApplyTileEdgeBlend)
466     Выбор ветви — switch (TileEdgeBlendMode)
468       Ветка EDisplayClusterRenderTileEdgeBlendMode::Smooth
471         Обновляет Flags операцией |= с EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather
472         Выходит из ближайшего цикла или switch — break;
474       Ветка EDisplayClusterRenderTileEdgeBlendMode::Linear
476         Обновляет Flags операцией |= с EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather
477         Выходит из ближайшего цикла или switch — break;
479       Ветка default
480         Вызывает check(false)
481         Выходит из ближайшего цикла или switch — break;
482     Операция — ;
485     Вызывает InputRectEdgeBlendMargins.ApplyExpandToRect(Input.Rect)
486     Вызывает OutputRectEdgeBlendMargins.ApplyExpandToRect(Output.Rect)
490 Вызывает TextureUtils->ResolveTextureContext( { Flags, InputRectEdgeBlendMargins * 2}, Input, Output)
```

<a id="sym-801481"></a>

## FDisplayClusterViewportProxy::CleanupResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Resources.cpp, строка 496 · function

```
void FDisplayClusterViewportProxy::CleanupResources_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 496–535

```
498 Объявляет — bool bShouldCleanupRTT = false;
505 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Source)
507   Если (GDisplayClusterRenderTileBorder > 0)
511     Записывает в bShouldCleanupRTT значение true
515   Если (RenderSettings.TileSettings.GetOverscanSettings().bApplyTileEdgeBlend)
519     Записывает в bShouldCleanupRTT значение true
523 Если (bShouldCleanupRTT)
525   Объявляет — TArray<FRHITexture*> RenderTargets;
526   Если (GetResources_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, RenderTargets))
528     Перебор — for (FRHITexture* TextureIt : RenderTargets)
531       Вызывает FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(RHICmdList, TextureIt, FLinearColor::Black)
```

<a id="sym-801482"></a>

## FDisplayClusterViewportProxy::ShouldApplyFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 68 · function

```
bool FDisplayClusterViewportProxy::ShouldApplyFXAA_RenderThread(EFXAAQuality & OutFXAAQuality) const
```

AST · строки 68–97

```
71 Объявляет — EFXAAQuality FXAAQuality = EFXAAQuality::MAX;
73 Выбор ветви — switch (RenderSettings.CaptureMode)
75   Ветка EDisplayClusterViewportCaptureMode::Chromakey
76     Если (GDisplayClusterShadersICVFXFXAAChromakey > 0)
78       Записывает в OutFXAAQuality значение (EFXAAQuality)FMath::Clamp(GDisplayClusterShadersICVFXFXAAChromakey - 1, 0, (int32)EFXAAQuality::MAX - 1)
79       Возвращает true
81     Выходит из ближайшего цикла или switch — break;
83   Ветка EDisplayClusterViewportCaptureMode::Lightcard
84     Если (GDisplayClusterShadersICVFXFXAALightCard > 0)
86       Записывает в OutFXAAQuality значение (EFXAAQuality)FMath::Clamp(GDisplayClusterShadersICVFXFXAALightCard - 1, 0, (int32)EFXAAQuality::MAX - 1)
87       Возвращает true
89     Выходит из ближайшего цикла или switch — break;
91   Ветка default
92     Выходит из ближайшего цикла или switch — break;
96 Возвращает false
```

<a id="sym-801483"></a>

## FDisplayClusterViewportProxy::GetResourceType_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 99 · function

```
EDisplayClusterViewportResourceType FDisplayClusterViewportProxy::GetResourceType_RenderThread(const EDisplayClusterViewportResourceType & InResourceType) const
```

AST · строки 99–147

```
101 Вызывает check(IsInRenderingThread())
103 Выбор ветви — switch (InResourceType)
105   Ветка EDisplayClusterViewportResourceType::BeforeWarpBlendTargetableResource
106     Возвращает EDisplayClusterViewportResourceType::InputShaderResource
108   Ветка EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource
109     Возвращает ShouldApplyWarpBlend_RenderThread() ? EDisplayClusterViewportResourceType::AdditionalTargetableResource : EDisplayClusterViewportResourceType::InputShaderResource
111   Ветка EDisplayClusterViewportResourceType::OutputTargetableResource
116     Если (ConfigurationProxy->IsPreviewRendering_RenderThread())
119       Возвращает EDisplayClusterViewportResourceType::OutputPreviewTargetableResource
125     Если (RemapMesh.IsValid())
127       Объявляет — const IDisplayClusterRender_MeshComponentProxy* MeshProxy = RemapMesh->GetMeshComponentProxy_RenderThread();
128       Если (MeshProxy != nullptr && MeshProxy->IsEnabled_RenderThread())
133         Возвращает EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource
138     Возвращает EDisplayClusterViewportResourceType::OutputFrameTargetableResource
141   Ветка default
143     Выходит из ближайшего цикла или switch — break;
146 Возвращает InResourceType
```

<a id="sym-801484"></a>

## FDisplayClusterViewportProxy::ShouldApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 149 · function

```
bool FDisplayClusterViewportProxy::ShouldApplyWarpBlend_RenderThread() const
```

AST · строки 149–175

```
151 Если (GDisplayClusterRenderWarpBlendEnabled == 0)
153   Возвращает false
156 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
159   Возвращает false
162 Если (GetPostRenderSettings_RenderThread().Replace.IsEnabled())
165   Возвращает false
168 Если (!ConfigurationProxy->GetRenderFrameSettings().bAllowWarpBlend)
170   Возвращает false
174 Возвращает ProjectionPolicy.IsValid() && ProjectionPolicy->IsWarpBlendSupported_RenderThread(this)
```

<a id="sym-801485"></a>

## FDisplayClusterViewportProxy::ShouldOverrideViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 177 · function

```
bool FDisplayClusterViewportProxy::ShouldOverrideViewportResource(const EDisplayClusterViewportResourceType InExtResourceType) const
```

AST · строки 177–237

```
180 Если (RenderSettings.IsViewportOverridden())
182   Выбор ветви — switch (RenderSettings.GetViewportOverrideMode())
184     Ветка EDisplayClusterViewportOverrideMode::All
186       Выбор ветви — switch (GetResourceType_RenderThread(InExtResourceType))
188         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
189         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
190         Ветка EDisplayClusterViewportResourceType::InputShaderResource
191         Ветка EDisplayClusterViewportResourceType::MipsShaderResource
192         Ветка EDisplayClusterViewportResourceType::AdditionalTargetableResource
193           Возвращает true
195         Ветка default
196           Выходит из ближайшего цикла или switch — break;
199       Выходит из ближайшего цикла или switch — break;
201     Ветка EDisplayClusterViewportOverrideMode::InternalViewportResources
203       Выбор ветви — switch (GetResourceType_RenderThread(InExtResourceType))
205         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
206         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
207         Ветка EDisplayClusterViewportResourceType::InputShaderResource
208         Ветка EDisplayClusterViewportResourceType::MipsShaderResource
209           Возвращает true
211         Ветка default
212           Выходит из ближайшего цикла или switch — break;
215       Выходит из ближайшего цикла или switch — break;
217     Ветка EDisplayClusterViewportOverrideMode::InternalRTT
219       Выбор ветви — switch (GetResourceType_RenderThread(InExtResourceType))
221         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
222         Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
223           Возвращает true
225         Ветка default
226           Выходит из ближайшего цикла или switch — break;
229       Выходит из ближайшего цикла или switch — break;
231     Ветка default
232       Выходит из ближайшего цикла или switch — break;
236 Возвращает false
```

<a id="sym-801486"></a>

## FDisplayClusterViewportProxy::ShouldUseAlphaChannel_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 239 · function

```
bool FDisplayClusterViewportProxy::ShouldUseAlphaChannel_RenderThread() const
```

AST · строки 239–248

```
242 Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::Chromakey))
244   Возвращает true
247 Возвращает false
```

<a id="sym-801487"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterSSRInput

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 250 · function

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterSSRInput() const
```

AST · строки 250–258

```
252 Если (ShouldUseAlphaChannel_RenderThread())
254   Возвращает ConfigurationProxy->GetRenderFrameSettings().AlphaChannelCaptureMode == EDisplayClusterRenderFrameAlphaChannelCaptureMode::ThroughTonemapper
257 Возвращает false
```

<a id="sym-801488"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterFXAA

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 260 · function

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassAfterFXAA() const
```

AST · строки 260–268

```
262 Если (ShouldUseAlphaChannel_RenderThread())
264   Возвращает ConfigurationProxy->GetRenderFrameSettings().AlphaChannelCaptureMode == EDisplayClusterRenderFrameAlphaChannelCaptureMode::ThroughTonemapper
267 Возвращает false
```

<a id="sym-801489"></a>

## FDisplayClusterViewportProxy::ShouldUsePostProcessPassTonemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 270 · function

```
bool FDisplayClusterViewportProxy::ShouldUsePostProcessPassTonemap() const
```

AST · строки 270–283

```
272 Если (GetOpenColorIOMode() == EDisplayClusterViewportOpenColorIOMode::PostProcess)
274   Возвращает true
277 Иначе
277   Если (RenderSettings.HasAnyMediaStates(EDisplayClusterViewportMediaState::CaptureLateOCIO))
279     Возвращает true
282 Возвращает false
```

<a id="sym-801490"></a>

## FDisplayClusterViewportProxy::IsInputRenderTargetResourceExists

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 285 · function

```
bool FDisplayClusterViewportProxy::IsInputRenderTargetResourceExists() const
```

AST · строки 285–300

```
287 Если (PostRenderSettings.Replace.IsEnabled())
290   Возвращает true
293 Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
296   Возвращает true
299 Возвращает !Resources[EDisplayClusterViewportResource::RenderTargets].IsEmpty()
```

<a id="sym-801491"></a>

## FDisplayClusterViewportProxy::GetPriority_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 327 · function

```
uint8 FDisplayClusterViewportProxy::GetPriority_RenderThread() const
```

AST · строки 327–369

```
329 Объявляет — uint8 OutOrder = 0;
332 Выбор ветви — switch (RenderSettings.TileSettings.GetType())
334   Ветка EDisplayClusterViewportTileType::Source
335     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportProxyPriority::TileSource
336     Выходит из ближайшего цикла или switch — break;
338   Ветка EDisplayClusterViewportTileType::Tile
339   Ветка EDisplayClusterViewportTileType::UnusedTile
340     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportProxyPriority::Tile
341     Выходит из ближайшего цикла или switch — break;
343   Ветка EDisplayClusterViewportTileType::None
344     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportProxyPriority::TileDisable
345     Выходит из ближайшего цикла или switch — break;
347   Ветка default
348     Выходит из ближайшего цикла или switch — break;
353 Если (RenderSettings.TileSettings.IsInternalViewport())
355   Возвращает OutOrder
358 Если (RenderSettings.IsViewportHasParent())
360   Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportProxyPriority::Linked
363 Если (RenderSettings.IsViewportOverridden())
365   Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportProxyPriority::Overriden
368 Возвращает OutOrder
```

<a id="sym-801492"></a>

## FDisplayClusterViewportProxy::GetResourceRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportProxy_Rules.cpp, строка 371 · function

```
FIntRect FDisplayClusterViewportProxy::GetResourceRect_RenderThread(const EDisplayClusterViewportResourceType InResourceType,const uint32 InContextNum) const
```

AST · строки 371–418

```
374 Объявляет — FIntRect OutResourceRect = FIntRect(FIntPoint::ZeroValue, FIntPoint::ZeroValue);
376 Если (Contexts.IsValidIndex(InContextNum))
378   Выбор ветви — switch (InResourceType)
380     Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
381     Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
382       Если (PostRenderSettings.Replace.IsEnabled())
385         Записывает в OutResourceRect значение PostRenderSettings.Replace.Rect
387       Иначе
390         Записывает в OutResourceRect значение Contexts[InContextNum].RenderTargetRect
393         Если (InResourceType == EDisplayClusterViewportResourceType::InternalRenderTargetResource)
396           Если (OverscanRuntimeSettings.bIsEnabled && CVarDisplayClusterRenderOverscanResolve.GetValueOnRenderThread() != 0)
399             Записывает в OutResourceRect значение OverscanRuntimeSettings.OverscanPixels.GetInnerRect(OutResourceRect)
403       Выходит из ближайшего цикла или switch — break;
405     Ветка EDisplayClusterViewportResourceType::OutputFrameTargetableResource
406     Ветка EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource
407       Записывает в OutResourceRect значение Contexts[InContextNum].FrameTargetRect
408       Выходит из ближайшего цикла или switch — break;
410     Ветка default
412       Записывает в OutResourceRect.Max значение Contexts[InContextNum].ContextSize
413       Выходит из ближайшего цикла или switch — break;
417 Возвращает OutResourceRect
```

<a id="sym-801493"></a>

## FDisplayClusterViewportResources::FreezeRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.cpp, строка 11 · function

```
void FDisplayClusterViewportResources::FreezeRendering(const EDisplayClusterViewportResource InResourceType)
```

AST · строки 11–20

```
13 Перебор — for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& TextureResource : operator[](InResourceType))
15   Если (TextureResource.IsValid())
17     Вызывает EnumAddFlags(TextureResource->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate)
```

<a id="sym-801494"></a>

## FDisplayClusterViewportResources::GetRHIResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.cpp, строка 22 · function

```
bool FDisplayClusterViewportResources::GetRHIResources_RenderThread(const EDisplayClusterViewportResource InResourceType,TArray<FRHITexture * > & OutResources) const
```

AST · строки 22–52

```
24 Вызывает OutResources.Reset()
26 Если (const TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>* ExistResources = ViewportResources.Find(InResourceType))
28   Перебор — for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ViewportResourceIt : *ExistResources)
30     Если (ViewportResourceIt.IsValid())
33       Вызывает EnumAddFlags(ViewportResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::UpdatedOnRenderingThread)
35       Если (FRHITexture* RHITexture2D = ViewportResourceIt->GetViewportResourceRHI_RenderThread())
38         Вызывает OutResources.Add(RHITexture2D)
43   Если (OutResources.Num() != ExistResources->Num())
46     Вызывает OutResources.Reset()
51 Возвращает !OutResources.IsEmpty()
```

<a id="sym-801495"></a>

## FDisplayClusterViewportResources::FDisplayClusterViewportResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 54 · prototype

```
FDisplayClusterViewportResources::FDisplayClusterViewportResources()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801496"></a>

## FDisplayClusterViewportResources::~FDisplayClusterViewportResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 55 · prototype

```
FDisplayClusterViewportResources::~FDisplayClusterViewportResources()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801497"></a>

## FDisplayClusterViewportResources::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 59 · function

```
TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & FDisplayClusterViewportResources::operator [](const EDisplayClusterViewportResource InResourceType)
```

Границы Ctags · строки 59–67

```
61 Если (TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>* ExistResources = ViewportResources.Find(InResourceType))
63   Возвращает *ExistResources
66 Возвращает ViewportResources.Emplace(InResourceType)
```

<a id="sym-801498"></a>

## FDisplayClusterViewportResources::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 70 · function

```
const TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & FDisplayClusterViewportResources::operator [](const EDisplayClusterViewportResource InResourceType) const
```

Границы Ctags · строки 70–79

```
72 Если (const TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>* ExistResources = ViewportResources.Find(InResourceType))
74   Возвращает *ExistResources
78 Возвращает EmptyResources
```

<a id="sym-801499"></a>

## FDisplayClusterViewportResources::ReleaseAllResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 82 · function

```
void FDisplayClusterViewportResources::ReleaseAllResources()
```

Передаёт управление ViewportResources.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ViewportResources.Empty()
```

<a id="sym-801500"></a>

## FDisplayClusterViewportResources::ReleaseNotSharedResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 91 · function

```
void FDisplayClusterViewportResources::ReleaseNotSharedResources()
```

AST · строки 91–96

```
93 Вызывает ImplRelease(EDisplayClusterViewportResource::RenderTargets)
94 Вызывает ImplRelease(EDisplayClusterViewportResource::OutputFrameTargetableResources)
95 Вызывает ImplRelease(EDisplayClusterViewportResource::AdditionalFrameTargetableResources)
```

<a id="sym-801501"></a>

## FDisplayClusterViewportResources::FreezeRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 101 · prototype

```
void FDisplayClusterViewportResources::FreezeRendering(const EDisplayClusterViewportResource InResourceType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801493)

Комментарий исходника

```
Raise DisableReallocate flag for all viewport resources of specified type.
Support render freeze feature
```

<a id="sym-801502"></a>

## FDisplayClusterViewportResources::GetRHIResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 111 · prototype

```
bool FDisplayClusterViewportResources::GetRHIResources_RenderThread(const EDisplayClusterViewportResource InResourceType,TArray<FRHITexture * > & OutResources) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801494)

Комментарий исходника

```
Get viewport RHI resources

@param InResourceType - The type of resources you want to retrieve.
@param OutResources - Array with RHI resources

@return true, if all resources are valid
```

<a id="sym-801503"></a>

## FDisplayClusterViewportResources::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportResources.h, строка 115 · function

```
void FDisplayClusterViewportResources::ImplRelease(const EDisplayClusterViewportResource InResourceType)
```

AST · строки 115–121

```
117 Если (TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>* ExistResources = ViewportResources.Find(InResourceType))
119   Вызывает ExistResources->Empty()
```

<a id="sym-801504"></a>

## FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportStereoscopicPass.h, строка 17 · function

```
bool FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(const int32 ViewIndex)
```

Результат определяет оператор >= для левого операнда ViewIndex и правого операнда StereoViewIndexBase.

AST · строки 17–20

```
19 Возвращает ViewIndex >= StereoViewIndexBase
```

<a id="sym-801505"></a>

## FDisplayClusterViewportStereoscopicPass::EncodeStereoscopicPass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewportStereoscopicPass.h, строка 26 · function

```
EStereoscopicPass FDisplayClusterViewportStereoscopicPass::EncodeStereoscopicPass(const uint32 ContextNum,const uint32 ContextAmount,const FDisplayClusterRenderFrameSettings & InFrameSettings)
```

AST · строки 26–59

```
29 Если (!InFrameSettings.bUseDisplayClusterRenderDevice)
31   Возвращает EStereoscopicPass::eSSP_FULL
38 Если (InFrameSettings.bEnableStereoscopicRenderingOptimization && ContextAmount > 1)
40   Выбор ветви — switch (ContextNum)
42     Ветка 0
45       Возвращает EStereoscopicPass::eSSP_PRIMARY
46     Ветка 1
49       Возвращает EStereoscopicPass::eSSP_SECONDARY
50     Ветка default
52       Вызывает check(false)
53       Выходит из ближайшего цикла или switch — break;
58 Возвращает EStereoscopicPass::eSSP_PRIMARY
```

<a id="sym-801506"></a>

## FDisplayClusterViewport::GetViewportConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 22 · function

```
const UDisplayClusterConfigurationViewport * FDisplayClusterViewport::GetViewportConfigurationData() const
```

Возвращает результат ConfigurationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ConfigurationData.Get()
```

<a id="sym-801507"></a>

## FDisplayClusterViewport::SetViewportConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 28 · function

```
void FDisplayClusterViewport::SetViewportConfigurationData(const UDisplayClusterConfigurationViewport * InConfigurationData)
```

Выполняет присваивание ConfigurationData из InConfigurationData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в ConfigurationData значение InConfigurationData
```

<a id="sym-801508"></a>

## FDisplayClusterViewport::UpdateConfiguration_ProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 33 · function

```
void FDisplayClusterViewport::UpdateConfiguration_ProjectionPolicy(const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 33–58

```
36 Объявляет — const bool bNeedUpdateProjectionPolicy = InConfigurationProjectionPolicy && ( (ProjectionPolicy.IsValid() && ProjectionPolicy->IsConfigurationChanged(InConfigurationProjectionPolicy)) || (UninitializedProjectionPolicy.IsValid() && UninitializedProjectionPolicy->IsConfigurationChanged(InConfigurationProjectionPolicy)) );
41 Если (bNeedUpdateProjectionPolicy)
43   Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Update projection policy for viewport '%ls'.", *GetId())
46   Вызывает OnHandleEndScene()
47   Вызывает UninitializedProjectionPolicy.Reset()
50   Записывает в UninitializedProjectionPolicy значение FDisplayClusterViewportManager::CreateProjectionPolicy(GetId(), InConfigurationProjectionPolicy)
54 Если (Configuration->IsSceneOpened())
56   Вызывает OnHandleStartScene()
```

<a id="sym-801509"></a>

## FDisplayClusterViewport::UpdateConfiguration_OverlayRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 60 · function

```
void FDisplayClusterViewport::UpdateConfiguration_OverlayRenderSettings(const FDisplayClusterConfigurationICVFX_OverlayAdvancedRenderSettings & InOverlaySettings)
```

AST · строки 60–69

```
62 Вызывает SetViewportBufferRatio(InOverlaySettings.BufferRatio)
63 Записывает в RenderSettings.RenderTargetRatio значение InOverlaySettings.RenderTargetRatio
65 Записывает в RenderSettings.GPUIndex значение InOverlaySettings.GPUIndex
66 Записывает в RenderSettings.StereoGPUIndex значение InOverlaySettings.StereoGPUIndex
68 Записывает в RenderSettings.bForceMono значение FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering(InOverlaySettings.StereoMode)
```

<a id="sym-801510"></a>

## FDisplayClusterViewport::UpdateConfiguration_Overscan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 71 · function

```
void FDisplayClusterViewport::UpdateConfiguration_Overscan(const FDisplayClusterViewport_OverscanSettings & InOverscanSettings)
```

Выполняет присваивание RenderSettings.OverscanSettings из InOverscanSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в RenderSettings.OverscanSettings значение InOverscanSettings
```

<a id="sym-801511"></a>

## FDisplayClusterViewport::UpdateConfiguration_CameraMotionBlur

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 76 · function

```
void FDisplayClusterViewport::UpdateConfiguration_CameraMotionBlur(const FDisplayClusterViewport_CameraMotionBlur & InCameraMotionBlur)
```

Выполняет присваивание CameraMotionBlur.BlurSetup из InCameraMotionBlur. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в CameraMotionBlur.BlurSetup значение InCameraMotionBlur
```

<a id="sym-801512"></a>

## FDisplayClusterViewport::UpdateConfiguration_CameraDepthOfField

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 81 · function

```
void FDisplayClusterViewport::UpdateConfiguration_CameraDepthOfField(const FDisplayClusterViewport_CameraDepthOfField & InCameraDepthOfField)
```

Выполняет присваивание CameraDepthOfField из InCameraDepthOfField. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в CameraDepthOfField значение InCameraDepthOfField
```

<a id="sym-801513"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderOverride

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 86 · function

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderOverride(const FDisplayClusterConfigurationPostRender_Override & InOverride)
```

AST · строки 86–105

```
88 Вызывает PostRenderSettings.Replace.TextureRHI.SafeRelease()
89 Если (InOverride.bAllowReplace && InOverride.SourceTexture != nullptr)
91   Объявляет — FTextureResource* TextureResource = InOverride.SourceTexture->GetResource();
92   Если (TextureResource)
94     Объявляет — FTextureRHIRef& TextureRHI = TextureResource->TextureRHI;
96     Если (TextureRHI.IsValid())
98       Записывает в PostRenderSettings.Replace.TextureRHI значение TextureRHI
99       Объявляет — FIntVector Size = TextureRHI->GetSizeXYZ();
101       Записывает в PostRenderSettings.Replace.Rect значение FDisplayClusterViewportHelpers::GetValidViewportRect((InOverride.bShouldUseTextureRegion) ? InOverride.TextureRegion.ToRect() : FIntRect(FIntPoint(0, 0), FIntPoint(Size.X, Size.Y)), GetId(), TEXT("Configuration Override"))
```

<a id="sym-801514"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderBlur

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 107 · function

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderBlur(const FDisplayClusterConfigurationPostRender_BlurPostprocess & InBlurPostprocess)
```

AST · строки 107–124

```
109 Выбор ветви — switch (InBlurPostprocess.Mode)
111   Ветка EDisplayClusterConfiguration_PostRenderBlur::Gaussian
112     Записывает в PostRenderSettings.PostprocessBlur.Mode значение EDisplayClusterShaderParameters_PostprocessBlur::Gaussian
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EDisplayClusterConfiguration_PostRenderBlur::Dilate
115     Записывает в PostRenderSettings.PostprocessBlur.Mode значение EDisplayClusterShaderParameters_PostprocessBlur::Dilate
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118     Записывает в PostRenderSettings.PostprocessBlur.Mode значение EDisplayClusterShaderParameters_PostprocessBlur::None
119     Выходит из ближайшего цикла или switch — break;
122 Записывает в PostRenderSettings.PostprocessBlur.KernelRadius значение InBlurPostprocess.KernelRadius
123 Записывает в PostRenderSettings.PostprocessBlur.KernelScale значение InBlurPostprocess.KernelScale
```

<a id="sym-801515"></a>

## FDisplayClusterViewport::UpdateConfiguration_PostRenderGenerateMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 126 · function

```
void FDisplayClusterViewport::UpdateConfiguration_PostRenderGenerateMips(const FDisplayClusterConfigurationPostRender_GenerateMips & InGenerateMips)
```

AST · строки 126–144

```
128 Если (InGenerateMips.bAutoGenerateMips)
130   Записывает в PostRenderSettings.GenerateMips.bAutoGenerateMips значение true
132   Записывает в PostRenderSettings.GenerateMips.MipsSamplerFilter значение InGenerateMips.MipsSamplerFilter
134   Записывает в PostRenderSettings.GenerateMips.MipsAddressU значение InGenerateMips.MipsAddressU
135   Записывает в PostRenderSettings.GenerateMips.MipsAddressV значение InGenerateMips.MipsAddressV
137   Записывает в PostRenderSettings.GenerateMips.MaxNumMipsLimit значение (InGenerateMips.bEnabledMaxNumMips) ? InGenerateMips.MaxNumMips : -1
139 Иначе
142   Записывает в PostRenderSettings.GenerateMips.bAutoGenerateMips значение false
```

<a id="sym-801516"></a>

## FDisplayClusterViewport::UpdateConfiguration_ViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Configuration.cpp, строка 146 · function

```
bool FDisplayClusterViewport::UpdateConfiguration_ViewportRemap(const FDisplayClusterConfigurationViewport_Remap & InRemapConfiguration)
```

Возвращает результат ViewportRemap.UpdateViewportRemap с аргументами *this, InRemapConfiguration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает ViewportRemap.UpdateViewportRemap(*this, InRemapConfiguration)
```

<a id="sym-801517"></a>

## UE::DisplayClusterViewport::CustomPostProcess::OverrideDepthOfFieldPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 44 · function

```
bool UE::DisplayClusterViewport::CustomPostProcess::OverrideDepthOfFieldPostProcessSettings(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FPostProcessSettings & InOutPostProcessSettings)
```

AST · строки 44–94

```
46 Вызывает check(InViewport)
49 Если (InOutPostProcessSettings.DepthOfFieldFocalDistance <= 0.0f)
51   Возвращает false
54 Объявляет — const TArray<FDisplayClusterViewport_Context>& InViewportContexts = InViewport->GetContexts();
55 Если (!InViewportContexts.IsValidIndex(InContextNum))
57   Возвращает false
60 Объявляет — const FDisplayClusterViewport_Context& ViewportContext = InViewportContexts[InContextNum];
61 Если (!(ViewportContext.DepthOfField.SensorFocalLength > 0.f))
63   Возвращает false
66 Объявляет — const FMatrix& ProjectionMatrix = ViewportContext.GetRenderProjectionMatrix();
69 Если (ProjectionMatrix.M[0][0] == 0.0f || ProjectionMatrix.M[1][1] == 0.0f)
71   Возвращает false
77 Объявляет — const double SensorAspectRatio = ProjectionMatrix.M[1][1] / ProjectionMatrix.M[0][0];
78 Объявляет — const double RenderingAspectRatio = double(ViewportContext.RenderTargetRect.Width()) / double(ViewportContext.RenderTargetRect.Height());
79 Объявляет — const double SensorToRenderAspectRatio = SensorAspectRatio / RenderingAspectRatio;
86 Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldSensorWidth значение true
87 Записывает в InOutPostProcessSettings.DepthOfFieldSensorWidth значение 2.0 * ViewportContext.DepthOfField.SensorFocalLength / ProjectionMatrix.M[0][0] / FMath::Pow(SensorToRenderAspectRatio, 2)
90 Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldSqueezeFactor значение true
91 Записывает в InOutPostProcessSettings.DepthOfFieldSqueezeFactor значение ViewportContext.DepthOfField.SqueezeFactor * SensorToRenderAspectRatio
93 Возвращает true
```

<a id="sym-801518"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 100 · function

```
void FDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess(const ERenderPass InRenderPass,const FPostProcessSettings & InSettings,float BlendWeight,bool bSingleFrame)
```

AST · строки 100–106

```
102 Если (BlendWeight > 0.f)
104   Вызывает PostprocessAsset.Emplace(InRenderPass, FPostprocessData(InSettings, BlendWeight, bSingleFrame))
```

<a id="sym-801519"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 108 · function

```
void FDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess(const ERenderPass InRenderPass)
```

AST · строки 108–114

```
110 Если (PostprocessAsset.Contains(InRenderPass))
112   Вызывает PostprocessAsset.Remove(InRenderPass)
```

<a id="sym-801520"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::GetCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 116 · function

```
bool FDisplayClusterViewport_CustomPostProcessSettings::GetCustomPostProcess(const ERenderPass InRenderPass,FPostProcessSettings & OutSettings,float * OutBlendWeight) const
```

AST · строки 116–133

```
118 Объявляет — const FPostprocessData* ExistSettings = PostprocessAsset.Find(InRenderPass);
119 Если (ExistSettings && ExistSettings->bIsEnabled)
121   Записывает в OutSettings значение ExistSettings->Settings
124   Если (OutBlendWeight != nullptr)
126     Записывает в *OutBlendWeight значение ExistSettings->BlendWeight
129   Возвращает true
132 Возвращает false
```

<a id="sym-801521"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::FinalizeFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 135 · function

```
void FDisplayClusterViewport_CustomPostProcessSettings::FinalizeFrame()
```

AST · строки 135–145

```
138 Перебор — for (TPair<ERenderPass, FPostprocessData>& It: PostprocessAsset)
140   Если (It.Value.bIsSingleFrame)
142     Записывает в It.Value.bIsEnabled значение false
```

<a id="sym-801522"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 147 · function

```
bool FDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const ERenderPass InRenderPass,FPostProcessSettings & InOutPPSettings,float * InOutBlendWeight) const
```

AST · строки 147–194

```
149 Объявляет — bool bDidOverride = false;
151 Выбор ветви — switch (InRenderPass)
153   Ветка IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Start
154   Ветка IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override
155     Записывает в bDidOverride значение GetCustomPostProcess(InRenderPass, InOutPPSettings, InOutBlendWeight)
156     Выходит из ближайшего цикла или switch — break;
158   Ветка IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Final
161     Записывает в bDidOverride значение GetCustomPostProcess(InRenderPass, InOutPPSettings, InOutBlendWeight)
163     Объявляет — float PerViewportPPWeight = 0;
164     Объявляет — FPostProcessSettings PerViewportPPSettings;
168     Если (GetCustomPostProcess(IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::FinalPerViewport, PerViewportPPSettings, &PerViewportPPWeight))
170       Записывает в bDidOverride значение true
173       Объявляет — FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings FinalColorGrading, PerViewportColorGrading;
174       Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStruct(&FinalColorGrading, &InOutPPSettings)
175       Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStructConditional(&PerViewportColorGrading, &PerViewportPPSettings)
178       Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::BlendPostProcessSettings(InOutPPSettings, FinalColorGrading, PerViewportColorGrading)
181     Выходит из ближайшего цикла или switch — break;
183   Ветка default
184     Выходит из ближайшего цикла или switch — break;
188 Если (ConfigurePostProcessSettingsForViewport(InViewport, InContextNum, InRenderPass, InOutPPSettings))
190   Записывает в bDidOverride значение true
193 Возвращает bDidOverride
```

<a id="sym-801523"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::ConfigurePostProcessSettingsForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.cpp, строка 196 · function

```
bool FDisplayClusterViewport_CustomPostProcessSettings::ConfigurePostProcessSettingsForViewport(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const ERenderPass InRenderPass,FPostProcessSettings & InOutPostProcessSettings) const
```

AST · строки 196–246

```
198 Объявляет — using namespace UE::DisplayClusterViewport::CustomPostProcess;
200 Если (!InViewport || !GDisplayClusterPostProcessOverrideEnable)
202   Возвращает false
206 Объявляет — EDisplayClusterViewportRuntimeICVFXFlags ICVFXRuntimeFlags = InViewport->GetRenderSettingsICVFX().RuntimeFlags;
209 Объявляет — const FDisplayClusterViewport_RenderSettings& RenderSettings = InViewport->GetRenderSettings();
210 Если (RenderSettings.TileSettings.IsInternalViewport())
212   Если (IDisplayClusterViewportManager* ViewportManager = InViewport->GetConfiguration().GetViewportManager())
215     Объявляет — const FString& SourceViewportId = RenderSettings.TileSettings.GetSourceViewportId();
216     Если (IDisplayClusterViewport* SourceViewport = ViewportManager->FindViewport(SourceViewportId))
219       Записывает в ICVFXRuntimeFlags значение SourceViewport->GetRenderSettingsICVFX().RuntimeFlags
225 Если (!GDisplayClusterPostProcessOverrideInCameraVFX && EnumHasAnyFlags(ICVFXRuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
227   Возвращает false
231 Если (!GDisplayClusterPostProcessOverrideOutersVFX && EnumHasAnyFlags(ICVFXRuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target))
233   Возвращает false
237 Объявляет — bool bPostProcessSettingsHaveChanged = false;
239 Если (InRenderPass == IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override)
242   Обновляет bPostProcessSettingsHaveChanged операцией |= с OverrideDepthOfFieldPostProcessSettings(InViewport, InContextNum, InOutPostProcessSettings)
245 Возвращает bPostProcessSettingsHaveChanged
```

<a id="sym-801524"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::FDisplayClusterViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 15 · prototype

```
FDisplayClusterViewport_CustomPostProcessSettings::FDisplayClusterViewport_CustomPostProcessSettings()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801525"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::~FDisplayClusterViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 16 · prototype

```
FDisplayClusterViewport_CustomPostProcessSettings::~FDisplayClusterViewport_CustomPostProcessSettings()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801526"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 20 · prototype

```
void FDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess(const ERenderPass InRenderPass,const FPostProcessSettings & InSettings,float BlendWeight,bool bSingleFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801518)

Комментарий исходника

```
~ Begin IDisplayClusterViewport_CustomPostProcessSettings
```

<a id="sym-801527"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 21 · prototype

```
void FDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess(const ERenderPass InRenderPass)
```

[Разбор связанной реализации](symbols-0802.md#sym-801519)

<a id="sym-801528"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 23 · prototype

```
bool FDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const ERenderPass InRenderPass,FPostProcessSettings & InOutPPSettings,float * InOutBlendWeight=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801522)

<a id="sym-801529"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::FinalizeFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 26 · prototype

```
void FDisplayClusterViewport_CustomPostProcessSettings::FinalizeFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801521)

<a id="sym-801530"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::GetCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 32 · prototype

```
bool FDisplayClusterViewport_CustomPostProcessSettings::GetCustomPostProcess(const ERenderPass InRenderPass,FPostProcessSettings & OutSettings,float * OutBlendWeight) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801520)

Комментарий исходника

```
Get the custom postprocess settings for the specified rendering pass.
Returns false if no custom post process exists for the specified InRenderPass.
```

<a id="sym-801531"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::ConfigurePostProcessSettingsForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 43 · prototype

```
bool FDisplayClusterViewport_CustomPostProcessSettings::ConfigurePostProcessSettingsForViewport(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const ERenderPass InRenderPass,FPostProcessSettings & InOutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801523)

Комментарий исходника

```
Applies changes to some postprocessing parameters depending on the viewport context. (DoF, etc.)

@param InViewport       - DC viewport that is rendered with these settings.
@param InContextNum     - Index of view that is being processed for this viewport
@param InRenderPass     - PP rendering pass to be used. (The value of 'FinalPerViewport' is ignored.)
@param InOutPPSettings  - (in,out) PostProcess settings that need to be changed.

@return true, if the postprocess settings have been modified.
```

<a id="sym-801532"></a>

## FDisplayClusterViewport_CustomPostProcessSettings::FPostprocessData::FPostprocessData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_CustomPostProcessSettings.h, строка 55 · function

```
FDisplayClusterViewport_CustomPostProcessSettings::FPostprocessData::FPostprocessData(const FPostProcessSettings & InSettings,float InBlendWeight,bool bInSingleFrame)
```

AST · строки 55–59

```
56 Инициализирует — : Settings(InSettings) , BlendWeight(InBlendWeight) , bIsSingleFrame(bInSingleFrame)
59 Пустое тело функции.
```

<a id="sym-801533"></a>

## FDisplayClusterViewport::GetDisplayDeviceComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_EditorPreview.cpp, строка 18 · function

```
UDisplayClusterDisplayDeviceBaseComponent * FDisplayClusterViewport::GetDisplayDeviceComponent(const EDisplayClusterRootActorType InRootActorType) const
```

AST · строки 18–47

```
20 Если (!ProjectionPolicy.IsValid())
23   Возвращает nullptr
26 Если (!Configuration->IsSceneOpened())
28   Возвращает nullptr
31 Если (ADisplayClusterRootActor* RootActor = Configuration->GetRootActor(InRootActorType))
34   Объявляет — const FString& DisplayDeviceId = GetRenderSettings().DisplayDeviceId;
37   Если (DisplayDeviceId.IsEmpty())
39     Возвращает RootActor->GetDefaultDisplayDevice()
43   Возвращает RootActor->GetComponentByName<UDisplayClusterDisplayDeviceBaseComponent>(DisplayDeviceId)
46 Возвращает nullptr
```

<a id="sym-801534"></a>

## FDisplayClusterViewport::CleanupViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_EditorPreview.cpp, строка 49 · function

```
void FDisplayClusterViewport::CleanupViewState()
```

AST · строки 49–61

```
51 Перебор — for (TSharedPtr<FSceneViewStateReference, ESPMode::ThreadSafe>& ViewState : ViewStates)
53   Если (ViewState.IsValid())
55     Если (FSceneViewStateInterface* Ref = ViewState->GetReference())
57       Вызывает Ref->ClearMIDPool()
```

<a id="sym-801535"></a>

## FDisplayClusterViewport::GetOrCreateViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_EditorPreview.cpp, строка 63 · function

```
TSharedPtr<FSceneViewStateReference,ESPMode::ThreadSafe> FDisplayClusterViewport::GetOrCreateViewState(uint32 ViewIndex)
```

AST · строки 63–100

```
65 Если (!ShouldUseViewStates())
68   Вызывает ViewStates.Empty()
70   Возвращает nullptr
74 Объявляет — const uint32 MaxViewIndex = FMath::Max(0, Configuration->GetRenderFrameSettings().GetViewPerViewportAmount());
75 Если (ViewIndex >= MaxViewIndex)
77   Возвращает nullptr
80 Объявляет — int32 RequiredAmount = (int32)ViewIndex - ViewStates.Num() + 1;
81 Если (RequiredAmount > 0)
83   Вызывает ViewStates.AddDefaulted(RequiredAmount)
86 Если (!ViewStates[ViewIndex].IsValid())
88   Записывает в ViewStates[ViewIndex] значение MakeShared<FSceneViewStateReference>()
91 Если (ViewStates[ViewIndex]->GetReference() == NULL)
93   Объявляет — const UWorld* CurrentWorld = Configuration->GetCurrentWorld();
94   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = CurrentWorld ? CurrentWorld->GetFeatureLevel() : GMaxRHIFeatureLevel;
96   Вызывает ViewStates[ViewIndex]->Allocate(FeatureLevel)
99 Возвращает ViewStates[ViewIndex]
```

<a id="sym-801536"></a>

## FDisplayClusterViewport::GetClippingPlanes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 29 · function

```
FVector2D FDisplayClusterViewport::GetClippingPlanes() const
```

AST · строки 29–45

```
31 Объявляет — float NCP = (CustomNearClippingPlane >= 0) ? CustomNearClippingPlane : GNearClippingPlane;
36 Объявляет — float FCP = NCP;
39 Если (ProjectionPolicy)
41   Вызывает ProjectionPolicy->ApplyClippingPlanesOverrides(this, NCP, FCP)
44 Возвращает FVector2D(NCP, FCP)
```

<a id="sym-801537"></a>

## FDisplayClusterViewport::GetViewPointCameraEye

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 47 · function

```
bool FDisplayClusterViewport::GetViewPointCameraEye(const uint32 InContextNum,FVector & OutViewLocation,FRotator & OutViewRotation,FVector & OutViewOffset)
```

AST · строки 47–65

```
50 Если (UDisplayClusterCameraComponent* SceneCameraComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene))
53   Вызывает SceneCameraComponent->GetEyePosition(GetConfiguration(), OutViewLocation, OutViewRotation)
56   Записывает в OutViewOffset значение FDisplayClusterProjectionMath::GetStereoEyeOffset(OutViewRotation, GetStereoEyeOffsetDistance(InContextNum))
59   Обновляет OutViewLocation операцией += с OutViewOffset
61   Возвращает true
64 Возвращает false
```

<a id="sym-801538"></a>

## FDisplayClusterViewport::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 66 · function

```
bool FDisplayClusterViewport::CalculateView(const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const float WorldToMeters)
```

AST · строки 66–94

```
68 Если (Contexts.IsValidIndex(InContextNum))
76   Если (!Contexts[InContextNum].bCalculated)
78     Вызывает CalculateViewData(InContextNum, InOutViewLocation, InOutViewRotation, WorldToMeters)
81   Если (Contexts[InContextNum].bValidData)
86     Записывает в InOutViewLocation значение Contexts[InContextNum].ViewData.RenderLocation
87     Записывает в InOutViewRotation значение Contexts[InContextNum].ViewData.RenderRotation
89     Возвращает true
93 Возвращает false
```

<a id="sym-801539"></a>

## FDisplayClusterViewport::CalculateViewData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 96 · function

```
bool FDisplayClusterViewport::CalculateViewData(const uint32 InContextNum,const FVector & InViewLocation,const FRotator & InViewRotation,const float InWorldToMeters)
```

AST · строки 96–225

```
99 Объявляет — const float WorldToMeters = InWorldToMeters > 0 ? InWorldToMeters : Configuration->GetWorldToMeters();
101 Если (!PreCalculateViewData(InContextNum, InViewLocation, InViewRotation, WorldToMeters))
103   Возвращает false
106 Объявляет — FDisplayClusterViewport_Context& OutContext = Contexts[InContextNum];
109 Объявляет — const EDisplayClusterProjectionPolicyFlags ProjectionPolicyFlags = ProjectionPolicy->GetProjectionPolicyFlags(this, InContextNum);
112 Объявляет — FVector ViewLocation(InViewLocation);
113 Объявляет — FRotator ViewRotation(InViewRotation);
116 Записывает в OutContext.ViewData.CameraOrigin значение ViewLocation
117 Записывает в OutContext.ViewData.CameraRotation значение ViewRotation
120 Если (EnumHasAnyFlags(ProjectionPolicyFlags, EDisplayClusterProjectionPolicyFlags::UseEyeTracking))
123   Если (UDisplayClusterCameraComponent* SceneCameraComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene))
126     Вызывает SceneCameraComponent->GetEyePosition(GetConfiguration(), ViewLocation, ViewRotation)
131 Записывает в OutContext.ViewData.EyeOrigin значение ViewLocation
132 Записывает в OutContext.ViewData.EyeRotation значение ViewRotation
135 Объявляет — const float StereoEyeOffsetDistance = GetStereoEyeOffsetDistance(InContextNum);
136 Объявляет — FVector ViewOffset = FDisplayClusterProjectionMath::GetStereoEyeOffset(ViewRotation, StereoEyeOffsetDistance);
139 Обновляет ViewLocation операцией += с ViewOffset
142 Если (EnumHasAnyFlags(ProjectionPolicyFlags, EDisplayClusterProjectionPolicyFlags::UseLocalSpace))
144   Записывает в ViewRotation значение OutContext.OriginToWorld.InverseTransformRotation(ViewRotation.Quaternion()).Rotator()
147   Объявляет — const float ScaleWorldToGeometry = OutContext.GeometryToMeters / OutContext.WorldToMeters;
149   Записывает в ViewLocation значение OutContext.OriginToWorld.InverseTransformPosition(ViewLocation) * ScaleWorldToGeometry
150   Записывает в ViewOffset значение OutContext.OriginToWorld.InverseTransformPosition(ViewOffset) * ScaleWorldToGeometry
154 Если (!ProjectionPolicy->CalculateView(this, InContextNum, ViewLocation, ViewRotation, ViewOffset, WorldToMeters, OutContext.ProjectionData.ZNear, OutContext.ProjectionData.ZFar))
157   Возвращает false
161 Если (EnumHasAnyFlags(ProjectionPolicyFlags, EDisplayClusterProjectionPolicyFlags::UseLocalSpace))
163   Записывает в ViewRotation значение OutContext.OriginToWorld.TransformRotation(ViewRotation.Quaternion()).Rotator()
166   Объявляет — const float ScaleGeometryToWorld = OutContext.WorldToMeters / OutContext.GeometryToMeters;
168   Записывает в ViewLocation значение OutContext.OriginToWorld.TransformPosition(ViewLocation * ScaleGeometryToWorld)
172 Записывает в OutContext.ViewLocation значение ViewLocation
173 Записывает в OutContext.ViewRotation значение ViewRotation
177 Если (EnumHasAnyFlags(ProjectionPolicyFlags, EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature))
179   Объявляет — const UDisplayClusterCameraComponent* ConfigurationCameraComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration);
180   Объявляет — const UDisplayClusterCameraComponent* SceneCameraComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene);
181   Если (SceneCameraComponent && ConfigurationCameraComponent && ConfigurationCameraComponent->ShouldFollowCameraLocation())
183     Объявляет — FMinimalViewInfo CameraViewInfo;
184     Вызывает SceneCameraComponent->GetDesiredView(*Configuration, CameraViewInfo)
186     Объявляет — const FTransform CameraToWorld(CameraViewInfo.Rotation, CameraViewInfo.Location);
190     Объявляет — const FVector RootActorSpaceLocation = OutContext.RootActorToWorld.InverseTransformPosition(ViewLocation);
191     Объявляет — const FVector NewViewLocation = CameraToWorld.TransformPosition(RootActorSpaceLocation);
193     Объявляет — const FQuat RootActorSpaceRotation = OutContext.RootActorToWorld.InverseTransformRotation(ViewRotation.Quaternion());
194     Объявляет — const FRotator NewViewRotation = CameraToWorld.TransformRotation(RootActorSpaceRotation).Rotator();
197     Записывает в ViewLocation значение NewViewLocation
198     Записывает в ViewRotation значение NewViewRotation
203 Записывает в OutContext.ViewData.RenderLocation значение ViewLocation
204 Записывает в OutContext.ViewData.RenderRotation значение ViewRotation
207 Объявляет — const FVector RenderViewOffset = FDisplayClusterProjectionMath::GetStereoEyeOffset(ViewRotation, StereoEyeOffsetDistance);
208 Обновляет ViewLocation операцией -= с RenderViewOffset
209 Записывает в OutContext.ViewData.RenderCameraLocation значение ViewLocation
212 Объявляет — FMatrix ProjectionMatrix;
213 Если (!ProjectionPolicy->GetProjectionMatrix(this, InContextNum, ProjectionMatrix))
216   Возвращает false
219 Записывает в OutContext.ProjectionMatrix значение ProjectionMatrix
222 Записывает в OutContext.bValidData значение true
224 Возвращает true
```

<a id="sym-801540"></a>

## FDisplayClusterViewport::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 227 · function

```
bool FDisplayClusterViewport::GetProjectionMatrix(const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 227–240

```
229 Если (Contexts.IsValidIndex(InContextNum))
231   Если (Contexts[InContextNum].bValidData)
234     Записывает в OutPrjMatrix значение Contexts[InContextNum].GetRenderProjectionMatrix()
235     Возвращает true
239 Возвращает false
```

<a id="sym-801541"></a>

## FDisplayClusterViewport::CalculateProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 242 · function

```
void FDisplayClusterViewport::CalculateProjectionMatrix(const uint32 InContextNum,float Left,float Right,float Top,float Bottom,float ZNear,float ZFar,bool bIsAnglesInput)
```

AST · строки 242–337

```
244 Объявляет — const double n = ZNear;
245 Объявляет — const double f = ZFar;
248 Объявляет — const double MaxAngleDegree = 89;
249 Объявляет — const double MaxValue = FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(MaxAngleDegree, n);
252 Объявляет — double t = bIsAnglesInput ? FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(static_cast<double>(Top), n) : Top;
253 Объявляет — double b = bIsAnglesInput ? FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(static_cast<double>(Bottom), n) : Bottom;
254 Объявляет — double l = bIsAnglesInput ? FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(static_cast<double>(Left), n) : Left;
255 Объявляет — double r = bIsAnglesInput ? FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(static_cast<double>(Right), n) : Right;
260 Если (isnan(l) || isnan(r) || isnan(t) || isnan(b) || isnan(n) || isnan(f) || n <= 0)
262   Завершает вызов без значения
266 Если (l > r || b > t)
268   Завершает вызов без значения
272 Записывает в l значение FMath::Clamp(l, -MaxValue, MaxValue)
273 Записывает в r значение FMath::Clamp(r, -MaxValue, MaxValue)
274 Записывает в t значение FMath::Clamp(t, -MaxValue, MaxValue)
275 Записывает в b значение FMath::Clamp(b, -MaxValue, MaxValue)
279 Объявляет — const double OrigValues[] = {l, r, t, b};
280 Если (FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateProjectionAngles(CustomFrustumRuntimeSettings, l, r, t, b))
282   Объявляет — const bool bIsValidLimits = FMath::IsWithin(l, -MaxValue, MaxValue) && FMath::IsWithin(r, -MaxValue, MaxValue) && FMath::IsWithin(t, -MaxValue, MaxValue) && FMath::IsWithin(b, -MaxValue, MaxValue);
287   Если (!bIsValidLimits)
290     Записывает в CustomFrustumRuntimeSettings.bIsEnabled значение false
293     Записывает в l значение OrigValues[0]
294     Записывает в r значение OrigValues[1]
295     Записывает в t значение OrigValues[2]
296     Записывает в b значение OrigValues[3]
300 Вызывает FDisplayClusterProjectionMath::GetNonZeroFrustumRange(l, r, n)
301 Вызывает FDisplayClusterProjectionMath::GetNonZeroFrustumRange(b, t, n)
303 Записывает в Contexts[InContextNum].ProjectionMatrix значение FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix(l, r, t, b, n, f)
306 Объявляет — FDisplayClusterViewport_Context::FCachedProjectionData& CachedProjectionData = Contexts[InContextNum].ProjectionData;
307 Записывает в CachedProjectionData.bValid значение true
310 Записывает в CachedProjectionData.ProjectionAngles значение FVector4(l, r, t, b)
313 Записывает в CachedProjectionData.ZNear значение n
314 Записывает в CachedProjectionData.ZFar значение f
316 Если (FDisplayClusterViewport_OverscanRuntimeSettings::UpdateProjectionAngles(OverscanRuntimeSettings, l, r, t, b))
318   Если (FMath::IsWithin(l, -MaxValue, MaxValue) && FMath::IsWithin(r, -MaxValue, MaxValue) && FMath::IsWithin(t, -MaxValue, MaxValue) && FMath::IsWithin(b, -MaxValue, MaxValue) )
325     Записывает в Contexts[InContextNum].OverscanProjectionMatrix значение FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix(l, r, t, b, n, f)
328     Записывает в CachedProjectionData.bUseOverscan значение true
329     Записывает в CachedProjectionData.OverscanProjectionAngles значение FVector4(l, r, t, b)
331     Завершает вызов без значения
336 Записывает в OverscanRuntimeSettings.bIsEnabled значение false
```

<a id="sym-801542"></a>

## IDisplayClusterViewport::MakeProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Math.cpp, строка 342 · function

```
FMatrix IDisplayClusterViewport::MakeProjectionMatrix(float l,float r,float t,float b,float n,float f)
```

AST · строки 342–348

```
344 Возвращает FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix( static_cast<double>(l), static_cast<double>(r), static_cast<double>(t), static_cast<double>(b), static_cast<double>(n), static_cast<double>(f))
```

<a id="sym-801543"></a>

## FDisplayClusterViewport_OpenColorIO::FDisplayClusterViewport_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 26 · function

```
FDisplayClusterViewport_OpenColorIO::FDisplayClusterViewport_OpenColorIO(const FOpenColorIOColorConversionSettings & InDisplayConfiguration)
```

AST · строки 26–28

```
27 Инициализирует — : ConversionSettings(InDisplayConfiguration)
28 Пустое тело функции.
```

<a id="sym-801544"></a>

## FDisplayClusterViewport_OpenColorIO::~FDisplayClusterViewport_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 30 · function

```
FDisplayClusterViewport_OpenColorIO::~FDisplayClusterViewport_OpenColorIO()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-801545"></a>

## FDisplayClusterViewport_OpenColorIO::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 33 · function

```
void FDisplayClusterViewport_OpenColorIO::SetupSceneView(FSceneViewFamily & InOutViewFamily,FSceneView & InOutView)
```

AST · строки 33–49

```
35 Объявляет — FOpenColorIORenderPassResources PassResources = FOpenColorIORendering::GetRenderPassResources(ConversionSettings, InOutViewFamily.GetFeatureLevel());
36 Если (PassResources.IsValid())
38   Вызывает FOpenColorIORendering::PrepareView(InOutViewFamily, InOutView)
42 Вызывает ENQUEUE_RENDER_COMMAND(ProcessColorSpaceTransform)( [This = SharedThis(this), ResourcesRenderThread = MoveTemp(PassResources)](FRHICommandListImmediate& RHICmdList) { //Caches render thread resource to be used when applying configuration in PostRenderViewFamily_RenderThread This->CachedResourcesRenderThread = ResourcesRenderThread; } )
```

<a id="sym-801546"></a>

## FDisplayClusterViewport_OpenColorIO::SetupSceneView::__anon4e0b2bbc0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 44 · function

```
FDisplayClusterViewport_OpenColorIO::SetupSceneView::__anon4e0b2bbc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [This = SharedThis(this), ResourcesRenderThread = MoveTemp(PassResources)]
46 Записывает в This->CachedResourcesRenderThread значение ResourcesRenderThread
```

<a id="sym-801547"></a>

## FDisplayClusterViewport_OpenColorIO::IsConversionSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 51 · function

```
bool FDisplayClusterViewport_OpenColorIO::IsConversionSettingsEqual(const FOpenColorIOColorConversionSettings & InConversionSettings) const
```

AST · строки 51–54

```
53 Возвращает ConversionSettings.ToString() == InConversionSettings.ToString()
```

<a id="sym-801548"></a>

## FDisplayClusterViewport_OpenColorIO::GetGammaCorrection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 56 · function

```
float FDisplayClusterViewport_OpenColorIO::GetGammaCorrection(const struct FDisplayClusterColorEncoding & InColorEncoding)
```

AST · строки 56–72

```
60 Если (InColorEncoding.Premultiply == EDisplayClusterColorPremultiply::None)
62   Объявляет — const EDisplayClusterColorEncoding EqualEncoding = InColorEncoding.GetEqualEncoding();
63   Если (EqualEncoding == EDisplayClusterColorEncoding::Gamma)
66     Возвращает UTextureRenderTarget::GetDefaultDisplayGamma() / InColorEncoding.GammaValue
71 Возвращает 1.f
```

<a id="sym-801549"></a>

## FDisplayClusterViewport_OpenColorIO::GetTransformAlpha

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 74 · function

```
EOpenColorIOTransformAlpha FDisplayClusterViewport_OpenColorIO::GetTransformAlpha(const FDisplayClusterColorEncoding & InColorEncoding)
```

AST · строки 74–86

```
77 Выбор ветви — switch (InColorEncoding.Premultiply)
79   Ветка EDisplayClusterColorPremultiply::Premultiply
79     Возвращает EOpenColorIOTransformAlpha::Unpremultiply
80   Ветка EDisplayClusterColorPremultiply::InvertPremultiply
80     Возвращает EOpenColorIOTransformAlpha::InvertUnpremultiply
81   Ветка default
82     Выходит из ближайшего цикла или switch — break;
85 Возвращает EOpenColorIOTransformAlpha::None
85 Операция — ;
```

<a id="sym-801550"></a>

## FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 88 · function

```
bool FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread(const FDisplayClusterShadersTextureUtilsSettings & InTextureUtilsSettings,const TSharedRef<IDisplayClusterShadersTextureUtils> & InTextureUtils) const
```

AST · строки 88–139

```
92 Если (!CachedResourcesRenderThread.IsValid())
95   Вызывает InTextureUtils->Resolve(InTextureUtilsSettings)
97   Возвращает true
101 Объявляет — FRDGBuilder& GraphBuilder = InTextureUtils->GetOrCreateRDGBuilder();
103 Объявляет — bool bFinalPassResult = false;
104 Вызывает InTextureUtils->ForEachContextByPredicate([&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { // returns true if OCIO is applied. bFinalPassResult = true; // The OCIO output is in sRGB FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, Input.ToScreenPassTexture(), FScreenPassRenderTarget(Output.ToScreenPassTexture(), ERenderTargetLoadAction::EClear), CachedResourcesRenderThread, GetGammaCorrection(Input.ColorEncoding), GetTransformAlpha(Input.ColorEncoding) ); // Convert OCIO output(sRGB) to output color space if necessary. if (Output.ColorEncoding.GetEqualEncoding() != EDisplayClusterColorEncoding::sRGB) { // Convert OutputTexture color encoding from sRGB to Linear(Holdout): InTextureUtils->ResolveTextureContext( // Customize the settings by requesting a temporary input texture cloned from the output texture. { InTextureUtilsSettings , EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput }, // The input texture is empty, a temporary texture created from the output will be used instead. { {}, {EDisplayClusterColorEncoding::Gamma, Input.ColorEncoding.Premultiply} }, // The output texture already contains the OCIO result and will be used as input in this pass. Output ); } })
138 Возвращает true
```

<a id="sym-801551"></a>

## FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread::__anon4e0b2bbc0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 107 · function

```
FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread::__anon4e0b2bbc0202( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 107–136

```
104 Захват лямбды — [&]
109 Записывает в bFinalPassResult значение true
112 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, Input.ToScreenPassTexture(), FScreenPassRenderTarget(Output.ToScreenPassTexture(), ERenderTargetLoadAction::EClear), CachedResourcesRenderThread, GetGammaCorrection(Input.ColorEncoding), GetTransformAlpha(Input.ColorEncoding) )
124 Если (Output.ColorEncoding.GetEqualEncoding() != EDisplayClusterColorEncoding::sRGB)
127   Вызывает InTextureUtils->ResolveTextureContext( // Customize the settings by requesting a temporary input texture cloned from the output texture. { InTextureUtilsSettings , EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput }, // The input texture is empty, a temporary texture created from the output will be used instead. { {}, {EDisplayClusterColorEncoding::Gamma, Input.ColorEncoding.Premultiply} }, // The output texture already contains the OCIO result and will be used as input in this pass. Output )
```

<a id="sym-801552"></a>

## FDisplayClusterViewport_OpenColorIO::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.cpp, строка 142 · function

```
FScreenPassTexture FDisplayClusterViewport_OpenColorIO::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterColorEncoding & InColorEncoding,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 142–165

```
145 Объявляет — const FScreenPassTexture& SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, InOutInputs.GetInput(EPostProcessMaterialInput::SceneColor));
146 Вызывает check(SceneColor.IsValid())
147 Объявляет — FScreenPassRenderTarget Output = InOutInputs.OverrideOutput;
150 Если (!Output.IsValid())
152   Записывает в Output значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, SceneColor, View.GetOverwriteLoadAction(), TEXT("OCIORenderTarget"))
155 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, View, SceneColor, Output, CachedResourcesRenderThread, GetTransformAlpha(InColorEncoding) )
164 Возвращает MoveTemp(Output)
```

<a id="sym-801553"></a>

## FDisplayClusterViewport_OpenColorIO::FDisplayClusterViewport_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 32 · prototype

```
FDisplayClusterViewport_OpenColorIO::FDisplayClusterViewport_OpenColorIO(const FOpenColorIOColorConversionSettings & InDisplayConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801543)

<a id="sym-801554"></a>

## FDisplayClusterViewport_OpenColorIO::~FDisplayClusterViewport_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 33 · prototype

```
FDisplayClusterViewport_OpenColorIO::~FDisplayClusterViewport_OpenColorIO()
```

[Разбор связанной реализации](symbols-0802.md#sym-801544)

<a id="sym-801555"></a>

## FDisplayClusterViewport_OpenColorIO::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 43 · prototype

```
void FDisplayClusterViewport_OpenColorIO::SetupSceneView(FSceneViewFamily & InOutViewFamily,FSceneView & InOutView)
```

[Разбор связанной реализации](symbols-0802.md#sym-801545)

Комментарий исходника

```
Setup view for OCIO.

@param InOutViewFamily - [In,Out] ViewFamily.
@param InOutView       - [In,Out] View.

@return - none.
```

<a id="sym-801556"></a>

## FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 51 · prototype

```
bool FDisplayClusterViewport_OpenColorIO::AddPass_RenderThread(const struct FDisplayClusterShadersTextureUtilsSettings & InTextureUtilsSettings,const TSharedRef<class IDisplayClusterShadersTextureUtils> & TextureUtils) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801550)

Комментарий исходника

```
Add OCIO render pass.

@param TextureUtils   - resolving data

@return - true if success.
```

<a id="sym-801557"></a>

## FDisplayClusterViewport_OpenColorIO::PostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 56 · prototype

```
FScreenPassTexture FDisplayClusterViewport_OpenColorIO::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterColorEncoding & InColorEncoding,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

[Разбор связанной реализации](symbols-0802.md#sym-801552)

Комментарий исходника

```
This is a copy of FOpenColorIODisplayExtension::PostProcessPassAfterTonemap_RenderThread()
```

<a id="sym-801558"></a>

## FDisplayClusterViewport_OpenColorIO::IsConversionSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 65 · prototype

```
bool FDisplayClusterViewport_OpenColorIO::IsConversionSettingsEqual(const FOpenColorIOColorConversionSettings & InConversionSettings) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801547)

Комментарий исходника

```
Compare two OCIO configurations.

@param InConversionSettings - configuration to compare with.

@return - true if equal.
```

<a id="sym-801559"></a>

## FDisplayClusterViewport_OpenColorIO::GetConversionSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 68 · function

```
const FOpenColorIOColorConversionSettings & FDisplayClusterViewport_OpenColorIO::GetConversionSettings() const
```

Границы Ctags · строки 68–71

```
70 Возвращает ConversionSettings
```

<a id="sym-801560"></a>

## FDisplayClusterViewport_OpenColorIO::IsValid_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 74 · function

```
bool FDisplayClusterViewport_OpenColorIO::IsValid_RenderThread() const
```

Возвращает результат CachedResourcesRenderThread.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает CachedResourcesRenderThread.IsValid()
```

<a id="sym-801561"></a>

## FDisplayClusterViewport_OpenColorIO::GetGammaCorrection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 80 · prototype

```
float FDisplayClusterViewport_OpenColorIO::GetGammaCorrection(const FDisplayClusterColorEncoding & InColorEncoding)
```

[Разбор связанной реализации](symbols-0802.md#sym-801548)

Комментарий исходника

```
Gets the gamma correction for the OCIO shader from the InColorEncoding parameter.
```

<a id="sym-801562"></a>

## FDisplayClusterViewport_OpenColorIO::GetTransformAlpha

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_OpenColorIO.h, строка 83 · prototype

```
EOpenColorIOTransformAlpha FDisplayClusterViewport_OpenColorIO::GetTransformAlpha(const FDisplayClusterColorEncoding & InColorEncoding)
```

[Разбор связанной реализации](symbols-0802.md#sym-801549)

Комментарий исходника

```
Gets transform alpha value from the InColorEncoding parameter.
```

<a id="sym-801563"></a>

## FDisplayClusterViewport::ResetRuntimeParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 118 · function

```
void FDisplayClusterViewport::ResetRuntimeParameters(const UDisplayClusterConfigurationViewport * InConfigurationViewport)
```

AST · строки 118–147

```
121 Вызывает RenderSettings.BeginUpdateSettings()
122 Вызывает RenderSettingsICVFX.BeginUpdateSettings()
123 Вызывает PostRenderSettings.BeginUpdateSettings()
124 Вызывает VisibilitySettings.BeginUpdateSettings()
125 Вызывает CameraMotionBlur.BeginUpdateSettings()
126 Вызывает CameraDepthOfField.BeginUpdateSettings()
128 Записывает в OverscanRuntimeSettings значение FDisplayClusterViewport_OverscanRuntimeSettings()
129 Записывает в CustomFrustumRuntimeSettings значение FDisplayClusterViewport_CustomFrustumRuntimeSettings()
132 Объявляет — EDisplayClusterViewportMediaState AllMediaStates = EDisplayClusterViewportMediaState::None;
133 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterUpdateViewportMediaState().Broadcast(this, AllMediaStates)
136 Вызывает RenderSettings.AssignMediaStates(AllMediaStates)
139 Если (InConfigurationViewport && Configuration->IsICVFXEnabled())
141   Если (const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration->GetStageSettings())
144     Записывает в RenderSettingsICVFX.Flags значение InConfigurationViewport->GetViewportICVFXFlags(*StageSettings)
```

<a id="sym-801564"></a>

## FDisplayClusterViewport::IsInternalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 149 · function

```
bool FDisplayClusterViewport::IsInternalViewport() const
```

AST · строки 149–169

```
152 Если (EnumHasAnyFlags(GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource))
154   Возвращает true
158 Выбор ветви — switch (GetRenderSettings().TileSettings.GetType())
160   Ветка EDisplayClusterViewportTileType::None
161   Ветка EDisplayClusterViewportTileType::Source
162     Выходит из ближайшего цикла или switch — break;
164   Ветка default
165     Возвращает true
168 Возвращает false
```

<a id="sym-801565"></a>

## FDisplayClusterViewport::IsOuterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 171 · function

```
bool FDisplayClusterViewport::IsOuterViewport() const
```

AST · строки 171–191

```
174 Если (EnumHasAnyFlags(GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource))
176   Возвращает false
180 Выбор ветви — switch (GetRenderSettings().TileSettings.GetType())
182   Ветка EDisplayClusterViewportTileType::None
183   Ветка EDisplayClusterViewportTileType::Source
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Возвращает false
190 Возвращает true
```

<a id="sym-801566"></a>

## FDisplayClusterViewport::IsExternalRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 193 · function

```
bool FDisplayClusterViewport::IsExternalRendering() const
```

AST · строки 193–215

```
195 Если (PostRenderSettings.Replace.IsEnabled())
198   Возвращает true
201 Если (RenderSettings.IsViewportOverridden())
204   Возвращает true
208 Если (EnumHasAllFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
211   Возвращает true
214 Возвращает false
```

<a id="sym-801567"></a>

## FDisplayClusterViewport::ShouldDisableViewportResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 217 · function

```
bool FDisplayClusterViewport::ShouldDisableViewportResources() const
```

AST · строки 217–264

```
220 Если (RenderSettings.HasAnyMediaStates(EDisplayClusterViewportMediaState::Capture | EDisplayClusterViewportMediaState::Input))
224   Возвращает false
228 Если (Configuration->IsClusterNodeRenderingOffscreen() && Configuration->ShouldOptimizeOutOffscreenNodeResources() && !Configuration->GetRenderFrameSettings().CurrentNode.bHasBackbufferMediaOutput)
233   Если (IsOuterViewport())
237     Возвращает false
241   Возвращает true
245 Если (EnumHasAnyFlags(RenderSettingsICVFX.Flags, EDisplayClusterViewportICVFXFlags::CameraHasNoTargetViewports) && EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
249   Возвращает true
253 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile && !RenderSettings.TileSettings.HasAnyTileFlags(EDisplayClusterViewportTileFlags::AllowUnboundRender))
257   Если (!Configuration->IsPreviewRendering())
259     Возвращает true
263 Возвращает false
```

<a id="sym-801568"></a>

## FDisplayClusterViewport::IsRenderEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 266 · function

```
bool FDisplayClusterViewport::IsRenderEnabled() const
```

AST · строки 266–310

```
269 Если (ShouldDisableViewportResources())
271   Возвращает false
274 Если (IsExternalRendering())
278   Возвращает false
281 Если (RenderSettings.bSkipRendering)
286   Возвращает false
290 Выбор ветви — switch(RenderSettings.TileSettings.GetType())
292   Ветка EDisplayClusterViewportTileType::Tile
293   Ветка EDisplayClusterViewportTileType::None
295     Выходит из ближайшего цикла или switch — break;
297   Ветка default
299     Возвращает false
303 Если (!IsRenderEnabledByMedia())
306   Возвращает false
309 Возвращает true
```

<a id="sym-801569"></a>

## FDisplayClusterViewport::IsRenderEnabledByMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 312 · function

```
bool FDisplayClusterViewport::IsRenderEnabledByMedia() const
```

AST · строки 312–323

```
315 Если (RenderSettings.HasAnyMediaStates(EDisplayClusterViewportMediaState::Input))
319   Возвращает false
322 Возвращает true
```

<a id="sym-801570"></a>

## FDisplayClusterViewport::IsUsedByMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 325 · function

```
bool FDisplayClusterViewport::IsUsedByMedia() const
```

Возвращает результат RenderSettings.HasAnyMediaStates с аргументами EDisplayClusterViewportMediaState::Input | EDisplayClusterViewportMediaState::Capture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает RenderSettings.HasAnyMediaStates(EDisplayClusterViewportMediaState::Input | EDisplayClusterViewportMediaState::Capture)
```

<a id="sym-801571"></a>

## FDisplayClusterViewport::ShouldApplyMaxTextureConstraints

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 330 · function

```
bool FDisplayClusterViewport::ShouldApplyMaxTextureConstraints() const
```

AST · строки 330–339

```
332 Если (IsUsedByMedia())
335   Возвращает false
338 Возвращает true
```

<a id="sym-801572"></a>

## FDisplayClusterViewport::CanSplitIntoTiles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 341 · function

```
bool FDisplayClusterViewport::CanSplitIntoTiles() const
```

AST · строки 341–385

```
343 Если (!RenderSettings.bEnable || RenderSettings.bSkipRendering || RenderSettings.bFreezeRendering)
346   Возвращает false
350 Выбор ветви — switch(RenderSettings.TileSettings.GetType())
352   Ветка EDisplayClusterViewportTileType::Tile
353   Ветка EDisplayClusterViewportTileType::UnusedTile
354     Возвращает false
356   Ветка default
357     Выходит из ближайшего цикла или switch — break;
361 Если (RenderSettings.IsViewportHasParent())
363   Возвращает false
367 Если (IsExternalRendering())
369   Возвращает false
373 Если (IsUsedByMedia())
375   Возвращает false
379 Если (Configuration->IsMoviePipelineRendering())
381   Возвращает false
384 Возвращает true
```

<a id="sym-801573"></a>

## FDisplayClusterViewport::IsResourceUsedImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 387 · function

```
bool FDisplayClusterViewport::IsResourceUsedImpl(const EDisplayClusterViewportResource InResourceType) const
```

AST · строки 387–526

```
389 Если (Configuration->IsMoviePipelineRendering())
396   Если (ProjectionPolicy.IsValid() && ProjectionPolicy->IsWarpBlendSupported(this))
398     Выбор ветви — switch (InResourceType)
400       Ветка EDisplayClusterViewportResource::InputShaderResources
401         Возвращает true
403       Ветка EDisplayClusterViewportResource::AdditionalTargetableResources
404         Если (ProjectionPolicy->ShouldUseAdditionalTargetableResource(this))
406           Возвращает true
408         Выходит из ближайшего цикла или switch — break;
410       Ветка default
411         Выходит из ближайшего цикла или switch — break;
412     Операция — ;
415   Возвращает false
418 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
422   Если (InResourceType != EDisplayClusterViewportResource::RenderTargets)
424     Возвращает false
428 Если (InResourceType == EDisplayClusterViewportResource::RenderTargets)
431   Если (IsExternalRendering())
433     Возвращает false
437 Если (RenderSettings.IsViewportOverridden())
439   Выбор ветви — switch (RenderSettings.GetViewportOverrideMode())
442     Ветка EDisplayClusterViewportOverrideMode::All
443       Выбор ветви — switch (InResourceType)
445         Ветка EDisplayClusterViewportResource::RenderTargets
446         Ветка EDisplayClusterViewportResource::InputShaderResources
447         Ветка EDisplayClusterViewportResource::MipsShaderResources
448         Ветка EDisplayClusterViewportResource::AdditionalTargetableResources
449           Возвращает false
451         Ветка default
452           Выходит из ближайшего цикла или switch — break;
454       Выходит из ближайшего цикла или switch — break;
457     Ветка EDisplayClusterViewportOverrideMode::InternalViewportResources
458       Выбор ветви — switch (InResourceType)
460         Ветка EDisplayClusterViewportResource::RenderTargets
461         Ветка EDisplayClusterViewportResource::InputShaderResources
462         Ветка EDisplayClusterViewportResource::MipsShaderResources
463           Возвращает false
465         Ветка default
466           Выходит из ближайшего цикла или switch — break;
468       Выходит из ближайшего цикла или switch — break;
470     Ветка EDisplayClusterViewportOverrideMode::InternalRTT
472       Если (InResourceType == EDisplayClusterViewportResource::RenderTargets)
474         Возвращает false
476       Выходит из ближайшего цикла или switch — break;
478     Ветка default
479       Выходит из ближайшего цикла или switch — break;
484 Выбор ветви — switch (InResourceType)
486   Ветка EDisplayClusterViewportResource::AdditionalTargetableResources
488     Если (ProjectionPolicy.IsValid() && ProjectionPolicy->ShouldUseAdditionalTargetableResource(this))
490       Возвращает true
493     Возвращает false
496   Ветка EDisplayClusterViewportResource::OutputPreviewTargetableResources
497   Ветка EDisplayClusterViewportResource::OutputFrameTargetableResources
499     Возвращает RenderSettings.bEnable && RenderSettings.bVisible
501   Ветка EDisplayClusterViewportResource::AdditionalFrameTargetableResources
503     Если (RenderSettings.bEnable && RenderSettings.bVisible)
507       Если (ViewportRemap.IsUsed())
509         Возвращает true
513       Если (Configuration->GetRenderFrameSettings().bUseAdditionalFrameTargetableForPostprocess)
515         Возвращает true
519     Возвращает false
521   Ветка default
522     Выходит из ближайшего цикла или switch — break;
525 Возвращает true
```

<a id="sym-801574"></a>

## FDisplayClusterViewport::IsResourceUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 528 · function

```
bool FDisplayClusterViewport::IsResourceUsed(const EDisplayClusterViewportResource InResourceType) const
```

AST · строки 528–577

```
530 Если (RenderSettings.bSkipRendering)
535   Возвращает false
539 Если (ShouldDisableViewportResources())
541   Возвращает false
545 Если (Configuration->IsClusterNodeRenderingOffscreen() && Configuration->ShouldOptimizeOutOffscreenNodeResources() && !Configuration->GetRenderFrameSettings().CurrentNode.bHasBackbufferMediaOutput)
550   Выбор ветви — switch (InResourceType)
552     Ветка EDisplayClusterViewportResource::OutputFrameTargetableResources
553     Ветка EDisplayClusterViewportResource::AdditionalFrameTargetableResources
556       Если (IsOuterViewport())
560         Выходит из ближайшего цикла или switch — break;
564       Возвращает false
566     Ветка default
567       Выходит из ближайшего цикла или switch — break;
571 Если (!IsResourceUsedImpl(InResourceType))
573   Возвращает false
576 Возвращает true
```

<a id="sym-801575"></a>

## FDisplayClusterViewport::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 579 · function

```
bool FDisplayClusterViewport::ShouldUseFullSizeFrameTargetableResource() const
```

AST · строки 579–592

```
581 Если (Configuration->GetRenderFrameSettings().bUseFullSizeFrameTargetableForPostprocess)
583   Возвращает true
586 Если (ViewportRemap.IsUsed())
588   Возвращает true
591 Возвращает false
```

<a id="sym-801576"></a>

## FDisplayClusterViewport::ShouldFreezeRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 594 · function

```
bool FDisplayClusterViewport::ShouldFreezeRender() const
```

AST · строки 594–629

```
597 Если (Configuration->IsRootActorExclusivelyLocked())
599   Возвращает false
603 Если (Configuration->GetRenderFrameSettings().IsPreviewFreezeRender())
605   Возвращает true
609 Если (const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration->GetStageSettings())
611   Если (StageSettings->bFreezeRenderOuterViewports)
614     Если (!IsInternalViewport())
616       Возвращает true
620     Если (!StageSettings->Lightcard.bIgnoreOuterViewportsFreezingForLightcards && EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
623       Возвращает true
628 Возвращает false
```

<a id="sym-801577"></a>

## FDisplayClusterViewport::ShouldUseViewStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 631 · function

```
bool FDisplayClusterViewport::ShouldUseViewStates() const
```

AST · строки 631–686

```
634 Выбор ветви — switch (Configuration->GetRenderFrameSettings().RenderMode)
638   Ветка EDisplayClusterRenderFrameMode::MRQ_Mono
639   Ветка EDisplayClusterRenderFrameMode::MRQ_Stereo
640     Возвращает false
643   Ветка EDisplayClusterRenderFrameMode::MRG_Mono
644   Ветка EDisplayClusterRenderFrameMode::MRG_Stereo
645     Возвращает false
648   Ветка EDisplayClusterRenderFrameMode::PreviewProxyHitInScene
649   Ветка EDisplayClusterRenderFrameMode::PreviewInScene
652     Если (GDisplayClusterPreviewEnableViewState == 0)
654       Возвращает false
658     Если (GDisplayClusterPreviewEnableConfiguratorViewState == 0 && Configuration->IsCurrentWorldHasAnyType(EWorldType::EditorPreview))
660       Возвращает false
663     Выходит из ближайшего цикла или switch — break;
665   Ветка default
666     Выходит из ближайшего цикла или switch — break;
672 Если (!GDisplayClusterEnableViewStateForChromakey && EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Chromakey))
675   Возвращает false
679 Если (!GDisplayClusterEnableViewStateForLightCard && EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
682   Возвращает false
685 Возвращает true
```

<a id="sym-801578"></a>

## FDisplayClusterViewport::IsOpenColorIOEquals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 688 · function

```
bool FDisplayClusterViewport::IsOpenColorIOEquals(const FDisplayClusterViewport & InViewport) const
```

AST · строки 688–708

```
690 Объявляет — bool bEnabledOCIO_1 = OpenColorIO.IsValid();
691 Объявляет — bool bEnabledOCIO_2 = InViewport.OpenColorIO.IsValid();
693 Если (bEnabledOCIO_1 == bEnabledOCIO_2)
695   Если (!bEnabledOCIO_1)
698     Возвращает true
701   Если (OpenColorIO->IsConversionSettingsEqual(InViewport.OpenColorIO->GetConversionSettings()))
703     Возвращает true
707 Возвращает false
```

<a id="sym-801579"></a>

## FDisplayClusterViewport::GetPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 736 · function

```
uint8 FDisplayClusterViewport::GetPriority() const
```

AST · строки 736–770

```
738 Объявляет — uint8 OutOrder = 0;
741 Выбор ветви — switch (RenderSettings.TileSettings.GetType())
743   Ветка EDisplayClusterViewportTileType::Source
744     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportPriority::TileSource
745     Выходит из ближайшего цикла или switch — break;
746   Ветка EDisplayClusterViewportTileType::Tile
747   Ветка EDisplayClusterViewportTileType::UnusedTile
748     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportPriority::Tile
749     Выходит из ближайшего цикла или switch — break;
751   Ветка EDisplayClusterViewportTileType::None
752     Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportPriority::TileDisable
753     Выходит из ближайшего цикла или switch — break;
755   Ветка default
756     Выходит из ближайшего цикла или switch — break;
759 Если (RenderSettings.IsViewportHasParent())
761   Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportPriority::Linked
764 Если (RenderSettings.IsViewportOverridden())
766   Обновляет OutOrder операцией += с (uint8)EDisplayClusterViewportPriority::Overriden
769 Возвращает OutOrder
```

<a id="sym-801580"></a>

## FDisplayClusterViewport::ShouldUseLumenPerView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_Rules.cpp, строка 772 · function

```
bool FDisplayClusterViewport::ShouldUseLumenPerView() const
```

AST · строки 772–842

```
774 Выбор ветви — switch (RenderSettings.CaptureMode)
776   Ветка EDisplayClusterViewportCaptureMode::Chromakey
777   Ветка EDisplayClusterViewportCaptureMode::Lightcard
779     Возвращает false
781   Ветка default
782     Выходит из ближайшего цикла или switch — break;
785 Объявляет — const EDisplayClusterLumenPerView LumenPerViewMode = (EDisplayClusterLumenPerView)FMath::Clamp( GDisplayClusterLumenPerView, 0, (uint8)EDisplayClusterLumenPerView::MAX);
788 Выбор ветви — switch (LumenPerViewMode)
791   Ветка EDisplayClusterLumenPerView::UseOnlyInCluster
792     Возвращает !Configuration->IsPreviewRendering()
795   Ветка EDisplayClusterLumenPerView::UseOnlyInPreview
796     Возвращает Configuration->IsPreviewRendering()
799   Ветка EDisplayClusterLumenPerView::UseOnlyForICVXFCameraInCluster
800     Если (Configuration->IsPreviewRendering())
803       Возвращает false
807     Если (EnumHasAnyFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
809       Возвращает true
813     Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
815       Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
817         Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> SourceViewport = ViewportManager->ImplFindViewport(RenderSettings.TileSettings.GetSourceViewportId());
820         Если (SourceViewport.IsValid())
822           Если (EnumHasAnyFlags(SourceViewport->RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
824             Возвращает true
831     Возвращает false
834   Ветка EDisplayClusterLumenPerView::UseEverywhere
835     Возвращает true
837   Ветка default
838     Выходит из ближайшего цикла или switch — break;
841 Возвращает false
```

<a id="sym-801581"></a>

## UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 43 · function

```
void UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromCameraComponent(UCameraComponent * InCameraComponent,float * OutCustomNearClippingPlane)
```

AST · строки 43–66

```
46 Если (OutCustomNearClippingPlane)
48   Записывает в *OutCustomNearClippingPlane значение -1
51   Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(InCameraComponent))
54     Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(CineCameraComponent))
57       Записывает в CineCameraComponent значение ICVFXCameraComponent->GetActualCineCameraComponent()
60     Если (CineCameraComponent && CineCameraComponent->bOverride_CustomNearClippingPlane)
62       Записывает в *OutCustomNearClippingPlane значение CineCameraComponent->CustomNearClippingPlane
```

<a id="sym-801582"></a>

## UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 72 · function

```
void UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromActor(AActor * InActor,float * OutCustomNearClippingPlane)
```

AST · строки 72–86

```
74 Если (OutCustomNearClippingPlane)
76   Записывает в *OutCustomNearClippingPlane значение -1.0f
78   Объявляет — TArray<UCameraComponent*> CameraComponents;
79   Вызывает InActor->GetComponents<UCameraComponent>(CameraComponents, true)
81   Если (CameraComponents.IsValidIndex(0))
83     Вызывает GetCustomNCPFromCameraComponent(CameraComponents[0], OutCustomNearClippingPlane)
```

<a id="sym-801583"></a>

## IDisplayClusterViewport::GetCameraComponentView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 92 · function

```
bool IDisplayClusterViewport::GetCameraComponentView(UCameraComponent * InCameraComponent,const float InDeltaTime,const bool bUseCameraPostprocess,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane)
```

AST · строки 92–112

```
94 Если (!InCameraComponent)
97   Возвращает false
100 Вызывает InCameraComponent->GetCameraView(InDeltaTime, InOutViewInfo)
102 Если (!bUseCameraPostprocess)
104   Записывает в InOutViewInfo.PostProcessSettings значение FPostProcessSettings()
105   Записывает в InOutViewInfo.PostProcessBlendWeight значение 0.0f
109 Вызывает UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromCameraComponent(InCameraComponent, OutCustomNearClippingPlane)
111 Возвращает true
```

<a id="sym-801584"></a>

## IDisplayClusterViewport::GetPlayerCameraView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 114 · function

```
bool IDisplayClusterViewport::GetPlayerCameraView(UWorld * InWorld,const bool bUseCameraPostprocess,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane)
```

AST · строки 114–158

```
116 Если (!InWorld)
118   Возвращает false
121 Объявляет — APlayerController* const LocalPlayerController = InWorld->GetFirstPlayerController();
122 Если (!LocalPlayerController)
124   Возвращает false
127 Объявляет — const TObjectPtr<APlayerCameraManager> LocalPlayerCameraManager = LocalPlayerController->PlayerCameraManager;
128 Если (LocalPlayerCameraManager == nullptr)
130   Возвращает false
134 Записывает в InOutViewInfo значение LocalPlayerCameraManager->GetCameraCacheView()
136 Если (!bUseCameraPostprocess)
138   Записывает в InOutViewInfo.PostProcessSettings значение FPostProcessSettings()
139   Записывает в InOutViewInfo.PostProcessBlendWeight значение 0.0f
143 Записывает в InOutViewInfo.FOV значение LocalPlayerCameraManager->GetFOVAngle()
144 Вызывает LocalPlayerCameraManager->GetCameraViewPoint(/*out*/ InOutViewInfo.Location, /*out*/ InOutViewInfo.Rotation)
146 Если (OutCustomNearClippingPlane)
149   Записывает в *OutCustomNearClippingPlane значение -1.0f
151   Если (AActor* ViewActor = LocalPlayerController->GetViewTarget())
153     Вызывает UE::DisplayClusterViewport::ViewPoint::GetCustomNCPFromActor(ViewActor, OutCustomNearClippingPlane)
157 Возвращает true
```

<a id="sym-801585"></a>

## FDisplayClusterViewport::GetViewPointCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 163 · function

```
UDisplayClusterCameraComponent * FDisplayClusterViewport::GetViewPointCameraComponent(const EDisplayClusterRootActorType InRootActorType) const
```

AST · строки 163–219

```
165 Объявляет — ADisplayClusterRootActor* RootActor = Configuration->GetRootActor(InRootActorType);
166 Если (!RootActor)
168   Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent_NoRootActorFound))
170     Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Viewport '%ls' has no root actor found", *GetId())
173   Возвращает nullptr
176 Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent_NoRootActorFound)
178 Если (!ProjectionPolicy.IsValid())
181   Возвращает nullptr
184 Если (!Configuration->IsSceneOpened())
186   Возвращает nullptr
190 Объявляет — const FString& CameraId = GetRenderSettings().CameraId;
191 Если (CameraId.Len() > 0)
193   Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent_HasAssignedViewPoint))
195     Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Viewport '%ls' has assigned ViewPoint '%ls'", *GetId(), *CameraId)
198 Иначе
200   Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent_HasAssignedViewPoint)
204 Если (UDisplayClusterCameraComponent* const ViewCamera = (CameraId.IsEmpty() ? RootActor->GetDefaultCamera() : RootActor->GetComponentByName<UDisplayClusterCameraComponent>(CameraId)))
208   Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent)
210   Возвращает ViewCamera
213 Если (CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::GetViewPointCameraComponent_NotFound))
215   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "ViewPoint '%ls' is not found for viewport '%ls'. The default viewpoint will be used.", *CameraId, *GetId())
218 Возвращает CameraId.IsEmpty() ? nullptr : RootActor->GetDefaultCamera()
```

<a id="sym-801586"></a>

## FDisplayClusterViewport::GetCameraViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 221 · function

```
bool FDisplayClusterViewport::GetCameraViewPoint(FMinimalViewInfo & InOutViewInfo)
```

AST · строки 221–250

```
224 Если (GDisplayClusterEnableViewInfoCaches && CurrentFrameData.CachedCameraViewInfo.IsSet())
226   Записывает в InOutViewInfo значение CurrentFrameData.CachedCameraViewInfo.GetValue()
227   Возвращает true
231 Объявляет — UDisplayClusterCameraComponent* ViewPointComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene);
232 Если (!ViewPointComponent)
234   Возвращает false
238 Вызывает ViewPointComponent->GetDesiredView(*Configuration, InOutViewInfo, &CustomNearClippingPlane)
241 Если (ProjectionPolicy.IsValid())
243   Вызывает ProjectionPolicy->SetupProjectionViewPoint(this, Configuration->GetRootActorWorldDeltaSeconds(), InOutViewInfo, &CustomNearClippingPlane)
247 Записывает в CurrentFrameData.CachedCameraViewInfo значение InOutViewInfo
249 Возвращает true
```

<a id="sym-801587"></a>

## FDisplayClusterViewport::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 252 · function

```
bool FDisplayClusterViewport::SetupViewPoint(const uint32 InContextNum,FMinimalViewInfo & InOutViewInfo)
```

AST · строки 252–370

```
255 Если (GDisplayClusterEnableViewInfoCaches && Contexts.IsValidIndex(InContextNum) && Contexts[InContextNum].CachedViewPoint.IsSet())
257   Записывает в InOutViewInfo значение Contexts[InContextNum].CachedViewPoint.GetValue()
259   Возвращает true
262 Если (!GetCameraViewPoint(InOutViewInfo))
264   Возвращает false
268 Вызывает InOutViewInfo.ClearOverscan()
271 Записывает в InOutViewInfo.PerspectiveNearClipPlane значение GetClippingPlanes().X
273 Если (!Contexts.IsValidIndex(InContextNum))
275   Возвращает false
278 Объявляет — const FDisplayClusterViewport_Context& SrcContext = Contexts[InContextNum];
283 Если (!CalculateView(InContextNum, InOutViewInfo.Location, InOutViewInfo.Rotation, 0.f))
285   Возвращает false
289 Записывает в InOutViewInfo.Location значение SrcContext.ViewData.RenderCameraLocation
299 Объявляет — const FMatrix& P = SrcContext.GetRenderProjectionMatrix();
300 Объявляет — const float mx = P.M[0][0];
301 Объявляет — const float my = P.M[1][1];
304 Записывает в InOutViewInfo.FOV значение 2.f * FMath::RadiansToDegrees(FMath::Atan(1.f / mx))
305 Записывает в InOutViewInfo.AspectRatio значение my / mx
309 Записывает в InOutViewInfo.bConstrainAspectRatio значение true
310 Вызывает InOutViewInfo.AspectRatioAxisConstraint.Reset()
313 Записывает в InOutViewInfo.OffCenterProjectionOffset.X значение -P.M[2][0]
314 Записывает в InOutViewInfo.OffCenterProjectionOffset.Y значение -P.M[2][1]
321 Ветка препроцессора — #if DISPLAYCLUSTER_VALIDATE_PROJECTION_ENCODING
322   Объявляет — FMatrix ProjectionMatrix = InOutViewInfo.CalculateProjectionMatrix();
323   Если (!FDisplayClusterProjectionMath::MatricesNearlyEqual( ProjectionMatrix, SrcContext.GetRenderProjectionMatrix()))
326     Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "nDisplay projection matrix encoding mismatch for viewport '%ls'.\n  Computed: %ls\n  Expected: %ls", *GetId(), *ProjectionMatrix.ToString(), *SrcContext.GetRenderProjectionMatrix().ToString() )
336 Если (PreviousFrameData.Contexts.IsValidIndex(InContextNum))
338   Объявляет — const FDisplayClusterViewport_Context& PrevFrameContext = PreviousFrameData.Contexts[InContextNum];
339   Записывает в InOutViewInfo.PreviousViewTransform значение FTransform( PrevFrameContext.ViewData.RenderRotation, PrevFrameContext.ViewData.RenderCameraLocation)
346 Если (InOutViewInfo.PostProcessSettings.DepthOfFieldFocalDistance > 0.0f)
356   Объявляет — const FMatrix ProjectionMatrix = InOutViewInfo.CalculateProjectionMatrix();
358   Объявляет — FDisplayClusterViewport_Context& DestContext = Contexts[InContextNum];
360   Записывает в DestContext.DepthOfField.SensorFocalLength значение 0.5f * InOutViewInfo.PostProcessSettings.DepthOfFieldSensorWidth * ProjectionMatrix.M[0][0]
363   Записывает в DestContext.DepthOfField.SqueezeFactor значение FMath::Clamp(InOutViewInfo.PostProcessSettings.DepthOfFieldSqueezeFactor, 1.0f, 2.0f)
367 Записывает в Contexts[InContextNum].CachedViewPoint значение InOutViewInfo
369 Возвращает true
```

<a id="sym-801588"></a>

## FDisplayClusterViewport::PreCalculateViewData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 372 · function

```
bool FDisplayClusterViewport::PreCalculateViewData(const uint32 InContextNum,const FVector & InViewLocation,const FRotator & InViewRotation,const float WorldToMeters)
```

AST · строки 372–422

```
374 Вызывает check(Contexts.IsValidIndex(InContextNum))
376 Объявляет — FDisplayClusterViewport_Context& OutContext = Contexts[InContextNum];
379 Записывает в OutContext.bValidData значение false
380 Записывает в OutContext.bCalculated значение true
383 Если (const ADisplayClusterRootActor* SceneRootActor = GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Scene))
385   Записывает в OutContext.RootActorToWorld значение SceneRootActor->GetTransform()
387 Иначе
390   Возвращает false
393 Если (!ProjectionPolicy)
395   Возвращает false
399 Если (USceneComponent* const OriginComponent = ProjectionPolicy->GetOriginComponent())
402   Записывает в OutContext.OriginToWorld значение OriginComponent->GetComponentTransform()
406 Записывает в OutContext.WorldToMeters значение WorldToMeters
407 Записывает в OutContext.GeometryToMeters значение ProjectionPolicy->GetGeometryToMeters(this, WorldToMeters)
410 Объявляет — const FVector2D ClipingPlanes = GetClippingPlanes();
411 Записывает в OutContext.ProjectionData.ZNear значение ClipingPlanes.X
412 Записывает в OutContext.ProjectionData.ZFar значение ClipingPlanes.Y
415 Объявляет — const float ScaleGeometryToWorld = OutContext.WorldToMeters / OutContext.GeometryToMeters;
418 Объявляет — const FVector OriginLocationOffsetInGeometryUnits = ProjectionPolicy->GetOriginLocationOffsetInGeometryUnits(this);
419 Вызывает OutContext.OriginToWorld.AddToTranslation(OriginLocationOffsetInGeometryUnits * ScaleGeometryToWorld)
421 Возвращает true
```

<a id="sym-801589"></a>

## FDisplayClusterViewport::GetStereoEyeOffsetDistance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_ViewPoint.cpp, строка 424 · function

```
float FDisplayClusterViewport::GetStereoEyeOffsetDistance(const uint32 InContextNum)
```

AST · строки 424–479

```
426 Объявляет — float StereoEyeOffsetDistance = 0.f;
428 Если (UDisplayClusterCameraComponent* ConfigurationCameraComponent = GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration))
430   Операция — enum EDisplayClusterEyeType : int32 { StereoLeft = 0, Mono = 1, StereoRight = 2, COUNT }
439   Объявляет — const float CfgEyeDist = ConfigurationCameraComponent->GetInterpupillaryDistance();
440   Объявляет — const float EyeOffset = CfgEyeDist / 2.f;
441   Объявляет — const float EyeOffsetValues[] = { -EyeOffset, 0.f, EyeOffset };
445   Объявляет — const int32 ViewPerViewportAmount = Configuration->GetRenderFrameSettings().GetViewPerViewportAmount();
446   Объявляет — const EDisplayClusterEyeType EyeType = (ViewPerViewportAmount < 2) ? EDisplayClusterEyeType::Mono : (InContextNum == 0) ? EDisplayClusterEyeType::StereoLeft : EDisplayClusterEyeType::StereoRight;
450   Объявляет — float PassOffset = 0.f;
452   Если (EyeType == EDisplayClusterEyeType::Mono)
458     Объявляет — const EDisplayClusterEyeStereoOffset CfgEyeOffset = ConfigurationCameraComponent->GetStereoOffset();
459     Объявляет — const int32 EyeOffsetIdx = (CfgEyeOffset == EDisplayClusterEyeStereoOffset::None ? 0 : (CfgEyeOffset == EDisplayClusterEyeStereoOffset::Left ? -1 : 1));
463     Записывает в PassOffset значение EyeOffsetValues[EyeOffsetIdx + 1]
465     Записывает в StereoEyeOffsetDistance значение PassOffset
467   Иначе
470     Записывает в PassOffset значение EyeOffsetValues[EyeType]
473     Объявляет — const bool CfgEyeSwap = ConfigurationCameraComponent->GetSwapEyes();
474     Записывает в StereoEyeOffsetDistance значение (CfgEyeSwap ? -PassOffset : PassOffset)
478 Возвращает StereoEyeOffsetDistance
```

<a id="sym-801590"></a>

## FDisplayClusterViewport_VisibilitySettings::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.cpp, строка 11 · function

```
void FDisplayClusterViewport_VisibilitySettings::SetupSceneView(const FDisplayClusterViewport & Owner,FSceneView & InOutView) const
```

AST · строки 11–68

```
13 Объявляет — const TSet<FPrimitiveComponentId>& RootActorHidePrimitivesList = Owner.Configuration->GetRootActorHidePrimitivesList();
15 Выбор ветви — switch (VisibilityMode)
17   Ветка EDisplayClusterViewport_VisibilityMode::ShowOnly
19     Вызывает InOutView.ShowOnlyPrimitives.Emplace()
20     Перебор — for (const FPrimitiveComponentId& ComponentId : ComponentsList)
23       Если (RootActorHidePrimitivesList.Contains(ComponentId))
25         Переходит к следующей итерации — continue;
29       Если (ExcludedComponents.Contains(ComponentId))
31         Переходит к следующей итерации — continue;
34       Вызывает InOutView.ShowOnlyPrimitives->Add(ComponentId)
37     Завершает вызов без значения
39   Ветка EDisplayClusterViewport_VisibilityMode::Hide
42     Если (!ExcludedComponents.IsEmpty())
44       Перебор — for (const FPrimitiveComponentId& ComponentId : ComponentsList)
47         Если (ExcludedComponents.Contains(ComponentId))
49           Переходит к следующей итерации — continue;
52         Вызывает InOutView.HiddenPrimitives.Add(ComponentId)
55       Выходит из ближайшего цикла или switch — break;
58     Вызывает InOutView.HiddenPrimitives.Append(ComponentsList)
59     Выходит из ближайшего цикла или switch — break;
62   Ветка default
63     Выходит из ближайшего цикла или switch — break;
67 Вызывает InOutView.HiddenPrimitives.Append(RootActorHidePrimitivesList)
```

<a id="sym-801591"></a>

## FDisplayClusterViewport_VisibilitySettings::~FDisplayClusterViewport_VisibilitySettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 25 · prototype

```
FDisplayClusterViewport_VisibilitySettings::~FDisplayClusterViewport_VisibilitySettings()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801592"></a>

## FDisplayClusterViewport_VisibilitySettings::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 29 · function

```
void FDisplayClusterViewport_VisibilitySettings::BeginUpdateSettings()
```

AST · строки 29–34

```
31 Записывает в VisibilityMode значение EDisplayClusterViewport_VisibilityMode::None
32 Вызывает ComponentsList.Empty()
33 Вызывает ExcludedComponents.Empty()
```

<a id="sym-801593"></a>

## FDisplayClusterViewport_VisibilitySettings::GetComponentsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 37 · function

```
const TSet<FPrimitiveComponentId> & FDisplayClusterViewport_VisibilitySettings::GetComponentsList() const
```

Границы Ctags · строки 37–40

```
39 Возвращает ComponentsList
```

<a id="sym-801594"></a>

## FDisplayClusterViewport_VisibilitySettings::SetVisibilityModeAndComponentsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 43 · function

```
void FDisplayClusterViewport_VisibilitySettings::SetVisibilityModeAndComponentsList(EDisplayClusterViewport_VisibilityMode InVisibilityMode,const TSet<FPrimitiveComponentId> & InComponentsList)
```

AST · строки 43–48

```
46 Записывает в VisibilityMode значение InVisibilityMode
47 Записывает в ComponentsList значение InComponentsList
```

<a id="sym-801595"></a>

## FDisplayClusterViewport_VisibilitySettings::AppendVisibilityComponentsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 51 · function

```
bool FDisplayClusterViewport_VisibilitySettings::AppendVisibilityComponentsList(EDisplayClusterViewport_VisibilityMode InVisibilityMode,const TSet<FPrimitiveComponentId> & InComponentsList)
```

AST · строки 51–61

```
53 Если (VisibilityMode == InVisibilityMode)
55   Вызывает ComponentsList.Append(InComponentsList)
57   Возвращает true
60 Возвращает false
```

<a id="sym-801596"></a>

## FDisplayClusterViewport_VisibilitySettings::AddExcludedComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 64 · function

```
void FDisplayClusterViewport_VisibilitySettings::AddExcludedComponents(const TSet<FPrimitiveComponentId> & InComponentsList)
```

Передаёт управление ExcludedComponents.Append с аргументами InComponentsList. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ExcludedComponents.Append(InComponentsList)
```

<a id="sym-801597"></a>

## FDisplayClusterViewport_VisibilitySettings::IsVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 70 · function

```
bool FDisplayClusterViewport_VisibilitySettings::IsVisible() const
```

AST · строки 70–78

```
72 Если (VisibilityMode == EDisplayClusterViewport_VisibilityMode::ShowOnly && ComponentsList.IsEmpty())
74   Возвращает false
77 Возвращает true
```

<a id="sym-801598"></a>

## FDisplayClusterViewport_VisibilitySettings::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport_VisibilitySettings.h, строка 81 · prototype

```
void FDisplayClusterViewport_VisibilitySettings::SetupSceneView(const FDisplayClusterViewport & Owner,FSceneView & InOutView) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801590)

Комментарий исходника

```
Configure InOutView using the viewport settings.
```

<a id="sym-801599"></a>

## FDisplayClusterViewportLightCardManager::FDisplayClusterViewportLightCardManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 31 · function

```
FDisplayClusterViewportLightCardManager::FDisplayClusterViewportLightCardManager(const TSharedRef<const FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 31–34

```
32 Инициализирует — : Configuration(InConfiguration) , LightCardManagerProxy(MakeShared<FDisplayClusterViewportLightCardManagerProxy, ESPMode::ThreadSafe>())
34 Пустое тело функции.
```

<a id="sym-801600"></a>

## FDisplayClusterViewportLightCardManager::~FDisplayClusterViewportLightCardManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 36 · function

```
FDisplayClusterViewportLightCardManager::~FDisplayClusterViewportLightCardManager()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Release()
```

<a id="sym-801601"></a>

## FDisplayClusterViewportLightCardManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 41 · function

```
void FDisplayClusterViewportLightCardManager::Release()
```

AST · строки 41–52

```
44 Вызывает check(IsInGameThread())
47 Вызывает ReleaseUVLightCardData(EDisplayClusterUVLightCardType::Under)
48 Вызывает ReleaseUVLightCardResource(EDisplayClusterUVLightCardType::Under)
50 Вызывает ReleaseUVLightCardData(EDisplayClusterUVLightCardType::Over)
51 Вызывает ReleaseUVLightCardResource(EDisplayClusterUVLightCardType::Over)
```

<a id="sym-801602"></a>

## FDisplayClusterViewportLightCardManager::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 55 · function

```
void FDisplayClusterViewportLightCardManager::OnHandleStartScene()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-801603"></a>

## FDisplayClusterViewportLightCardManager::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 59 · function

```
void FDisplayClusterViewportLightCardManager::OnHandleEndScene()
```

AST · строки 59–63

```
61 Вызывает ReleaseUVLightCardData(EDisplayClusterUVLightCardType::Under)
62 Вызывает ReleaseUVLightCardData(EDisplayClusterUVLightCardType::Over)
```

<a id="sym-801604"></a>

## FDisplayClusterViewportLightCardManager::RenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 65 · function

```
void FDisplayClusterViewportLightCardManager::RenderFrame()
```

AST · строки 65–72

```
67 Вызывает UpdateUVLightCardData(EDisplayClusterUVLightCardType::Under)
68 Вызывает RenderUVLightCard(EDisplayClusterUVLightCardType::Under)
70 Вызывает UpdateUVLightCardData(EDisplayClusterUVLightCardType::Over)
71 Вызывает RenderUVLightCard(EDisplayClusterUVLightCardType::Over)
```

<a id="sym-801605"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardResourceSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 75 · function

```
FIntPoint FDisplayClusterViewportLightCardManager::GetUVLightCardResourceSize(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

AST · строки 75–79

```
77 Объявляет — const TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardResource = GetUVLightCardResource(InUVLightCardType);
78 Возвращает UVLightCardResource.IsValid() ? UVLightCardResource->GetSizeXY() : FIntPoint(0, 0)
```

<a id="sym-801606"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 81 · function

```
EDisplayClusterUVLightCardRenderMode FDisplayClusterViewportLightCardManager::GetUVLightCardRenderMode() const
```

AST · строки 81–118

```
84 Если (const FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
87   Объявляет — EDisplayClusterViewportICVFXFlags ICVFXFlags = EDisplayClusterViewportICVFXFlags::None;
88   Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->GetEntireClusterViewports())
90     Если (ViewportIt.IsValid())
92       Обновляет ICVFXFlags операцией |= с ViewportIt->GetRenderSettingsICVFX().Flags
96   Если (EnumHasAnyFlags(ICVFXFlags, EDisplayClusterViewportICVFXFlags::DisableLightcard))
98     Возвращает EDisplayClusterUVLightCardRenderMode::Disabled
100   Иначе
103     Объявляет — const EDisplayClusterViewportICVFXFlags LightcardRenderModeFlags = ICVFXFlags & EDisplayClusterViewportICVFXFlags::LightcardRenderModeMask;
104     Если (LightcardRenderModeFlags == EDisplayClusterViewportICVFXFlags::LightcardAlwaysUnder)
107       Возвращает EDisplayClusterUVLightCardRenderMode::AlwaysUnder
109     Иначе
109       Если (LightcardRenderModeFlags == EDisplayClusterViewportICVFXFlags::LightcardAlwaysOver)
112         Возвращает EDisplayClusterUVLightCardRenderMode::AlwaysOver
117 Возвращает EDisplayClusterUVLightCardRenderMode::Default
```

<a id="sym-801607"></a>

## FDisplayClusterViewportLightCardManager::IsUVLightCardEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 120 · function

```
bool FDisplayClusterViewportLightCardManager::IsUVLightCardEnabled(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

AST · строки 120–149

```
122 Выбор ветви — switch (GetUVLightCardRenderMode())
124   Ветка EDisplayClusterUVLightCardRenderMode::Disabled
125     Возвращает false
127   Ветка EDisplayClusterUVLightCardRenderMode::AlwaysOver
128     Если (InUVLightCardType != EDisplayClusterUVLightCardType::Over)
131       Возвращает false
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EDisplayClusterUVLightCardRenderMode::AlwaysUnder
136     Если (InUVLightCardType != EDisplayClusterUVLightCardType::Under)
139       Возвращает false
141     Выходит из ближайшего цикла или switch — break;
143   Ветка default
144     Выходит из ближайшего цикла или switch — break;
147 Объявляет — const TArray<UPrimitiveComponent*>& UVLightCardPrimitiveComponents = GetUVLightCardPrimitiveComponents(InUVLightCardType);
148 Возвращает !UVLightCardPrimitiveComponents.IsEmpty()
```

<a id="sym-801608"></a>

## FDisplayClusterViewportLightCardManager::ReleaseUVLightCardData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 151 · function

```
void FDisplayClusterViewportLightCardManager::ReleaseUVLightCardData(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 151–155

```
153 Объявляет — TArray<UPrimitiveComponent*>& UVLightCardPrimitiveComponents = GetUVLightCardPrimitiveComponents(InUVLightCardType);
154 Вызывает UVLightCardPrimitiveComponents.Empty()
```

<a id="sym-801609"></a>

## FDisplayClusterViewportLightCardManager::UpdateUVLightCardData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 157 · function

```
void FDisplayClusterViewportLightCardManager::UpdateUVLightCardData(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 157–249

```
159 Вызывает ReleaseUVLightCardData(InUVLightCardType)
162 Объявляет — bool bEnablePerLightcardRenderMode = true;
163 Выбор ветви — switch (GetUVLightCardRenderMode())
165   Ветка EDisplayClusterUVLightCardRenderMode::Disabled
166     Завершает вызов без значения
168   Ветка EDisplayClusterUVLightCardRenderMode::AlwaysOver
169     Записывает в bEnablePerLightcardRenderMode значение false
170     Если (InUVLightCardType != EDisplayClusterUVLightCardType::Over)
173       Завершает вызов без значения
175     Выходит из ближайшего цикла или switch — break;
177   Ветка EDisplayClusterUVLightCardRenderMode::AlwaysUnder
178     Записывает в bEnablePerLightcardRenderMode значение false
179     Если (InUVLightCardType != EDisplayClusterUVLightCardType::Under)
182       Завершает вызов без значения
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
191 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration->GetStageSettings();
192 Если (!StageSettings)
194   Завершает вызов без значения
198 Объявляет — TArray<ADisplayClusterLightCardActor*> UVLightCardActors;
200 Если (ADisplayClusterRootActor* SceneRootActorPtr = Configuration->GetRootActor(EDisplayClusterRootActorType::Scene))
202   Объявляет — TSet<ADisplayClusterLightCardActor*> LightCards;
203   Вызывает UDisplayClusterBlueprintLib::FindLightCardsForRootActor(SceneRootActorPtr, LightCards)
205   Перебор — for (ADisplayClusterLightCardActor* LightCard : LightCards)
207     Если (LightCard->bIsUVLightCard)
209       Если (bEnablePerLightcardRenderMode)
212         Объявляет — const EDisplayClusterShaderParametersICVFX_LightCardRenderMode LightCardRenderMode = StageSettings->Lightcard.GetLightCardRenderMode(LightCard->PerLightcardRenderMode, nullptr);
213         Объявляет — const bool bLightCardActorOver = (LightCardRenderMode == EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over);
214         Объявляет — const bool bLightCardTypeOver = InUVLightCardType == EDisplayClusterUVLightCardType::Over;
215         Если (bLightCardTypeOver == bLightCardActorOver)
217           Вызывает UVLightCardActors.Add(LightCard)
220       Иначе
223         Вызывает UVLightCardActors.Add(LightCard)
229 Объявляет — TArray<UMeshComponent*> LightCardMeshComponents;
230 Перебор — for (ADisplayClusterLightCardActor* LightCard : UVLightCardActors)
232   Если (LightCard->IsHidden() || LightCard->IsActorBeingDestroyed() || LightCard->GetWorld() == nullptr)
234     Переходит к следующей итерации — continue;
237   Вызывает LightCardMeshComponents.Empty(LightCardMeshComponents.Num())
238   Вызывает LightCard->GetLightCardMeshComponents(LightCardMeshComponents)
240   Объявляет — TArray<UPrimitiveComponent*>& UVLightCardPrimitiveComponents = GetUVLightCardPrimitiveComponents(InUVLightCardType);
241   Перебор — for (UMeshComponent* LightCardMeshComp : LightCardMeshComponents)
243     Если (LightCardMeshComp && LightCardMeshComp->SceneProxy == nullptr)
245       Вызывает UVLightCardPrimitiveComponents.Add(LightCardMeshComp)
```

<a id="sym-801610"></a>

## FDisplayClusterViewportLightCardManager::CreateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 251 · function

```
void FDisplayClusterViewportLightCardManager::CreateUVLightCardResource(const FIntPoint & InResourceSize,const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 251–256

```
253 Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardResource = GetUVLightCardResource(InUVLightCardType);
254 Записывает в UVLightCardResource значение MakeShared<FDisplayClusterViewportLightCardResource>(InResourceSize)
255 Вызывает LightCardManagerProxy->UpdateUVLightCardResource(UVLightCardResource, InUVLightCardType)
```

<a id="sym-801611"></a>

## FDisplayClusterViewportLightCardManager::ReleaseUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 258 · function

```
void FDisplayClusterViewportLightCardManager::ReleaseUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 258–267

```
260 Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardResource = GetUVLightCardResource(InUVLightCardType);
261 Если (UVLightCardResource.IsValid())
263   Вызывает LightCardManagerProxy->ReleaseUVLightCardResource(InUVLightCardType)
266 Вызывает UVLightCardResource.Reset()
```

<a id="sym-801612"></a>

## FDisplayClusterViewportLightCardManager::UpdateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 269 · function

```
void FDisplayClusterViewportLightCardManager::UpdateUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 269–287

```
271 Объявляет — const uint32 UVLightCardTextureSize = CVarUVLightCardTextureSize.GetValueOnGameThread();
272 Объявляет — const FIntPoint UVLightCardResourceSize = FIntPoint(UVLightCardTextureSize, UVLightCardTextureSize);
274 Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardResource = GetUVLightCardResource(InUVLightCardType);
275 Если (UVLightCardResource.IsValid())
277   Если (UVLightCardResource->GetSizeXY() != UVLightCardResourceSize)
279     Вызывает ReleaseUVLightCardResource(InUVLightCardType)
283 Если (!UVLightCardResource.IsValid())
285   Вызывает CreateUVLightCardResource(UVLightCardResourceSize, InUVLightCardType)
```

<a id="sym-801613"></a>

## FDisplayClusterViewportLightCardManager::RenderUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 289 · function

```
void FDisplayClusterViewportLightCardManager::RenderUVLightCard(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 289–336

```
292 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl();
293 Объявляет — UWorld* CurrentWorld = Configuration->GetCurrentWorld();
294 Если (IsUVLightCardEnabled(InUVLightCardType) && CurrentWorld && ViewportManager)
296   Вызывает UpdateUVLightCardResource(InUVLightCardType)
298   Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardResource = GetUVLightCardResource(InUVLightCardType);
299   Если (UVLightCardResource.IsValid())
301     Объявляет — FDisplayClusterShaderParameters_UVLightCards UVLightCardParameters;
302     Записывает в UVLightCardParameters.ProjectionPlaneSize значение ADisplayClusterLightCardActor::UVPlaneDefaultSize
305     Объявляет — TArray<UPrimitiveComponent*> ComponentsToUnload;
306     Объявляет — const TArray<UPrimitiveComponent*>& UVLightCardPrimitiveComponents = GetUVLightCardPrimitiveComponents(InUVLightCardType);
307     Перебор — for (UPrimitiveComponent* PrimitiveComponent : UVLightCardPrimitiveComponents)
310       Если (!PrimitiveComponent->IsVisible())
312         Вызывает PrimitiveComponent->SetVisibility(true)
313         Вызывает PrimitiveComponent->RecreateRenderState_Concurrent()
314         Вызывает ComponentsToUnload.Add(PrimitiveComponent)
317       Если (PrimitiveComponent->SceneProxy)
319         Вызывает UVLightCardParameters.PrimitivesToRender.Add(PrimitiveComponent->SceneProxy)
323     Вызывает LightCardManagerProxy->RenderUVLightCard(CurrentWorld->Scene, UVLightCardParameters, InUVLightCardType)
325     Перебор — for (UPrimitiveComponent* LoadedComponent : ComponentsToUnload)
327       Вызывает LoadedComponent->SetVisibility(false)
328       Вызывает LoadedComponent->RecreateRenderState_Concurrent()
332 Иначе
334   Вызывает ReleaseUVLightCardResource(InUVLightCardType)
```

<a id="sym-801614"></a>

## FDisplayClusterViewportLightCardManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.cpp, строка 339 · function

```
void FDisplayClusterViewportLightCardManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-801615"></a>

## FDisplayClusterViewportLightCardManager::FDisplayClusterViewportLightCardManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 23 · prototype

```
FDisplayClusterViewportLightCardManager::FDisplayClusterViewportLightCardManager(const TSharedRef<const FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801599)

<a id="sym-801616"></a>

## FDisplayClusterViewportLightCardManager::~FDisplayClusterViewportLightCardManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 24 · prototype

```
FDisplayClusterViewportLightCardManager::~FDisplayClusterViewportLightCardManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801600)

<a id="sym-801617"></a>

## FDisplayClusterViewportLightCardManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 26 · prototype

```
void FDisplayClusterViewportLightCardManager::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801601)

<a id="sym-801618"></a>

## FDisplayClusterViewportLightCardManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 29 · prototype

```
void FDisplayClusterViewportLightCardManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0802.md#sym-801614)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-801619"></a>

## FDisplayClusterViewportLightCardManager::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 30 · function

```
FString FDisplayClusterViewportLightCardManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDisplayClusterViewportLightCardManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FDisplayClusterViewportLightCardManager")
```

<a id="sym-801620"></a>

## FDisplayClusterViewportLightCardManager::IsUVLightCardEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 35 · prototype

```
bool FDisplayClusterViewportLightCardManager::IsUVLightCardEnabled(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801607)

Комментарий исходника

```
Return true if UV LightCard is used in this frame.
```

<a id="sym-801621"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardResourceSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 38 · prototype

```
FIntPoint FDisplayClusterViewportLightCardManager::GetUVLightCardResourceSize(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801605)

Комментарий исходника

```
Get UV LightCard texture size.
```

<a id="sym-801622"></a>

## FDisplayClusterViewportLightCardManager::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 42 · prototype

```
void FDisplayClusterViewportLightCardManager::OnHandleStartScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801602)

Комментарий исходника

```
Handle StartScene event: created and update internal resources.
```

<a id="sym-801623"></a>

## FDisplayClusterViewportLightCardManager::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 45 · prototype

```
void FDisplayClusterViewportLightCardManager::OnHandleEndScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801603)

Комментарий исходника

```
Handle EndScene event: release internal resources.
```

<a id="sym-801624"></a>

## FDisplayClusterViewportLightCardManager::RenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 48 · prototype

```
void FDisplayClusterViewportLightCardManager::RenderFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801604)

Комментарий исходника

```
Render internal resoures for current frame.
```

<a id="sym-801625"></a>

## FDisplayClusterViewportLightCardManager::RenderUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 52 · prototype

```
void FDisplayClusterViewportLightCardManager::RenderUVLightCard(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801613)

Комментарий исходника

```
Render UVLightCard
```

<a id="sym-801626"></a>

## FDisplayClusterViewportLightCardManager::UpdateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 55 · prototype

```
void FDisplayClusterViewportLightCardManager::UpdateUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801612)

Комментарий исходника

```
Update the UV light card map texture
```

<a id="sym-801627"></a>

## FDisplayClusterViewportLightCardManager::ReleaseUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 58 · prototype

```
void FDisplayClusterViewportLightCardManager::ReleaseUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801611)

Комментарий исходника

```
Releases the UV light card map texture
```

<a id="sym-801628"></a>

## FDisplayClusterViewportLightCardManager::CreateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 61 · prototype

```
void FDisplayClusterViewportLightCardManager::CreateUVLightCardResource(const FIntPoint & InResourceSize,const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801610)

Комментарий исходника

```
Create the UV light card map texture
```

<a id="sym-801629"></a>

## FDisplayClusterViewportLightCardManager::UpdateUVLightCardData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 64 · prototype

```
void FDisplayClusterViewportLightCardManager::UpdateUVLightCardData(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801609)

Комментарий исходника

```
Update UVLightCard data game thread
```

<a id="sym-801630"></a>

## FDisplayClusterViewportLightCardManager::ReleaseUVLightCardData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 67 · prototype

```
void FDisplayClusterViewportLightCardManager::ReleaseUVLightCardData(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801608)

Комментарий исходника

```
Release UVLightCard data game thread
```

<a id="sym-801631"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 76 · prototype

```
EDisplayClusterUVLightCardRenderMode FDisplayClusterViewportLightCardManager::GetUVLightCardRenderMode() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801606)

Комментарий исходника

```
Returns the consolidated UV-light card rendering mode for the current cluster node.
If the light card override mode is the same for all viewports of the current cluster node, return this value.
Or returns 'None' if they do not.
```

<a id="sym-801632"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 78 · function

```
TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & FDisplayClusterViewportLightCardManager::GetUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

Границы Ctags · строки 78–81

```
80 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverResource : UVLightCardUnderResource
```

<a id="sym-801633"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 83 · function

```
const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & FDisplayClusterViewportLightCardManager::GetUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

Границы Ctags · строки 83–86

```
85 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverResource : UVLightCardUnderResource
```

<a id="sym-801634"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardPrimitiveComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 88 · function

```
TArray<UPrimitiveComponent * > & FDisplayClusterViewportLightCardManager::GetUVLightCardPrimitiveComponents(const EDisplayClusterUVLightCardType InUVLightCardType)
```

Границы Ctags · строки 88–91

```
90 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverPrimitiveComponents : UVLightCardUnderPrimitiveComponents
```

<a id="sym-801635"></a>

## FDisplayClusterViewportLightCardManager::GetUVLightCardPrimitiveComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManager.h, строка 93 · function

```
const TArray<UPrimitiveComponent * > & FDisplayClusterViewportLightCardManager::GetUVLightCardPrimitiveComponents(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

Границы Ctags · строки 93–96

```
95 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverPrimitiveComponents : UVLightCardUnderPrimitiveComponents
```

<a id="sym-801636"></a>

## FDisplayClusterViewportLightCardManagerProxy::~FDisplayClusterViewportLightCardManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 14 · function

```
FDisplayClusterViewportLightCardManagerProxy::~FDisplayClusterViewportLightCardManagerProxy()
```

AST · строки 14–18

```
16 Вызывает ImplReleaseUVLightCardResource_RenderThread(EDisplayClusterUVLightCardType::Under)
17 Вызывает ImplReleaseUVLightCardResource_RenderThread(EDisplayClusterUVLightCardType::Over)
```

<a id="sym-801637"></a>

## FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardRHIResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 21 · function

```
FRHITexture * FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardRHIResource_RenderThread(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

AST · строки 21–25

```
23 Объявляет — const TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardMapResource = GetUVLightCardMapResource(InUVLightCardType);
24 Возвращает UVLightCardMapResource.IsValid() ? UVLightCardMapResource->GetTextureRHI().GetReference() : nullptr
```

<a id="sym-801638"></a>

## FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 27 · function

```
void FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource(const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & InUVLightCardMapResource,const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 27–34

```
29 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportLightCardManagerProxy_UpdateUVLightCardResource)( [InProxyData = SharedThis(this), NewUVLightCardMapResource = InUVLightCardMapResource, InUVLightCardType](FRHICommandListImmediate& RHICmdList) { InProxyData->ImplUpdateUVLightCardResource_RenderThread(NewUVLightCardMapResource, InUVLightCardType); })
```

<a id="sym-801639"></a>

## FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource::__anona8a6e3640102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 31 · function

```
FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource::__anona8a6e3640102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [InProxyData = SharedThis(this), NewUVLightCardMapResource = InUVLightCardMapResource, InUVLightCardType]
32 Вызывает InProxyData->ImplUpdateUVLightCardResource_RenderThread(NewUVLightCardMapResource, InUVLightCardType)
```

<a id="sym-801640"></a>

## FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 36 · function

```
void FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 36–43

```
38 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportLightCardManagerProxy_ReleaseUVLightCardResource)( [InProxyData = SharedThis(this), InUVLightCardType](FRHICommandListImmediate& RHICmdList) { InProxyData->ImplReleaseUVLightCardResource_RenderThread(InUVLightCardType); })
```

<a id="sym-801641"></a>

## FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource::__anona8a6e3640202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 40 · function

```
FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource::__anona8a6e3640202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [InProxyData = SharedThis(this), InUVLightCardType]
41 Вызывает InProxyData->ImplReleaseUVLightCardResource_RenderThread(InUVLightCardType)
```

<a id="sym-801642"></a>

## FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 45 · function

```
void FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard(FSceneInterface * InScene,const FDisplayClusterShaderParameters_UVLightCards & InParameters,const EDisplayClusterUVLightCardType InUVLightCardType) const
```

AST · строки 45–54

```
47 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
49 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportLightCardManagerProxy_RenderUVLightCard)( [InProxyData = SharedThis(this), Scene = InScene, Parameters = InParameters, InUVLightCardType](FRHICommandListImmediate& RHICmdList) { InProxyData->ImplRenderUVLightCard_RenderThread(RHICmdList, Scene, Parameters, InUVLightCardType); })
```

<a id="sym-801643"></a>

## FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard::__anona8a6e3640302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 51 · function

```
FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard::__anona8a6e3640302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [InProxyData = SharedThis(this), Scene = InScene, Parameters = InParameters, InUVLightCardType]
52 Вызывает InProxyData->ImplRenderUVLightCard_RenderThread(RHICmdList, Scene, Parameters, InUVLightCardType)
```

<a id="sym-801644"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplUpdateUVLightCardResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 56 · function

```
void FDisplayClusterViewportLightCardManagerProxy::ImplUpdateUVLightCardResource_RenderThread(const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & InUVLightCardMapResource,const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 56–70

```
58 Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardMapResource = GetUVLightCardMapResource(InUVLightCardType);
59 Если (UVLightCardMapResource != InUVLightCardMapResource)
61   Вызывает ImplReleaseUVLightCardResource_RenderThread(InUVLightCardType)
64   Записывает в UVLightCardMapResource значение InUVLightCardMapResource
65   Если (UVLightCardMapResource.IsValid())
67     Вызывает UVLightCardMapResource->InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-801645"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplReleaseUVLightCardResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 72 · function

```
void FDisplayClusterViewportLightCardManagerProxy::ImplReleaseUVLightCardResource_RenderThread(const EDisplayClusterUVLightCardType InUVLightCardType)
```

AST · строки 72–81

```
75 Объявляет — TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardMapResource = GetUVLightCardMapResource(InUVLightCardType);
76 Если (UVLightCardMapResource.IsValid())
78   Вызывает UVLightCardMapResource->ReleaseResource()
79   Вызывает UVLightCardMapResource.Reset()
```

<a id="sym-801646"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplRenderUVLightCard_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.cpp, строка 83 · function

```
void FDisplayClusterViewportLightCardManagerProxy::ImplRenderUVLightCard_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneInterface * InSceneInterface,const FDisplayClusterShaderParameters_UVLightCards & InParameters,const EDisplayClusterUVLightCardType InUVLightCardType) const
```

AST · строки 83–91

```
85 Объявляет — const TSharedPtr<FDisplayClusterViewportLightCardResource, ESPMode::ThreadSafe>& UVLightCardMapResource = GetUVLightCardMapResource(InUVLightCardType);
86 Если (InParameters.PrimitivesToRender.Num() && UVLightCardMapResource.IsValid())
88   Объявляет — IDisplayClusterShaders& ShadersAPI = IDisplayClusterShaders::Get();
89   Вызывает ShadersAPI.RenderPreprocess_UVLightCards(RHICmdList, InSceneInterface, UVLightCardMapResource.Get(), InParameters)
```

<a id="sym-801647"></a>

## FDisplayClusterViewportLightCardManagerProxy::~FDisplayClusterViewportLightCardManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 23 · prototype

```
FDisplayClusterViewportLightCardManagerProxy::~FDisplayClusterViewportLightCardManagerProxy()
```

[Разбор связанной реализации](symbols-0802.md#sym-801636)

<a id="sym-801648"></a>

## FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 26 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::UpdateUVLightCardResource(const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & InUVLightCardMapResource,const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801638)

Комментарий исходника

```
Update UVLightCard resource.
```

<a id="sym-801649"></a>

## FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 29 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::ReleaseUVLightCardResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801640)

Комментарий исходника

```
Release UVLightCard resource.
```

<a id="sym-801650"></a>

## FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 32 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::RenderUVLightCard(FSceneInterface * InSceneInterface,const FDisplayClusterShaderParameters_UVLightCards & InParameters,const EDisplayClusterUVLightCardType InUVLightCardType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801642)

Комментарий исходника

```
Render UVLightCard.
```

<a id="sym-801651"></a>

## FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardRHIResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 35 · prototype

```
FRHITexture * FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardRHIResource_RenderThread(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801637)

Комментарий исходника

```
Get current UVLightCard RHI resource on rendering thread.
```

<a id="sym-801652"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplUpdateUVLightCardResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 38 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::ImplUpdateUVLightCardResource_RenderThread(const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & InUVLightCardMapResource,const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801644)

<a id="sym-801653"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplReleaseUVLightCardResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 39 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::ImplReleaseUVLightCardResource_RenderThread(const EDisplayClusterUVLightCardType InUVLightCardType)
```

[Разбор связанной реализации](symbols-0802.md#sym-801645)

<a id="sym-801654"></a>

## FDisplayClusterViewportLightCardManagerProxy::ImplRenderUVLightCard_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 42 · prototype

```
void FDisplayClusterViewportLightCardManagerProxy::ImplRenderUVLightCard_RenderThread(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,const FDisplayClusterShaderParameters_UVLightCards & InParameters,const EDisplayClusterUVLightCardType InUVLightCardType) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801646)

Комментарий исходника

```
Render UV-lightcards to texture (the layer is defined by the bOverInFrustum parameter.).
```

<a id="sym-801655"></a>

## FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardMapResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 44 · function

```
TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardMapResource(const EDisplayClusterUVLightCardType InUVLightCardType)
```

Границы Ctags · строки 44–47

```
46 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverMapResource: UVLightCardUnderMapResource
```

<a id="sym-801656"></a>

## FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardMapResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardManagerProxy.h, строка 49 · function

```
const TSharedPtr<FDisplayClusterViewportLightCardResource,ESPMode::ThreadSafe> & FDisplayClusterViewportLightCardManagerProxy::GetUVLightCardMapResource(const EDisplayClusterUVLightCardType InUVLightCardType) const
```

Границы Ctags · строки 49–52

```
51 Возвращает (InUVLightCardType == EDisplayClusterUVLightCardType::Over) ? UVLightCardOverMapResource : UVLightCardUnderMapResource
```

<a id="sym-801657"></a>

## FDisplayClusterViewportLightCardResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.cpp, строка 8 · function

```
void FDisplayClusterViewportLightCardResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 8–20

```
10 Объявляет — ETextureCreateFlags CreateFlags = TexCreate_MultiGPUGraphIgnore;
12 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DisplayClusterViewportLightCardResource")) .SetExtent(GetSizeX(), GetSizeY()) .SetFormat(PF_FloatRGBA) .SetFlags(CreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding::Transparent);
19 Записывает в RenderTargetTextureRHI значение TextureRHI = RHICmdList.CreateTexture(Desc)
```

<a id="sym-801658"></a>

## FDisplayClusterViewportLightCardResource::FDisplayClusterViewportLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 17 · function

```
FDisplayClusterViewportLightCardResource::FDisplayClusterViewportLightCardResource(const FIntPoint & InLightCardResourceSize)
```

AST · строки 17–19

```
18 Инициализирует — : LightCardResourceSize(InLightCardResourceSize)
19 Пустое тело функции.
```

<a id="sym-801659"></a>

## FDisplayClusterViewportLightCardResource::~FDisplayClusterViewportLightCardResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 21 · prototype

```
FDisplayClusterViewportLightCardResource::~FDisplayClusterViewportLightCardResource()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801660"></a>

## FDisplayClusterViewportLightCardResource::GetSizeX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 23 · function

```
uint32 FDisplayClusterViewportLightCardResource::GetSizeX() const
```

AST · строки 23–23

```
23 Возвращает LightCardResourceSize.X
```

<a id="sym-801661"></a>

## FDisplayClusterViewportLightCardResource::GetSizeY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 24 · function

```
uint32 FDisplayClusterViewportLightCardResource::GetSizeY() const
```

AST · строки 24–24

```
24 Возвращает LightCardResourceSize.Y
```

<a id="sym-801662"></a>

## FDisplayClusterViewportLightCardResource::GetSizeXY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 25 · function

```
FIntPoint FDisplayClusterViewportLightCardResource::GetSizeXY() const
```

AST · строки 25–25

```
25 Возвращает LightCardResourceSize
```

<a id="sym-801663"></a>

## FDisplayClusterViewportLightCardResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 27 · prototype

```
void FDisplayClusterViewportLightCardResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0802.md#sym-801657)

<a id="sym-801664"></a>

## FDisplayClusterViewportLightCardResource::GetFriendlyName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/LightCard/DisplayClusterViewportLightCardResource.h, строка 29 · function

```
FString FDisplayClusterViewportLightCardResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "DisplayClusterViewportLightCardResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("DisplayClusterViewportLightCardResource")
```

<a id="sym-801665"></a>

## FDisplayClusterViewportPostProcessManager::FDisplayClusterViewportPostProcessManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 69 · function

```
FDisplayClusterViewportPostProcessManager::FDisplayClusterViewportPostProcessManager(const TSharedRef<const FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 69–73

```
70 Инициализирует — : Configuration(InConfiguration)
72 Записывает в OutputRemap значение MakeShared<FDisplayClusterViewportPostProcessOutputRemap, ESPMode::ThreadSafe>()
```

<a id="sym-801666"></a>

## FDisplayClusterViewportPostProcessManager::~FDisplayClusterViewportPostProcessManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 75 · function

```
FDisplayClusterViewportPostProcessManager::~FDisplayClusterViewportPostProcessManager()
```

AST · строки 75–80

```
77 Вызывает check(Postprocess.IsEmpty())
78 Вызывает check(PostprocessProxy.IsEmpty())
79 Вызывает check(!OutputRemap.IsValid())
```

<a id="sym-801667"></a>

## FDisplayClusterViewportPostProcessManager::Release_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 82 · function

```
void FDisplayClusterViewportPostProcessManager::Release_GameThread()
```

AST · строки 82–94

```
84 Вызывает check(IsInGameThread())
86 Вызывает Postprocess.Empty()
87 Вызывает OutputRemap.Reset()
89 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportPostProcessManager_Release)( [PostprocessManager = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { PostprocessManager->PostprocessProxy.Empty(); })
```

<a id="sym-801668"></a>

## FDisplayClusterViewportPostProcessManager::Release_GameThread::__anon345261680102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 91 · function

```
FDisplayClusterViewportPostProcessManager::Release_GameThread::__anon345261680102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [PostprocessManager = SharedThis(this)]
92 Вызывает PostprocessManager->PostprocessProxy.Empty()
```

<a id="sym-801669"></a>

## FDisplayClusterViewportPostProcessManager::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 96 · function

```
bool FDisplayClusterViewportPostProcessManager::OnHandleStartScene()
```

AST · строки 96–118

```
98 Вызывает check(IsInGameThread())
100 Объявляет — bool bResult = true;
102 Объявляет — IDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManager();
103 Если (ViewportManager && Configuration->IsSceneOpened())
105   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe>& It : Postprocess)
107     Если (It.IsValid())
109       Если (!It->HandleStartScene(ViewportManager))
111         Записывает в bResult значение false
117 Возвращает bResult
```

<a id="sym-801670"></a>

## FDisplayClusterViewportPostProcessManager::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 120 · function

```
void FDisplayClusterViewportPostProcessManager::OnHandleEndScene()
```

AST · строки 120–134

```
122 Вызывает check(IsInGameThread())
124 Если (IDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManager())
126   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe>& It : Postprocess)
128     Если (It.IsValid())
130       Вызывает It->HandleEndScene(ViewportManager)
```

<a id="sym-801671"></a>

## FDisplayClusterViewportPostProcessManager::GetPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 136 · function

```
const TArray<FString> FDisplayClusterViewportPostProcessManager::GetPostprocess() const
```

AST · строки 136–150

```
138 Вызывает check(IsInGameThread())
140 Объявляет — TArray<FString> ExistPostProcess;
141 Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe>& It : Postprocess)
143   Если (It.IsValid())
145     Вызывает ExistPostProcess.Add(It->GetId())
149 Возвращает ExistPostProcess
```

<a id="sym-801672"></a>

## FDisplayClusterViewportPostProcessManager::CanBeCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 152 · function

```
bool FDisplayClusterViewportPostProcessManager::CanBeCreated(const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess) const
```

AST · строки 152–163

```
154 Вызывает check(IsInGameThread())
155 Вызывает check(InConfigurationPostprocess != nullptr)
157 Объявляет — IDisplayClusterRenderManager* const DCRenderManager = IDisplayCluster::Get().GetRenderMgr();
158 Вызывает check(DCRenderManager)
160 Объявляет — const TSharedPtr<IDisplayClusterPostProcessFactory> PostProcessFactory = DCRenderManager->GetPostProcessFactory(InConfigurationPostprocess->Type);
162 Возвращает PostProcessFactory.IsValid() && PostProcessFactory->CanBeCreated(InConfigurationPostprocess)
```

<a id="sym-801673"></a>

## FDisplayClusterViewportPostProcessManager::CreatePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 165 · function

```
bool FDisplayClusterViewportPostProcessManager::CreatePostprocess(const FString & InPostprocessId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

AST · строки 165–221

```
167 Вызывает check(IsInGameThread())
168 Вызывает check(InConfigurationPostprocess != nullptr)
170 Объявляет — const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> DesiredPP = ImplFindPostProcess(InPostprocessId);
171 Если (DesiredPP.IsValid())
173   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "PostProcess '%ls', type '%ls' : Already exist", *InConfigurationPostprocess->Type, *InPostprocessId)
174   Возвращает false
177 Объявляет — IDisplayClusterRenderManager* const DCRenderManager = IDisplayCluster::Get().GetRenderMgr();
178 Вызывает check(DCRenderManager)
180 Объявляет — const TSharedPtr<IDisplayClusterPostProcessFactory> PostProcessFactory = DCRenderManager->GetPostProcessFactory(InConfigurationPostprocess->Type);
181 Если (PostProcessFactory.IsValid())
183   Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> PostProcessInstance = PostProcessFactory->Create(InPostprocessId, InConfigurationPostprocess);
184   Если (PostProcessInstance.IsValid())
186     Вызывает UE_LOGF(LogDisplayClusterRender, Log, "PostProcess '%ls', type '%ls' : Created", *InConfigurationPostprocess->Type, *InPostprocessId)
188     Объявляет — IDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManager();
189     Если (ViewportManager && Configuration->IsSceneOpened())
191       Вызывает PostProcessInstance->HandleStartScene(ViewportManager)
194     Цикл — for (int32 Order = 0; Order < Postprocess.Num(); Order++)
196       Если (Postprocess[Order].IsValid() && Postprocess[Order]->GetOrder() > PostProcessInstance->GetOrder())
199         Вызывает Postprocess.Insert(PostProcessInstance, Order)
201         Возвращает true
206     Вызывает Postprocess.Add(PostProcessInstance)
208     Возвращает true
210   Иначе
212     Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid PostProcess '%ls', type '%ls' : Can't create postprocess", *InConfigurationPostprocess->Type, *InPostprocessId)
215 Иначе
217   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "No postprocess found for type '%ls' in '%ls'", *InConfigurationPostprocess->Type, *InPostprocessId)
220 Возвращает false
```

<a id="sym-801674"></a>

## FDisplayClusterViewportPostProcessManager::RemovePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 223 · function

```
bool FDisplayClusterViewportPostProcessManager::RemovePostprocess(const FString & InPostprocessId)
```

AST · строки 223–238

```
225 Вызывает check(IsInGameThread())
227 Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> DesiredPP = ImplFindPostProcess(InPostprocessId);
228 Если (DesiredPP.IsValid())
230   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "PostProcess '%ls', type '%ls' : Removed", *DesiredPP->GetType(), *DesiredPP->GetId())
232   Вызывает Postprocess.Remove(DesiredPP)
234   Возвращает true
237 Возвращает false
```

<a id="sym-801675"></a>

## FDisplayClusterViewportPostProcessManager::UpdatePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 240 · function

```
bool FDisplayClusterViewportPostProcessManager::UpdatePostprocess(const FString & InPostprocessId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

AST · строки 240–246

```
243 Вызывает RemovePostprocess(InPostprocessId)
245 Возвращает CreatePostprocess(InPostprocessId, InConfigurationPostprocess)
```

<a id="sym-801676"></a>

## FDisplayClusterViewportPostProcessManager::ImplFindPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 248 · function

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> FDisplayClusterViewportPostProcessManager::ImplFindPostProcess(const FString & InPostprocessId) const
```

AST · строки 248–259

```
250 Вызывает check(IsInGameThread())
253 Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> const* DesiredPP = Postprocess.FindByPredicate([InPostprocessId](const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe>& ItemPP) { return InPostprocessId.Equals(ItemPP->GetId(), ESearchCase::IgnoreCase); });
258 Возвращает (DesiredPP != nullptr) ? *DesiredPP : nullptr
```

<a id="sym-801677"></a>

## FDisplayClusterViewportPostProcessManager::ImplFindPostProcess::__anon345261680202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 254 · function

```
FDisplayClusterViewportPostProcessManager::ImplFindPostProcess::__anon345261680202(const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe>& ItemPP)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [InPostprocessId]
255 Возвращает InPostprocessId.Equals(ItemPP->GetId(), ESearchCase::IgnoreCase)
```

<a id="sym-801678"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessViewBeforeWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 261 · function

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessViewBeforeWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

AST · строки 261–269

```
263 Если (PostprocessInstance.IsValid() && PostprocessInstance->IsPostProcessViewBeforeWarpBlendRequired())
265   Возвращает (CVarPostprocessViewBeforeWarpBlend.GetValueOnAnyThread() != 0)
268 Возвращает false
```

<a id="sym-801679"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessViewAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 271 · function

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessViewAfterWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

AST · строки 271–279

```
273 Если (PostprocessInstance.IsValid() && PostprocessInstance->IsPostProcessViewAfterWarpBlendRequired())
275   Возвращает (CVarPostprocessViewAfterWarpBlend.GetValueOnAnyThread() != 0)
278 Возвращает false
```

<a id="sym-801680"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessFrameAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 281 · function

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessFrameAfterWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

AST · строки 281–290

```
283 Если (GDisplayClusterPostprocessFrameAfterWarpBlendEnable && PostprocessInstance.IsValid() && PostprocessInstance->IsPostProcessFrameAfterWarpBlendRequired())
286   Возвращает true
289 Возвращает false
```

<a id="sym-801681"></a>

## FDisplayClusterViewportPostProcessManager::IsAnyPostProcessRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 292 · function

```
bool FDisplayClusterViewportPostProcessManager::IsAnyPostProcessRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

AST · строки 292–310

```
294 Если (IsPostProcessViewBeforeWarpBlendRequired(PostprocessInstance))
296   Возвращает true
299 Если (IsPostProcessViewAfterWarpBlendRequired(PostprocessInstance))
301   Возвращает true
304 Если (IsPostProcessFrameAfterWarpBlendRequired(PostprocessInstance))
306   Возвращает true
309 Возвращает false
```

<a id="sym-801682"></a>

## FDisplayClusterViewportPostProcessManager::ShouldUseAdditionalFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 312 · function

```
bool FDisplayClusterViewportPostProcessManager::ShouldUseAdditionalFrameTargetableResource() const
```

AST · строки 312–330

```
314 Вызывает check(IsInGameThread())
316 Если (OutputRemap.IsValid() && OutputRemap->IsEnabled())
318   Возвращает true
321 Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : Postprocess)
323   Если (It.IsValid() && It->ShouldUseAdditionalFrameTargetableResource())
325     Возвращает IsAnyPostProcessRequired(It)
329 Возвращает false
```

<a id="sym-801683"></a>

## FDisplayClusterViewportPostProcessManager::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 332 · function

```
bool FDisplayClusterViewportPostProcessManager::ShouldUseFullSizeFrameTargetableResource() const
```

AST · строки 332–350

```
335 Если (OutputRemap.IsValid() && OutputRemap->IsEnabled())
337   Возвращает true
341 Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : Postprocess)
343   Если (It.IsValid() && It->IsPostProcessFrameAfterWarpBlendRequired())
345     Возвращает true
349 Возвращает false
```

<a id="sym-801684"></a>

## FDisplayClusterViewportPostProcessManager::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 352 · function

```
void FDisplayClusterViewportPostProcessManager::Tick()
```

AST · строки 352–363

```
354 Вызывает check(IsInGameThread())
356 Перебор — for (TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : Postprocess)
358   Если (It.IsValid() && IsAnyPostProcessRequired(It))
360     Вызывает It->Tick()
```

<a id="sym-801685"></a>

## FDisplayClusterViewportPostProcessManager::HandleSetupNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 365 · function

```
void FDisplayClusterViewportPostProcessManager::HandleSetupNewFrame()
```

AST · строки 365–375

```
367 Объявляет — IDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManager();
368 Если (ViewportManager && CVarCustomPPEnabled.GetValueOnGameThread() != 0)
370   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : Postprocess)
372     Вызывает It->HandleSetupNewFrame(ViewportManager)
```

<a id="sym-801686"></a>

## FDisplayClusterViewportPostProcessManager::HandleBeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 377 · function

```
void FDisplayClusterViewportPostProcessManager::HandleBeginNewFrame(FDisplayClusterRenderFrame & InOutRenderFrame)
```

AST · строки 377–387

```
379 Объявляет — IDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManager();
380 Если (ViewportManager && CVarCustomPPEnabled.GetValueOnGameThread() != 0)
382   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : Postprocess)
384     Вызывает It->HandleBeginNewFrame(ViewportManager, InOutRenderFrame)
```

<a id="sym-801687"></a>

## FDisplayClusterViewportPostProcessManager::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 389 · function

```
void FDisplayClusterViewportPostProcessManager::FinalizeNewFrame()
```

AST · строки 389–399

```
391 Вызывает check(IsInGameThread())
393 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterViewportPostProcessManager_FinalizeNewFrame)( [PostprocessManager = SharedThis(this), PostprocessData = Postprocess](FRHICommandListImmediate& RHICmdList) { PostprocessManager->PostprocessProxy.Empty(); PostprocessManager->PostprocessProxy.Append(PostprocessData); })
```

<a id="sym-801688"></a>

## FDisplayClusterViewportPostProcessManager::FinalizeNewFrame::__anon345261680302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 395 · function

```
FDisplayClusterViewportPostProcessManager::FinalizeNewFrame::__anon345261680302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 395–398

```
394 Захват лямбды — [PostprocessManager = SharedThis(this), PostprocessData = Postprocess]
396 Вызывает PostprocessManager->PostprocessProxy.Empty()
397 Вызывает PostprocessManager->PostprocessProxy.Append(PostprocessData)
```

<a id="sym-801689"></a>

## FDisplayClusterViewportPostProcessManager::HandleRenderFrameSetup_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 401 · function

```
void FDisplayClusterViewportPostProcessManager::HandleRenderFrameSetup_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 401–410

```
403 Если (CVarCustomPPEnabled.GetValueOnRenderThread() != 0)
405   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
407     Вызывает It->HandleRenderFrameSetup_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801690"></a>

## FDisplayClusterViewportPostProcessManager::HandleBeginUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 412 · function

```
void FDisplayClusterViewportPostProcessManager::HandleBeginUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 412–421

```
414 Если (CVarCustomPPEnabled.GetValueOnRenderThread() != 0)
416   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
418     Вызывает It->HandleBeginUpdateFrameResources_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801691"></a>

## FDisplayClusterViewportPostProcessManager::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 423 · function

```
void FDisplayClusterViewportPostProcessManager::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 423–432

```
425 Если (CVarCustomPPEnabled.GetValueOnRenderThread() != 0)
427   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
429     Вызывает It->HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801692"></a>

## FDisplayClusterViewportPostProcessManager::HandleEndUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 434 · function

```
void FDisplayClusterViewportPostProcessManager::HandleEndUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 434–443

```
436 Если (CVarCustomPPEnabled.GetValueOnRenderThread() != 0)
438   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
440     Вызывает It->HandleEndUpdateFrameResources_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801693"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessViewBeforeWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 445 · function

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessViewBeforeWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 445–455

```
447 Объявляет — const bool bIsCustomPPEnabled = (CVarCustomPPEnabled.GetValueOnRenderThread() != 0);
450 Если (bIsCustomPPEnabled)
453   Вызывает ImplPerformPostProcessViewBeforeWarpBlend_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801694"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessViewAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 457 · function

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessViewAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 457–467

```
459 Объявляет — const bool bIsCustomPPEnabled = (CVarCustomPPEnabled.GetValueOnRenderThread() != 0);
462 Если (bIsCustomPPEnabled)
465   Вызывает ImplPerformPostProcessViewAfterWarpBlend_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801695"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessFrameAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 469 · function

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessFrameAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 469–479

```
471 Объявляет — const bool bIsCustomPPEnabled = (CVarCustomPPEnabled.GetValueOnRenderThread() != 0);
474 Если (bIsCustomPPEnabled)
477   Вызывает ImplPerformPostProcessFrameAfterWarpBlend_RenderThread(RHICmdList, InViewportManagerProxy)
```

<a id="sym-801696"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewBeforeWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 484 · function

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewBeforeWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 484–509

```
486 Объявляет — const bool bEnabled = (CVarPostprocessViewBeforeWarpBlend.GetValueOnRenderThread() != 0);
487 Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "Postprocess VIEW before WarpBlend: %d", bEnabled ? 1 : 0)
489 Если (bEnabled && InViewportManagerProxy)
491   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
493     Если (IsPostProcessViewBeforeWarpBlendRequired(It))
496       Вызывает It->PerformPostProcessViewBeforeWarpBlend_RenderThread(RHICmdList, nullptr)
498       Перебор — for (TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : InViewportManagerProxy->GetViewports_RenderThread())
500         Если (ViewportProxyIt.IsValid())
502           Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "Postprocess VIEW before WarpBlend - Viewport '%ls'", *ViewportProxyIt->GetId())
503           Вызывает It->PerformPostProcessViewBeforeWarpBlend_RenderThread(RHICmdList, ViewportProxyIt.Get())
```

<a id="sym-801697"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 514 · function

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 514–539

```
516 Объявляет — const bool bEnabled = (CVarPostprocessViewAfterWarpBlend.GetValueOnRenderThread() != 0);
517 Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "Postprocess VIEW after WarpBlend: %d", bEnabled ? 1 : 0)
519 Если (bEnabled != 0 && InViewportManagerProxy)
521   Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& It : PostprocessProxy)
523     Если (IsPostProcessViewAfterWarpBlendRequired(It))
526       Вызывает It->PerformPostProcessViewAfterWarpBlend_RenderThread(RHICmdList, nullptr)
528       Перебор — for (const TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : InViewportManagerProxy->GetViewports_RenderThread())
530         Если (ViewportProxyIt.IsValid())
532           Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "Postprocess VIEW after WarpBlend - Viewport '%ls'", *ViewportProxyIt->GetId())
533           Вызывает It->PerformPostProcessViewAfterWarpBlend_RenderThread(RHICmdList, ViewportProxyIt.Get())
```

<a id="sym-801698"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessFrameAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.cpp, строка 544 · function

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessFrameAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

AST · строки 544–595

```
546 Если (GDisplayClusterPostprocessFrameAfterWarpBlendEnable && InViewportManagerProxy)
548   Объявляет — TArray<FRHITexture*> FrameResources;
549   Объявляет — TArray<FRHITexture*> TempFrameResources;
550   Объявляет — TArray<FIntPoint> TargetOffset;
551   Если (InViewportManagerProxy->GetFrameTargets_RenderThread(FrameResources, TargetOffset, &TempFrameResources))
558     Перебор — for (const TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe >& PostProcessProxyIt : PostprocessProxy)
560       Если (IsPostProcessFrameAfterWarpBlendRequired(PostProcessProxyIt))
562         Объявляет — TArray<FRHITexture*>* TempFrameResourcesPtr = (!TempFrameResources.IsEmpty() && PostProcessProxyIt->ShouldUseAdditionalFrameTargetableResource()) ? &TempFrameResources : nullptr;
564         Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "Perform PostProcessFrameAfterWarpBlend '%ls'", *PostProcessProxyIt->GetId())
566         Если (GDisplayClusterPostProcessFrameAfterWarpBlendAlwaysClearRTT && TempFrameResourcesPtr)
569           Перебор — for (FRHITexture* FrameResourceIt : *TempFrameResourcesPtr)
571             Вызывает FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(RHICmdList, FrameResourceIt, FLinearColor::Black)
575         Вызывает PostProcessProxyIt->PerformPostProcessFrameAfterWarpBlend_RenderThread(RHICmdList, &FrameResources, TempFrameResourcesPtr)
580     Если (OutputRemap.IsValid() && OutputRemap->IsEnabled() && !TempFrameResources.IsEmpty())
582       Если (GDisplayClusterPostProcessFrameAfterWarpBlendAlwaysClearRTT)
585         Перебор — for (FRHITexture* FrameResourceIt : TempFrameResources)
587           Вызывает FDisplayClusterViewportProxy::FillTextureWithColor_RenderThread(RHICmdList, FrameResourceIt, FLinearColor::Black)
591       Вызывает OutputRemap->PerformPostProcessFrame_RenderThread(RHICmdList, &FrameResources, &TempFrameResources)
```

<a id="sym-801699"></a>

## FDisplayClusterViewportPostProcessManager::FDisplayClusterViewportPostProcessManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 22 · prototype

```
FDisplayClusterViewportPostProcessManager::FDisplayClusterViewportPostProcessManager(const TSharedRef<const FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801665)

<a id="sym-801700"></a>

## FDisplayClusterViewportPostProcessManager::~FDisplayClusterViewportPostProcessManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 23 · prototype

```
FDisplayClusterViewportPostProcessManager::~FDisplayClusterViewportPostProcessManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801666)

<a id="sym-801701"></a>

## FDisplayClusterViewportPostProcessManager::Release_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 25 · prototype

```
void FDisplayClusterViewportPostProcessManager::Release_GameThread()
```

[Разбор связанной реализации](symbols-0802.md#sym-801667)

<a id="sym-801702"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessViewBeforeWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 28 · prototype

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessViewBeforeWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801678)

<a id="sym-801703"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessViewAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 29 · prototype

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessViewAfterWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801679)

<a id="sym-801704"></a>

## FDisplayClusterViewportPostProcessManager::IsPostProcessFrameAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 30 · prototype

```
bool FDisplayClusterViewportPostProcessManager::IsPostProcessFrameAfterWarpBlendRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801680)

<a id="sym-801705"></a>

## FDisplayClusterViewportPostProcessManager::IsAnyPostProcessRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 32 · prototype

```
bool FDisplayClusterViewportPostProcessManager::IsAnyPostProcessRequired(const TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & PostprocessInstance) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801681)

<a id="sym-801706"></a>

## FDisplayClusterViewportPostProcessManager::ShouldUseAdditionalFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 34 · prototype

```
bool FDisplayClusterViewportPostProcessManager::ShouldUseAdditionalFrameTargetableResource() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801682)

<a id="sym-801707"></a>

## FDisplayClusterViewportPostProcessManager::ShouldUseFullSizeFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 35 · prototype

```
bool FDisplayClusterViewportPostProcessManager::ShouldUseFullSizeFrameTargetableResource() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801683)

<a id="sym-801708"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessViewBeforeWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 37 · prototype

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessViewBeforeWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801693)

<a id="sym-801709"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessViewAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 38 · prototype

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessViewAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801694)

<a id="sym-801710"></a>

## FDisplayClusterViewportPostProcessManager::PerformPostProcessFrameAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 39 · prototype

```
void FDisplayClusterViewportPostProcessManager::PerformPostProcessFrameAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801695)

<a id="sym-801711"></a>

## FDisplayClusterViewportPostProcessManager::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 41 · prototype

```
void FDisplayClusterViewportPostProcessManager::Tick()
```

[Разбор связанной реализации](symbols-0802.md#sym-801684)

<a id="sym-801712"></a>

## FDisplayClusterViewportPostProcessManager::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 43 · prototype

```
bool FDisplayClusterViewportPostProcessManager::OnHandleStartScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801669)

<a id="sym-801713"></a>

## FDisplayClusterViewportPostProcessManager::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 44 · prototype

```
void FDisplayClusterViewportPostProcessManager::OnHandleEndScene()
```

[Разбор связанной реализации](symbols-0802.md#sym-801670)

<a id="sym-801714"></a>

## FDisplayClusterViewportPostProcessManager::HandleSetupNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 46 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleSetupNewFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801685)

<a id="sym-801715"></a>

## FDisplayClusterViewportPostProcessManager::HandleBeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 47 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleBeginNewFrame(FDisplayClusterRenderFrame & InOutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801686)

<a id="sym-801716"></a>

## FDisplayClusterViewportPostProcessManager::HandleRenderFrameSetup_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 49 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleRenderFrameSetup_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801689)

<a id="sym-801717"></a>

## FDisplayClusterViewportPostProcessManager::HandleBeginUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 51 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleBeginUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801690)

<a id="sym-801718"></a>

## FDisplayClusterViewportPostProcessManager::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 52 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801691)

<a id="sym-801719"></a>

## FDisplayClusterViewportPostProcessManager::HandleEndUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 53 · prototype

```
void FDisplayClusterViewportPostProcessManager::HandleEndUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0802.md#sym-801692)

<a id="sym-801720"></a>

## FDisplayClusterViewportPostProcessManager::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 56 · prototype

```
void FDisplayClusterViewportPostProcessManager::FinalizeNewFrame()
```

[Разбор связанной реализации](symbols-0802.md#sym-801687)

Комментарий исходника

```
Send data to render thread
```

<a id="sym-801721"></a>

## FDisplayClusterViewportPostProcessManager::GetOutputRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 58 · function

```
TSharedPtr<FDisplayClusterViewportPostProcessOutputRemap,ESPMode::ThreadSafe> & FDisplayClusterViewportPostProcessManager::GetOutputRemap()
```

Границы Ctags · строки 58–59

```
59 Возвращает OutputRemap
```

<a id="sym-801722"></a>

## FDisplayClusterViewportPostProcessManager::CanBeCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 74 · prototype

```
bool FDisplayClusterViewportPostProcessManager::CanBeCreated(const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801672)

Комментарий исходника

```
Special rules for creating a PP instance.
Note: This function must be called before Create() on the nDisplay side.
(useful to avoid unnecessary nDisplay log messages).

For example, some postprocess types may use an instance as a singleton.
In this case, Create() returns nullptr if the PP instance already exists,
and as a result nDisplay issues an error message to the log, and then avoids creating this PP in the future.

@param InConfigurationPostProcess - postprocess configuration

@return true if a postprocess with this type can be created at this time.
```

<a id="sym-801723"></a>

## FDisplayClusterViewportPostProcessManager::CreatePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 76 · prototype

```
bool FDisplayClusterViewportPostProcessManager::CreatePostprocess(const FString & InPostprocessId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

[Разбор связанной реализации](symbols-0802.md#sym-801673)

<a id="sym-801724"></a>

## FDisplayClusterViewportPostProcessManager::RemovePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 77 · prototype

```
bool FDisplayClusterViewportPostProcessManager::RemovePostprocess(const FString & InPostprocessId)
```

[Разбор связанной реализации](symbols-0802.md#sym-801674)

<a id="sym-801725"></a>

## FDisplayClusterViewportPostProcessManager::UpdatePostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 78 · prototype

```
bool FDisplayClusterViewportPostProcessManager::UpdatePostprocess(const FString & InPostprocessId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

[Разбор связанной реализации](symbols-0802.md#sym-801675)

<a id="sym-801726"></a>

## FDisplayClusterViewportPostProcessManager::GetPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 80 · prototype

```
const TArray<FString> FDisplayClusterViewportPostProcessManager::GetPostprocess() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801671)

<a id="sym-801727"></a>

## FDisplayClusterViewportPostProcessManager::FindPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 81 · function

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> FDisplayClusterViewportPostProcessManager::FindPostProcess(const FString & InPostprocessId) const
```

Возвращает результат ImplFindPostProcess с аргументами InPostprocessId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ImplFindPostProcess(InPostprocessId)
```

<a id="sym-801728"></a>

## FDisplayClusterViewportPostProcessManager::ImplFindPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 87 · prototype

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> FDisplayClusterViewportPostProcessManager::ImplFindPostProcess(const FString & InPostprocessId) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801676)

<a id="sym-801729"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewBeforeWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 90 · prototype

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewBeforeWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801696)

<a id="sym-801730"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 91 · prototype

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessViewAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801697)

<a id="sym-801731"></a>

## FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessFrameAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessManager.h, строка 92 · prototype

```
void FDisplayClusterViewportPostProcessManager::ImplPerformPostProcessFrameAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterViewportManagerProxy * InViewportManagerProxy) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801698)

<a id="sym-801732"></a>

## FDisplayClusterViewportPostProcessOutputRemap::ImplInitializeOutputRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 31 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::ImplInitializeOutputRemap()
```

AST · строки 31–42

```
33 Если (!OutputRemapMesh.IsValid())
35   Записывает в OutputRemapMesh значение IDisplayCluster::Get().GetRenderMgr()->CreateMeshComponent()
39 Вызывает ExternalFile.Empty()
41 Возвращает OutputRemapMesh.IsValid()
```

<a id="sym-801733"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ExternalFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 44 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ExternalFile(const FString & InExternalFile)
```

AST · строки 44–99

```
46 Вызывает check(IsInGameThread())
49 Если (InExternalFile.IsEmpty())
51   Вызывает UpdateConfiguration_Disabled()
53   Возвращает false
57 Объявляет — FString FullPathFileName = DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(InExternalFile);
60 Если (ExternalFile.Equals(FullPathFileName, ESearchCase::IgnoreCase))
62   Возвращает IsEnabled()
65 Если (!FPaths::FileExists(FullPathFileName))
67   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "OutputRemap - Failed to find file '%ls'", *FullPathFileName)
68   Вызывает UpdateConfiguration_Disabled()
71   Записывает в ExternalFile значение FullPathFileName
73   Возвращает false
77 Объявляет — FDisplayClusterRender_MeshGeometry MeshGeometry;
78 Если (!MeshGeometry.LoadFromFile(FullPathFileName))
80   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "OutputRemap - Failed to load ext mesh from file '%ls'", *FullPathFileName)
81   Вызывает UpdateConfiguration_Disabled()
84   Записывает в ExternalFile значение FullPathFileName
86 Иначе
86   Если (ImplInitializeOutputRemap())
89     Вызывает OutputRemapMesh->SetGeometryFunc(EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace)
90     Вызывает OutputRemapMesh->AssignMeshGeometry(&MeshGeometry)
93     Записывает в ExternalFile значение FullPathFileName
95     Возвращает true
98 Возвращает false
```

<a id="sym-801734"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 101 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMesh(UStaticMesh * InStaticMesh)
```

AST · строки 101–132

```
103 Вызывает check(IsInGameThread())
106 Если (InStaticMesh == nullptr)
108   Вызывает UpdateConfiguration_Disabled()
110   Возвращает false
114 Если (OutputRemapMesh.IsValid() && !OutputRemapMesh->IsMeshComponentRefGeometryDirty())
116   Объявляет — const UStaticMesh* AssignedStaticMesh = OutputRemapMesh->GetStaticMesh();
117   Если (AssignedStaticMesh == InStaticMesh)
119     Возвращает IsEnabled()
123 Если (ImplInitializeOutputRemap())
125   Вызывает OutputRemapMesh->SetGeometryFunc(EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace)
126   Вызывает OutputRemapMesh->AssignStaticMesh(InStaticMesh, FDisplayClusterMeshUVs())
128   Возвращает true
131 Возвращает false
```

<a id="sym-801735"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 134 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMeshComponent(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 134–166

```
136 Вызывает check(IsInGameThread())
139 Если (InStaticMeshComponent == nullptr)
141   Вызывает UpdateConfiguration_Disabled()
143   Возвращает false
147 Если (OutputRemapMesh.IsValid() && !OutputRemapMesh->IsMeshComponentRefGeometryDirty())
149   Объявляет — const UStaticMeshComponent* AssignedStaticMeshComponent = OutputRemapMesh->GetStaticMeshComponent();
150   Если (AssignedStaticMeshComponent == InStaticMeshComponent)
152     Возвращает IsEnabled()
157 Если (ImplInitializeOutputRemap())
159   Вызывает OutputRemapMesh->SetGeometryFunc(EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace)
160   Вызывает OutputRemapMesh->AssignStaticMeshComponentRefs(InStaticMeshComponent, FDisplayClusterMeshUVs())
162   Возвращает true
165 Возвращает false
```

<a id="sym-801736"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 168 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ProceduralMeshComponent(UProceduralMeshComponent * InProceduralMeshComponent)
```

AST · строки 168–200

```
170 Вызывает check(IsInGameThread())
173 Если (InProceduralMeshComponent == nullptr)
175   Вызывает UpdateConfiguration_Disabled()
177   Возвращает false
181 Если (OutputRemapMesh.IsValid() && !OutputRemapMesh->IsMeshComponentRefGeometryDirty())
183   Объявляет — const UProceduralMeshComponent* AssignedProceduralMeshComponent = OutputRemapMesh->GetProceduralMeshComponent();
184   Если (AssignedProceduralMeshComponent == InProceduralMeshComponent)
186     Возвращает IsEnabled()
191 Если (ImplInitializeOutputRemap())
193   Вызывает OutputRemapMesh->SetGeometryFunc(EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace)
194   Вызывает OutputRemapMesh->AssignProceduralMeshComponentRefs(InProceduralMeshComponent, FDisplayClusterMeshUVs())
196   Возвращает true
199 Возвращает false
```

<a id="sym-801737"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_Disabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 202 · function

```
void FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_Disabled()
```

AST · строки 202–208

```
204 Вызывает check(IsInGameThread())
206 Вызывает ExternalFile.Empty()
207 Вызывает OutputRemapMesh.Reset()
```

<a id="sym-801738"></a>

## FDisplayClusterViewportPostProcessOutputRemap::MarkProceduralMeshComponentGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 210 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::MarkProceduralMeshComponentGeometryDirty(const FName & InComponentName)
```

AST · строки 210–223

```
213 Если (OutputRemapMesh.IsValid() && OutputRemapMesh->GetGeometrySource() == EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef)
215   Если (InComponentName == NAME_None || OutputRemapMesh->EqualsMeshComponentName(InComponentName))
217     Вызывает OutputRemapMesh->MarkMeshComponentRefGeometryDirty()
218     Возвращает true
222 Возвращает false
```

<a id="sym-801739"></a>

## FDisplayClusterViewportPostProcessOutputRemap::PerformPostProcessFrame_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.cpp, строка 225 · function

```
void FDisplayClusterViewportPostProcessOutputRemap::PerformPostProcessFrame_RenderThread(FRHICommandListImmediate & RHICmdList,const TArray<FRHITexture * > * InFrameTargets,const TArray<FRHITexture * > * InAdditionalFrameTargets) const
```

AST · строки 225–247

```
227 Вызывает check(IsInRenderingThread())
229 Если (InFrameTargets && InAdditionalFrameTargets && OutputRemapMesh.IsValid())
231   Объявляет — const IDisplayClusterRender_MeshComponentProxy* MeshProxy = OutputRemapMesh->GetMeshComponentProxy_RenderThread();
232   Если (MeshProxy!=nullptr && MeshProxy->IsEnabled_RenderThread())
234     Цикл — for (int32 Index = 0; Index < InFrameTargets->Num(); Index++)
236       Объявляет — FRHITexture* InOutTexture = (*InFrameTargets)[Index];
237       Объявляет — FRHITexture* TempTargetableTexture = (*InAdditionalFrameTargets)[Index];
239       Объявляет — static IDisplayClusterShaders& ShadersAPI = IDisplayClusterShaders::Get();
240       Если (ShadersAPI.RenderPostprocess_OutputRemap(RHICmdList, InOutTexture, TempTargetableTexture, *MeshProxy))
242         Вызывает TransitionAndCopyTexture(RHICmdList, TempTargetableTexture, InOutTexture, {})
```

<a id="sym-801740"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ExternalFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 23 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ExternalFile(const FString & InExternalFile)
```

[Разбор связанной реализации](symbols-0802.md#sym-801733)

Комментарий исходника

```
Game thread update calls
```

<a id="sym-801741"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 24 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0802.md#sym-801734)

<a id="sym-801742"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 25 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_StaticMeshComponent(UStaticMeshComponent * InStaticMeshComponent)
```

[Разбор связанной реализации](symbols-0802.md#sym-801735)

<a id="sym-801743"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 26 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_ProceduralMeshComponent(UProceduralMeshComponent * InProceduralMeshComponent)
```

[Разбор связанной реализации](symbols-0802.md#sym-801736)

<a id="sym-801744"></a>

## FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_Disabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 27 · prototype

```
void FDisplayClusterViewportPostProcessOutputRemap::UpdateConfiguration_Disabled()
```

[Разбор связанной реализации](symbols-0802.md#sym-801737)

<a id="sym-801745"></a>

## FDisplayClusterViewportPostProcessOutputRemap::MarkProceduralMeshComponentGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 29 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::MarkProceduralMeshComponentGeometryDirty(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0802.md#sym-801738)

<a id="sym-801746"></a>

## FDisplayClusterViewportPostProcessOutputRemap::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 31 · function

```
bool FDisplayClusterViewportPostProcessOutputRemap::IsEnabled() const
```

Возвращает результат OutputRemapMesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает OutputRemapMesh.IsValid()
```

<a id="sym-801747"></a>

## FDisplayClusterViewportPostProcessOutputRemap::PerformPostProcessFrame_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 37 · prototype

```
void FDisplayClusterViewportPostProcessOutputRemap::PerformPostProcessFrame_RenderThread(FRHICommandListImmediate & RHICmdList,const TArray<FRHITexture * > * InFrameTargets=nullptr,const TArray<FRHITexture * > * InAdditionalFrameTargets=nullptr) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801739)

<a id="sym-801748"></a>

## FDisplayClusterViewportPostProcessOutputRemap::ImplInitializeOutputRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Postprocess/DisplayClusterViewportPostProcessOutputRemap.h, строка 40 · prototype

```
bool FDisplayClusterViewportPostProcessOutputRemap::ImplInitializeOutputRemap()
```

[Разбор связанной реализации](symbols-0802.md#sym-801732)

<a id="sym-801749"></a>

## FDisplayClusterViewportManagerPreview::FDisplayClusterViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 18 · function

```
FDisplayClusterViewportManagerPreview::FDisplayClusterViewportManagerPreview(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 18–20

```
19 Инициализирует — : Configuration(InConfiguration)
20 Пустое тело функции.
```

<a id="sym-801750"></a>

## FDisplayClusterViewportManagerPreview::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 22 · function

```
FString FDisplayClusterViewportManagerPreview::GetClusterNodeId() const
```

AST · строки 22–64

```
24 Если (const UDisplayClusterConfigurationData* CurrentConfigData = Configuration->GetConfigurationData())
26   Объявляет — TArray<FString> ExistClusterNodesIDs;
27   Вызывает CurrentConfigData->Cluster->GetNodeIds(ExistClusterNodesIDs)
28   Если (!ExistClusterNodesIDs.IsEmpty())
31     Объявляет — int32 NodeIndex = ExistClusterNodesIDs.Find(Configuration->GetClusterNodeId());
32     Если (NodeIndex == INDEX_NONE)
35       Записывает в NodeIndex значение 0
37     Иначе
37       Если (!PreviewRenderFrame.IsValid())
41         Операция — NodeIndex++
45     Если (!ExistClusterNodesIDs.IsValidIndex(NodeIndex))
47       Записывает в NodeIndex значение 0
50       Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
52         Вызывает ViewportManager->OnEntireClusterPreviewRendered()
56       Вызывает OnEntireClusterPreviewGenerated.ExecuteIfBound()
59     Возвращает ExistClusterNodesIDs[NodeIndex]
63 Возвращает TEXT("")
```

<a id="sym-801751"></a>

## FDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 66 · function

```
void FDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering()
```

AST · строки 66–70

```
68 Вызывает PreviewRenderFrame.Reset()
69 Записывает в bEntireClusterRendered значение false
```

<a id="sym-801752"></a>

## FDisplayClusterViewportManagerPreview::OnPostRenderPreviewTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 72 · function

```
void FDisplayClusterViewportManagerPreview::OnPostRenderPreviewTick()
```

AST · строки 72–79

```
75 Если (Configuration->GetPreviewSettings().bPreviewICVFXFrustums)
77   Вызывает RenderPreviewFrustums()
```

<a id="sym-801753"></a>

## FDisplayClusterViewportManagerPreview::OnPreviewRenderTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 81 · function

```
void FDisplayClusterViewportManagerPreview::OnPreviewRenderTick()
```

AST · строки 81–197

```
83 Объявляет — ADisplayClusterRootActor* SceneRootActor = Configuration->GetRootActor(EDisplayClusterRootActorType::Scene);
84 Объявляет — UWorld* CurrentWorld = SceneRootActor ? SceneRootActor->GetWorld() : nullptr;
85 Если (!CurrentWorld)
88   Завершает вызов без значения
92 Объявляет — ADisplayClusterRootActor* RootActorProxy = Configuration->GetRootActor(EDisplayClusterRootActorType::Preview);
93 Если (RootActorProxy && RootActorProxy != SceneRootActor)
104   Вызывает RootActorProxy->ForEachComponent<UPrimitiveComponent>(true, [&](UPrimitiveComponent* ProxyComponent) { if (!IsValid(ProxyComponent)) { return; } SceneRootActor->ForEachComponent<UPrimitiveComponent>(true, [&](UPrimitiveComponent* SceneComponent) { if (!IsValid(SceneComponent)) { return; } const FName SceneComponentName = SceneComponent->GetFName(); const FName ProxyComponentName = ProxyComponent->GetFName(); // Propagate the component transformation from the scene to the proxy. if (SceneComponentName == ProxyComponentName) { const FTransform NewRelativeTransform = SceneComponent->GetRelativeTransform(); const FTransform OldRelativeTransform = ProxyComponent->GetRelativeTransform(); if (!NewRelativeTransform.Equals(OldRelativeTransform, UE_KINDA_SMALL_NUMBER)) { ProxyComponent->SetRelativeTransform(NewRelativeTransform); } } }); })
135 Объявляет — const FDisplayClusterRenderFrameSettings& RenderFrameSetting = Configuration->GetRenderFrameSettings();
138 Если (++TickPerFrameCounter < RenderFrameSetting.PreviewSettings.TickPerFrame)
140   Завершает вызов без значения
142 Записывает в TickPerFrameCounter значение 0
144 Объявляет — int32 ViewportsAmmount = RenderFrameSetting.PreviewSettings.ViewportsPerFrame;
145 Объявляет — int32 CycleDepth = 0;
146 Объявляет — FString FirstClusterNodeId;
148 Цикл с условием — while (ViewportsAmmount > 0)
151   Объявляет — const FString CurrentClusterNodeId = GetClusterNodeId();
152   Если (CurrentClusterNodeId.IsEmpty())
155     Вызывает Release()
157     Завершает вызов без значения
160   Если (FirstClusterNodeId.IsEmpty())
162     Записывает в FirstClusterNodeId значение CurrentClusterNodeId
166   Если (CycleDepth++ && !PreviewRenderFrame.IsValid() && FirstClusterNodeId == CurrentClusterNodeId)
169     Выходит из ближайшего цикла или switch — break;
173   Если (CycleDepth > 100)
176     Завершает вызов без значения
179   Объявляет — const FString& CurrentClusterNodeIdCfg = Configuration->GetClusterNodeId();
180   Если (CurrentClusterNodeIdCfg != CurrentClusterNodeId || !PreviewRenderFrame.IsValid())
183     Если (!InitializeClusterNodePreview(Configuration->GetRenderFrameSettings().PreviewSettings.EntireClusterPreviewRenderMode, CurrentWorld, CurrentClusterNodeId, nullptr))
186       Переходит к следующей итерации — continue;
191   Записывает в ViewportsAmmount значение RenderClusterNodePreview(ViewportsAmmount)
195   Вызывает GetClusterNodeId()
```

<a id="sym-801754"></a>

## FDisplayClusterViewportManagerPreview::OnPreviewRenderTick::__anon44fa4b620102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 105 · function

```
FDisplayClusterViewportManagerPreview::OnPreviewRenderTick::__anon44fa4b620102(UPrimitiveComponent* ProxyComponent)
```

Лямбда AST · строки 105–132

```
104 Захват лямбды — [&]
106 Если (!IsValid(ProxyComponent))
108   Завершает вызов без значения
111 Вызывает SceneRootActor->ForEachComponent<UPrimitiveComponent>(true, [&](UPrimitiveComponent* SceneComponent) { if (!IsValid(SceneComponent)) { return; } const FName SceneComponentName = SceneComponent->GetFName(); const FName ProxyComponentName = ProxyComponent->GetFName(); // Propagate the component transformation from the scene to the proxy. if (SceneComponentName == ProxyComponentName) { const FTransform NewRelativeTransform = SceneComponent->GetRelativeTransform(); const FTransform OldRelativeTransform = ProxyComponent->GetRelativeTransform(); if (!NewRelativeTransform.Equals(OldRelativeTransform, UE_KINDA_SMALL_NUMBER)) { ProxyComponent->SetRelativeTransform(NewRelativeTransform); } } })
```

<a id="sym-801755"></a>

## FDisplayClusterViewportManagerPreview::OnPreviewRenderTick::__anon44fa4b620102::__anon44fa4b620202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 112 · function

```
FDisplayClusterViewportManagerPreview::OnPreviewRenderTick::__anon44fa4b620102::__anon44fa4b620202(UPrimitiveComponent* SceneComponent)
```

Лямбда AST · строки 112–131

```
111 Захват лямбды — [&]
113 Если (!IsValid(SceneComponent))
115   Завершает вызов без значения
118 Объявляет — const FName SceneComponentName = SceneComponent->GetFName();
119 Объявляет — const FName ProxyComponentName = ProxyComponent->GetFName();
122 Если (SceneComponentName == ProxyComponentName)
124   Объявляет — const FTransform NewRelativeTransform = SceneComponent->GetRelativeTransform();
125   Объявляет — const FTransform OldRelativeTransform = ProxyComponent->GetRelativeTransform();
126   Если (!NewRelativeTransform.Equals(OldRelativeTransform, UE_KINDA_SMALL_NUMBER))
128     Вызывает ProxyComponent->SetRelativeTransform(NewRelativeTransform)
```

<a id="sym-801756"></a>

## FDisplayClusterViewportManagerPreview::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 199 · function

```
void FDisplayClusterViewportManagerPreview::Update()
```

AST · строки 199–212

```
203 Объявляет — TSet<const UMeshComponent*> MeshComponentsVisited;
205 Перебор — for (const TSharedPtr<FDisplayClusterViewportPreview, ESPMode::ThreadSafe>& ViewportPreviewIt : GetEntireClusterPreviewViewportsImpl())
207   Если (ViewportPreviewIt.IsValid())
209     Вызывает ViewportPreviewIt->Update(MeshComponentsVisited)
```

<a id="sym-801757"></a>

## FDisplayClusterViewportManagerPreview::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 214 · function

```
void FDisplayClusterViewportManagerPreview::Release()
```

AST · строки 214–225

```
216 Перебор — for (const TSharedPtr<FDisplayClusterViewportPreview, ESPMode::ThreadSafe>& ViewportPreviewIt : GetEntireClusterPreviewViewportsImpl())
218   Если (ViewportPreviewIt.IsValid())
220     Вызывает ViewportPreviewIt->Release()
224 Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-801758"></a>

## FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 227 · function

```
const TArray<TSharedPtr<IDisplayClusterViewportPreview,ESPMode::ThreadSafe>> FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports() const
```

AST · строки 227–242

```
232 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportPreview, ESPMode::ThreadSafe>> InViewports = GetEntireClusterPreviewViewportsImpl();
233 Объявляет — TArray<TSharedPtr<IDisplayClusterViewportPreview, ESPMode::ThreadSafe>> OutViewports;
235 Вызывает OutViewports.Reserve(InViewports.Num())
236 Перебор — for (TSharedPtr<FDisplayClusterViewportPreview, ESPMode::ThreadSafe>& InViewportIt : InViewports)
238   Вызывает OutViewports.Add(InViewportIt)
241 Возвращает OutViewports
```

<a id="sym-801759"></a>

## FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewportsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 244 · function

```
const TArray<TSharedPtr<FDisplayClusterViewportPreview,ESPMode::ThreadSafe>> FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewportsImpl() const
```

AST · строки 244–260

```
246 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportPreview, ESPMode::ThreadSafe>> OutViewports;
248 Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
250   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetEntireClusterViewports())
252     Если (ViewportIt.IsValid() && ViewportIt->IsResourceUsed(EDisplayClusterViewportResource::OutputPreviewTargetableResources))
254       Вызывает OutViewports.Add(ViewportIt->ViewportPreview)
259 Возвращает OutViewports
```

<a id="sym-801760"></a>

## FDisplayClusterViewportManagerPreview::RegisterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 262 · function

```
void FDisplayClusterViewportManagerPreview::RegisterPreviewRendering()
```

Передаёт управление FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent с аргументами EDisplayClusteViewportManagerPreviewRenderingEvent::Create, this. Сам вызов записан как отдельная инструкция.

AST · строки 262–266

```
265 Вызывает FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(EDisplayClusteViewportManagerPreviewRenderingEvent::Create, this)
```

<a id="sym-801761"></a>

## FDisplayClusterViewportManagerPreview::UnregisterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 268 · function

```
void FDisplayClusterViewportManagerPreview::UnregisterPreviewRendering()
```

Передаёт управление FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent с аргументами EDisplayClusteViewportManagerPreviewRenderingEvent::Remove, this. Сам вызов записан как отдельная инструкция.

AST · строки 268–273

```
271 Вызывает FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(EDisplayClusteViewportManagerPreviewRenderingEvent::Remove, this)
```

<a id="sym-801762"></a>

## FDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.cpp, строка 275 · function

```
void FDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender(bool bEnablePreviewRendering)
```

AST · строки 275–293

```
277 Если (bEnablePreviewRendering)
279   Вызывает FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(EDisplayClusteViewportManagerPreviewRenderingEvent::Render, this)
280   Записывает в bEntireClusterPreview значение true
282 Иначе
282   Если (bEntireClusterPreview)
284     Вызывает FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(EDisplayClusteViewportManagerPreviewRenderingEvent::Stop, this)
286     Вызывает ResetEntireClusterPreviewRendering()
289     Вызывает Configuration->ReleaseConfiguration()
291     Записывает в bEntireClusterPreview значение false
```

<a id="sym-801763"></a>

## FDisplayClusterViewportManagerPreview::FDisplayClusterViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 22 · prototype

```
FDisplayClusterViewportManagerPreview::FDisplayClusterViewportManagerPreview(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801749)

<a id="sym-801764"></a>

## FDisplayClusterViewportManagerPreview::~FDisplayClusterViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 23 · prototype

```
FDisplayClusterViewportManagerPreview::~FDisplayClusterViewportManagerPreview()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801765"></a>

## FDisplayClusterViewportManagerPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 27 · function

```
TSharedPtr<IDisplayClusterViewportManagerPreview,ESPMode::ThreadSafe> FDisplayClusterViewportManagerPreview::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает AsShared()
```

<a id="sym-801766"></a>

## FDisplayClusterViewportManagerPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 32 · function

```
TSharedPtr<const IDisplayClusterViewportManagerPreview,ESPMode::ThreadSafe> FDisplayClusterViewportManagerPreview::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает AsShared()
```

<a id="sym-801767"></a>

## FDisplayClusterViewportManagerPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 37 · function

```
IDisplayClusterViewportConfiguration & FDisplayClusterViewportManagerPreview::GetConfiguration()
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–40

```
39 Возвращает Configuration.Get()
```

<a id="sym-801768"></a>

## FDisplayClusterViewportManagerPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 42 · function

```
const IDisplayClusterViewportConfiguration & FDisplayClusterViewportManagerPreview::GetConfiguration() const
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает Configuration.Get()
```

<a id="sym-801769"></a>

## FDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 47 · prototype

```
void FDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender(bool bEnablePreviewRendering)
```

[Разбор связанной реализации](symbols-0802.md#sym-801762)

<a id="sym-801770"></a>

## FDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 48 · prototype

```
void FDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering()
```

[Разбор связанной реализации](symbols-0802.md#sym-801751)

<a id="sym-801771"></a>

## FDisplayClusterViewportManagerPreview::InitializeClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 50 · prototype

```
bool FDisplayClusterViewportManagerPreview::InitializeClusterNodePreview(const EDisplayClusterRenderFrameMode InRenderMode,UWorld * InWorld,const FString & InClusterNodeId,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801818)

<a id="sym-801772"></a>

## FDisplayClusterViewportManagerPreview::RenderClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 51 · prototype

```
int32 FDisplayClusterViewportManagerPreview::RenderClusterNodePreview(const int32 InViewportsAmmount,FViewport * InViewport=nullptr,FCanvas * SceneCanvas=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801817)

<a id="sym-801773"></a>

## FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 53 · prototype

```
const TArray<TSharedPtr<IDisplayClusterViewportPreview,ESPMode::ThreadSafe>> FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801758)

<a id="sym-801774"></a>

## FDisplayClusterViewportManagerPreview::GetOnClusterNodePreviewGenerated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 55 · function

```
FOnOnClusterNodePreviewGenerated & FDisplayClusterViewportManagerPreview::GetOnClusterNodePreviewGenerated()
```

Границы Ctags · строки 55–58

```
57 Возвращает OnClusterNodePreviewGenerated
```

<a id="sym-801775"></a>

## FDisplayClusterViewportManagerPreview::GetOnEntireClusterPreviewGenerated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 60 · function

```
FOnOnEntireClusterPreviewGenerated & FDisplayClusterViewportManagerPreview::GetOnEntireClusterPreviewGenerated()
```

Границы Ctags · строки 60–63

```
62 Возвращает OnEntireClusterPreviewGenerated
```

<a id="sym-801776"></a>

## FDisplayClusterViewportManagerPreview::RegisterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 68 · prototype

```
void FDisplayClusterViewportManagerPreview::RegisterPreviewRendering()
```

[Разбор связанной реализации](symbols-0802.md#sym-801760)

Комментарий исходника

```
Register this class with the preview rendering pipeline.
```

<a id="sym-801777"></a>

## FDisplayClusterViewportManagerPreview::UnregisterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 71 · prototype

```
void FDisplayClusterViewportManagerPreview::UnregisterPreviewRendering()
```

[Разбор связанной реализации](symbols-0802.md#sym-801761)

Комментарий исходника

```
Remove this class from the preview rendering pipeline.
```

<a id="sym-801778"></a>

## FDisplayClusterViewportManagerPreview::OnPreviewRenderTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 74 · prototype

```
void FDisplayClusterViewportManagerPreview::OnPreviewRenderTick()
```

[Разбор связанной реализации](symbols-0802.md#sym-801753)

Комментарий исходника

```
Rendering multiple viewports from the entire cluster. These numbers are in the preview settings.
```

<a id="sym-801779"></a>

## FDisplayClusterViewportManagerPreview::OnPostRenderPreviewTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 77 · prototype

```
void FDisplayClusterViewportManagerPreview::OnPostRenderPreviewTick()
```

[Разбор связанной реализации](symbols-0802.md#sym-801752)

Комментарий исходника

```
Rendering of special debug objects after preview (Frustum, etc.).
```

<a id="sym-801780"></a>

## FDisplayClusterViewportManagerPreview::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 80 · prototype

```
void FDisplayClusterViewportManagerPreview::Update()
```

[Разбор связанной реализации](symbols-0802.md#sym-801756)

Комментарий исходника

```
Update viewports preview.
```

<a id="sym-801781"></a>

## FDisplayClusterViewportManagerPreview::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 83 · prototype

```
void FDisplayClusterViewportManagerPreview::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801757)

Комментарий исходника

```
Release viewports preview.
```

<a id="sym-801782"></a>

## FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewportsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 87 · prototype

```
const TArray<TSharedPtr<FDisplayClusterViewportPreview,ESPMode::ThreadSafe>> FDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewportsImpl() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801759)

Комментарий исходника

```
Retrieve viewport preview instances for the entire cluster.
```

<a id="sym-801783"></a>

## FDisplayClusterViewportManagerPreview::RenderFrustumPreviewForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 90 · prototype

```
void FDisplayClusterViewportManagerPreview::RenderFrustumPreviewForViewport(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801816)

Комментарий исходника

```
Render frustum for viewport.
```

<a id="sym-801784"></a>

## FDisplayClusterViewportManagerPreview::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 93 · prototype

```
FString FDisplayClusterViewportManagerPreview::GetClusterNodeId() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801750)

Комментарий исходника

```
Getting the cluster node ID for preview.
```

<a id="sym-801785"></a>

## FDisplayClusterViewportManagerPreview::RenderPreviewFrustums

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 96 · prototype

```
void FDisplayClusterViewportManagerPreview::RenderPreviewFrustums()
```

[Разбор связанной реализации](symbols-0802.md#sym-801815)

Комментарий исходника

```
Render preview frustums.
```

<a id="sym-801786"></a>

## FDisplayClusterViewportManagerPreview::RenderViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview.h, строка 99 · prototype

```
bool FDisplayClusterViewportManagerPreview::RenderViewportPreview(FViewport * InViewport,FCanvas * InSceneCanvas)
```

[Разбор связанной реализации](symbols-0802.md#sym-801819)

Комментарий исходника

```
Render ViewFamily with viewport.
```

<a id="sym-801787"></a>

## UE::DisplayCluster::ViewportManagerPreview::GetViewportManagerPreviewRenderingSingleton

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 32 · function

```
FDisplayClusterViewportManagerPreviewRenderingSingleton & UE::DisplayCluster::ViewportManagerPreview::GetViewportManagerPreviewRenderingSingleton()
```

Границы Ctags · строки 32–37

```
34 Объявляет — static FDisplayClusterViewportManagerPreviewRenderingSingleton ViewportManagerPreviewRenderingSingleton;
36 Возвращает ViewportManagerPreviewRenderingSingleton
```

<a id="sym-801788"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::HandleRenderRequest

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 41 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::HandleRenderRequest()
```

AST · строки 41–59

```
43 Если (!GDisplayClusterViewportManagerPreviewRenderingEnable)
45   Завершает вызов без значения
48 Если (GDisplayClusterViewportManagerPreviewRenderingOptimization)
51   Записывает в bRenderPreviewRequested значение true
53 Иначе
55   Вызывает RenderPreview()
58 Вызывает PostRenderPreviewTick()
```

<a id="sym-801789"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::RenderPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 61 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::RenderPreview() const
```

AST · строки 61–67

```
63 Если (FDisplayClusterViewportManagerPreview* ViewportManagerPreview = GetViewportManagerPreview())
65   Вызывает ViewportManagerPreview->OnPreviewRenderTick()
```

<a id="sym-801790"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::PostRenderPreviewTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 69 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::PostRenderPreviewTick() const
```

AST · строки 69–75

```
71 Если (FDisplayClusterViewportManagerPreview* ViewportManagerPreview = GetViewportManagerPreview())
73   Вызывает ViewportManagerPreview->OnPostRenderPreviewTick()
```

<a id="sym-801791"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 79 · function

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(const EDisplayClusteViewportManagerPreviewRenderingEvent InPreviewEvent,FDisplayClusterViewportManagerPreview * InViewportManagerPreview)
```

AST · строки 79–82

```
81 Вызывает GetViewportManagerPreviewRenderingSingleton().HandleEventImpl(InPreviewEvent, InViewportManagerPreview)
```

<a id="sym-801792"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 84 · function

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl(const EDisplayClusteViewportManagerPreviewRenderingEvent InPreviewEvent,FDisplayClusterViewportManagerPreview * InViewportManagerPreview)
```

AST · строки 84–132

```
86 Объявляет — const int32 PreviewObjectIndex = PreviewObjects.IndexOfByPredicate([InViewportManagerPreview](const FDisplayClusterViewportManagerPreviewRenderingInstance& PreviewObjectIt) { return PreviewObjectIt.IsEqual(InViewportManagerPreview); });
91 Выбор ветви — switch (InPreviewEvent)
93   Ветка EDisplayClusteViewportManagerPreviewRenderingEvent::Create
94     Если (PreviewObjectIndex == INDEX_NONE)
96       Вызывает PreviewObjects.Add(FDisplayClusterViewportManagerPreviewRenderingInstance(InViewportManagerPreview->AsShared()))
98     Выходит из ближайшего цикла или switch — break;
100   Ветка EDisplayClusteViewportManagerPreviewRenderingEvent::Remove
101     Если (PreviewObjectIndex != INDEX_NONE)
103       Вызывает PreviewObjects.RemoveAt(PreviewObjectIndex)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка EDisplayClusteViewportManagerPreviewRenderingEvent::Stop
108     Если (PreviewObjectIndex != INDEX_NONE)
110       Вызывает PreviewObjects[PreviewObjectIndex].HandleStopRenderRequest()
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EDisplayClusteViewportManagerPreviewRenderingEvent::Render
115     Если (PreviewObjectIndex != INDEX_NONE)
117       Вызывает PreviewObjects[PreviewObjectIndex].HandleRenderRequest()
119     Иначе
122       Объявляет — const int32 NewIndex = PreviewObjects.Add(FDisplayClusterViewportManagerPreviewRenderingInstance(InViewportManagerPreview->AsShared()));
123       Вызывает PreviewObjects[NewIndex].HandleRenderRequest()
125     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
131 Вызывает UpdateTickableGameObject()
```

<a id="sym-801793"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl::__anon37dc9dc00102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 87 · function

```
FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl::__anon37dc9dc00102(const FDisplayClusterViewportManagerPreviewRenderingInstance& PreviewObjectIt)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [InViewportManagerPreview]
88 Возвращает PreviewObjectIt.IsEqual(InViewportManagerPreview)
```

<a id="sym-801794"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::UpdateTickableGameObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 134 · function

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::UpdateTickableGameObject()
```

AST · строки 134–148

```
136 Если (PreviewObjects.IsEmpty())
138   Вызывает TickableGameObject.Reset()
140 Иначе
142   Если (!TickableGameObject.IsValid())
144     Записывает в TickableGameObject значение MakeUnique<FDisplayClusterTickableGameObject >()
145     Вызывает TickableGameObject->OnTick().AddRaw(this, &FDisplayClusterViewportManagerPreviewRenderingSingleton::Tick)
```

<a id="sym-801795"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 150 · function

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::Tick(float DeltaTime)
```

AST · строки 150–173

```
152 Если (!GDisplayClusterViewportManagerPreviewRenderingOptimization || !GDisplayClusterViewportManagerPreviewRenderingEnable)
154   Завершает вызов без значения
158 Объявляет — int32 NextPreviewObjectIndex = GetNextPreviewObject();
159 Если (NextPreviewObjectIndex == INDEX_NONE)
162   Вызывает BeginNewRenderCycle()
165   Записывает в NextPreviewObjectIndex значение GetNextPreviewObject()
168 Если (NextPreviewObjectIndex != INDEX_NONE)
171   Вызывает PreviewObjects[NextPreviewObjectIndex].RenderPreview()
```

<a id="sym-801796"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::GetNextPreviewObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 175 · function

```
int32 FDisplayClusterViewportManagerPreviewRenderingSingleton::GetNextPreviewObject()
```

AST · строки 175–202

```
177 Объявляет — int32 OutIndex = INDEX_NONE;
180 Объявляет — TArray<FDisplayClusterViewportManagerPreviewRenderingInstance> NewPreviewObjects;
181 Вызывает NewPreviewObjects.Reserve(PreviewObjects.Num())
183 Перебор — for (FDisplayClusterViewportManagerPreviewRenderingInstance& PreviewObjectIt : PreviewObjects)
185   Если (PreviewObjectIt.GetViewportManagerPreview())
187     Если (OutIndex == INDEX_NONE && PreviewObjectIt.ShouldRenderPreview())
190       Вызывает PreviewObjectIt.MarkAsRendered()
192       Записывает в OutIndex значение NewPreviewObjects.Num()
195     Вызывает NewPreviewObjects.Add(PreviewObjectIt)
199 Записывает в PreviewObjects значение NewPreviewObjects
201 Возвращает OutIndex
```

<a id="sym-801797"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::BeginNewRenderCycle

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.cpp, строка 204 · function

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::BeginNewRenderCycle()
```

AST · строки 204–220

```
206 Перебор — for (FDisplayClusterViewportManagerPreviewRenderingInstance& PreviewObject : PreviewObjects)
208   Если (PreviewObject.ShouldRenderPreview())
211     Завершает вызов без значения
215 Перебор — for (FDisplayClusterViewportManagerPreviewRenderingInstance& PreviewObject : PreviewObjects)
218   Вызывает PreviewObject.MarkAsNotRendered()
```

<a id="sym-801798"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::FDisplayClusterViewportManagerPreviewRenderingInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 35 · prototype

```
FDisplayClusterViewportManagerPreviewRenderingInstance::FDisplayClusterViewportManagerPreviewRenderingInstance()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801799"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::FDisplayClusterViewportManagerPreviewRenderingInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 36 · function

```
FDisplayClusterViewportManagerPreviewRenderingInstance::FDisplayClusterViewportManagerPreviewRenderingInstance(const TSharedRef<FDisplayClusterViewportManagerPreview,ESPMode::ThreadSafe> & InViewportManagerPreview)
```

AST · строки 36–38

```
37 Инициализирует — : ViewportManagerPreviewWeakPtr(InViewportManagerPreview)
38 Пустое тело функции.
```

<a id="sym-801800"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::ShouldRenderPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 42 · function

```
bool FDisplayClusterViewportManagerPreviewRenderingInstance::ShouldRenderPreview() const
```

AST · строки 42–45

```
44 Возвращает bRenderPreviewRequested && !bPreviewRenderingCompleted
```

<a id="sym-801801"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::MarkAsRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 48 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::MarkAsRendered()
```

AST · строки 48–52

```
50 Записывает в bRenderPreviewRequested значение false
51 Записывает в bPreviewRenderingCompleted значение true
```

<a id="sym-801802"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::MarkAsNotRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 55 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::MarkAsNotRendered()
```

Выполняет присваивание bPreviewRenderingCompleted из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в bPreviewRenderingCompleted значение false
```

<a id="sym-801803"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::IsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 61 · function

```
bool FDisplayClusterViewportManagerPreviewRenderingInstance::IsEqual(const FDisplayClusterViewportManagerPreview * InViewportManagerPreview) const
```

AST · строки 61–64

```
63 Возвращает GetViewportManagerPreview() == InViewportManagerPreview && InViewportManagerPreview
```

<a id="sym-801804"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 67 · function

```
FDisplayClusterViewportManagerPreview * FDisplayClusterViewportManagerPreviewRenderingInstance::GetViewportManagerPreview() const
```

AST · строки 67–70

```
69 Возвращает ViewportManagerPreviewWeakPtr.IsValid() ? ViewportManagerPreviewWeakPtr.Pin().Get() : nullptr
```

<a id="sym-801805"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::HandleRenderRequest

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 73 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::HandleRenderRequest()
```

[Разбор связанной реализации](symbols-0802.md#sym-801788)

Комментарий исходника

```
When ViewportManager tries to call the preview rendering, this function will be called.
```

<a id="sym-801806"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::HandleStopRenderRequest

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 75 · function

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::HandleStopRenderRequest()
```

Выполняет присваивание bRenderPreviewRequested из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–79

```
78 Записывает в bRenderPreviewRequested значение false
```

<a id="sym-801807"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::RenderPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 82 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::RenderPreview() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801789)

Комментарий исходника

```
Performs a preview of the rendering for ViewportManager in this container.
```

<a id="sym-801808"></a>

## FDisplayClusterViewportManagerPreviewRenderingInstance::PostRenderPreviewTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 85 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingInstance::PostRenderPreviewTick() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801790)

Комментарий исходника

```
This function is called every tick after rendering the preview.
```

<a id="sym-801809"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 105 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEvent(const EDisplayClusteViewportManagerPreviewRenderingEvent InPreviewEvent,FDisplayClusterViewportManagerPreview * InViewportManagerPreview)
```

[Разбор связанной реализации](symbols-0802.md#sym-801791)

Комментарий исходника

```
The entry point for ViewportManager, which is used to handle all workflow events related to preview rendering.
```

<a id="sym-801810"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 111 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0802.md#sym-801795)

Комментарий исходника

```
This function is used to perform delayed ViewportManager preview rendering requests.
```

<a id="sym-801811"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::UpdateTickableGameObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 114 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::UpdateTickableGameObject()
```

[Разбор связанной реализации](symbols-0802.md#sym-801794)

Комментарий исходника

```
Creating or deleting a Tickable object depends on whether the ViewportManagers list is not empty.
```

<a id="sym-801812"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 117 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::HandleEventImpl(const EDisplayClusteViewportManagerPreviewRenderingEvent InPreviewEvent,FDisplayClusterViewportManagerPreview * InViewportManagerPreview)
```

[Разбор связанной реализации](symbols-0802.md#sym-801792)

Комментарий исходника

```
Implementation of the static HandleEvent() function.
```

<a id="sym-801813"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::GetNextPreviewObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 120 · prototype

```
int32 FDisplayClusterViewportManagerPreviewRenderingSingleton::GetNextPreviewObject()
```

[Разбор связанной реализации](symbols-0802.md#sym-801796)

Комментарий исходника

```
Gets the index of the next ViewportManager container, which can be used for rendering the preview.
```

<a id="sym-801814"></a>

## FDisplayClusterViewportManagerPreviewRenderingSingleton::BeginNewRenderCycle

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreviewRendering.h, строка 123 · prototype

```
void FDisplayClusterViewportManagerPreviewRenderingSingleton::BeginNewRenderCycle()
```

[Разбор связанной реализации](symbols-0802.md#sym-801797)

Комментарий исходника

```
When all registered DCRA objects are drawn, you must call this function to reset the internal flags.
```

<a id="sym-801815"></a>

## FDisplayClusterViewportManagerPreview::RenderPreviewFrustums

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Frustum.cpp, строка 48 · function

```
void FDisplayClusterViewportManagerPreview::RenderPreviewFrustums()
```

AST с фрагментами · строки 48–90

```
50 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl();
51 Объявляет — const UDisplayClusterConfigurationData* CurrentConfigData = Configuration->GetConfigurationData();
53 Если (CurrentConfigData == nullptr || !ViewportManager)
55   Завершает вызов без значения
58 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : CurrentConfigData->Cluster->Nodes)
60   Если (Node.Value == nullptr)
62     Переходит к следующей итерации — continue;
66   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportConfig : Node.Value->Viewports)
68     Если (ViewportConfig.Value->bAllowPreviewFrustumRendering == false #if WITH_EDITOR || ViewportConfig.Value->bIsVisible == false #endif || ViewportConfig.Value == nullptr)
74       Переходит к следующей итерации — continue;
77     Вызывает RenderFrustumPreviewForViewport(ViewportManager->FindViewport(ViewportConfig.Key))
82 Если (Configuration->GetRenderFrameSettings().IsPreviewRendering() && Configuration->GetRenderFrameSettings().PreviewSettings.bPreviewICVFXFrustums)
85   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& InnerCameraViewportIt : FDisplayClusterViewportConfigurationHelpers_ICVFX::GetAllVisibleInnerCameraViewports(*Configuration))
87     Вызывает RenderFrustumPreviewForViewport(InnerCameraViewportIt.Get())
```

<a id="sym-801816"></a>

## FDisplayClusterViewportManagerPreview::RenderFrustumPreviewForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Frustum.cpp, строка 92 · function

```
void FDisplayClusterViewportManagerPreview::RenderFrustumPreviewForViewport(IDisplayClusterViewport * InViewport)
```

AST · строки 92–190

```
94 Если (InViewport == nullptr || InViewport->GetContexts().IsEmpty() || InViewport->GetRenderSettings().bEnable == false)
96   Завершает вызов без значения
100 Объявляет — const TArray<FDisplayClusterViewport_Context>& Contexts = InViewport->GetContexts();
101 Если (!(Contexts.Num() == 1 && Contexts[0].bValidData))
103   Завершает вызов без значения
106 Объявляет — const FMatrix ProjectionMatrix = Contexts[0].ProjectionMatrix;
108 Объявляет — FMatrix ViewRotationMatrix = FInverseRotationMatrix(Contexts[0].ViewRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
113 Объявляет — const FMatrix ViewMatrix = FTranslationMatrix(-Contexts[0].ViewLocation) * ViewRotationMatrix;
116 Объявляет — const FVector ViewOrigin = Contexts[0].ViewLocation;
118 Объявляет — const float FarPlane = Configuration->GetRenderFrameSettings().PreviewSettings.PreviewICVFXFrustumsFarDistance;
119 Объявляет — const float NearPlane = GNearClippingPlane;
120 Объявляет — const FColor Color = FColor::Green;
121 Объявляет — const float Thickness = 1.0f;
123 Объявляет — ADisplayClusterRootActor* SceneRootActor = Configuration->GetRootActor(EDisplayClusterRootActorType::Scene);
124 Объявляет — ULineBatchComponent* LineBatcher = SceneRootActor ? SceneRootActor->GetLineBatchComponent() : nullptr;
125 Если (!LineBatcher)
127   Завершает вызов без значения
131 Объявляет — const float AspectRatio = ProjectionMatrix.M[1][1] / ProjectionMatrix.M[0][0];
132 Объявляет — const bool bIsPerspectiveProjection = true;
135 Объявляет — const float HalfHorizontalFOV = bIsPerspectiveProjection ? FMath::Atan(1.0f / ProjectionMatrix.M[0][0]) : PI / 4.0f;
136 Объявляет — const float HalfVerticalFOV = bIsPerspectiveProjection ? FMath::Atan(1.0f / ProjectionMatrix.M[1][1]) : FMath::Atan((FMath::Tan(PI / 4.0f) / AspectRatio));
137 Объявляет — const float AsymmetricFOVScaleX = ProjectionMatrix.M[2][0];
138 Объявляет — const float AsymmetricFOVScaleY = ProjectionMatrix.M[2][1];
141 Объявляет — const float StartHorizontalTotalLength = NearPlane * FMath::Tan(HalfHorizontalFOV);
142 Объявляет — const float StartVerticalTotalLength = NearPlane * FMath::Tan(HalfVerticalFOV);
143 Объявляет — const FVector StartCameraLeftOffset = ViewMatrix.GetColumn(0) * -StartHorizontalTotalLength * (1 + AsymmetricFOVScaleX);
144 Объявляет — const FVector StartCameraRightOffset = ViewMatrix.GetColumn(0) * StartHorizontalTotalLength * (1 - AsymmetricFOVScaleX);
145 Объявляет — const FVector StartCameraBottomOffset = ViewMatrix.GetColumn(1) * -StartVerticalTotalLength * (1 + AsymmetricFOVScaleY);
146 Объявляет — const FVector StartCameraTopOffset = ViewMatrix.GetColumn(1) * StartVerticalTotalLength * (1 - AsymmetricFOVScaleY);
149 Объявляет — const float EndHorizontalTotalLength = FarPlane * FMath::Tan(HalfHorizontalFOV);
150 Объявляет — const float EndVerticalTotalLength = FarPlane * FMath::Tan(HalfVerticalFOV);
151 Объявляет — const FVector EndCameraLeftOffset = ViewMatrix.GetColumn(0) * -EndHorizontalTotalLength * (1 + AsymmetricFOVScaleX);
152 Объявляет — const FVector EndCameraRightOffset = ViewMatrix.GetColumn(0) * EndHorizontalTotalLength * (1 - AsymmetricFOVScaleX);
153 Объявляет — const FVector EndCameraBottomOffset = ViewMatrix.GetColumn(1) * -EndVerticalTotalLength * (1 + AsymmetricFOVScaleY);
154 Объявляет — const FVector EndCameraTopOffset = ViewMatrix.GetColumn(1) * EndVerticalTotalLength * (1 - AsymmetricFOVScaleY);
156 Объявляет — const FVector CameraDirection = ViewMatrix.GetColumn(2);
159 Объявляет — FVector PreviewFrustumVerts[8];
162 Записывает в PreviewFrustumVerts[0] значение ViewOrigin + CameraDirection * NearPlane + StartCameraRightOffset + StartCameraTopOffset
163 Записывает в PreviewFrustumVerts[1] значение ViewOrigin + CameraDirection * NearPlane + StartCameraRightOffset + StartCameraBottomOffset
164 Записывает в PreviewFrustumVerts[2] значение ViewOrigin + CameraDirection * NearPlane + StartCameraLeftOffset + StartCameraTopOffset
165 Записывает в PreviewFrustumVerts[3] значение ViewOrigin + CameraDirection * NearPlane + StartCameraLeftOffset + StartCameraBottomOffset
168 Записывает в PreviewFrustumVerts[4] значение ViewOrigin + CameraDirection * FarPlane + EndCameraRightOffset + EndCameraTopOffset
169 Записывает в PreviewFrustumVerts[5] значение ViewOrigin + CameraDirection * FarPlane + EndCameraRightOffset + EndCameraBottomOffset
170 Записывает в PreviewFrustumVerts[6] значение ViewOrigin + CameraDirection * FarPlane + EndCameraLeftOffset + EndCameraTopOffset
171 Записывает в PreviewFrustumVerts[7] значение ViewOrigin + CameraDirection * FarPlane + EndCameraLeftOffset + EndCameraBottomOffset
174 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[0], PreviewFrustumVerts[4], Color, SDPG_World, Thickness, 0.f)
175 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[1], PreviewFrustumVerts[5], Color, SDPG_World, Thickness, 0.f)
176 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[2], PreviewFrustumVerts[6], Color, SDPG_World, Thickness, 0.f)
177 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[3], PreviewFrustumVerts[7], Color, SDPG_World, Thickness, 0.f)
180 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[0], PreviewFrustumVerts[1], Color, SDPG_World, Thickness, 0.f)
181 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[1], PreviewFrustumVerts[3], Color, SDPG_World, Thickness, 0.f)
182 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[3], PreviewFrustumVerts[2], Color, SDPG_World, Thickness, 0.f)
183 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[2], PreviewFrustumVerts[0], Color, SDPG_World, Thickness, 0.f)
186 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[4], PreviewFrustumVerts[5], Color, SDPG_World, Thickness, 0.f)
187 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[5], PreviewFrustumVerts[7], Color, SDPG_World, Thickness, 0.f)
188 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[7], PreviewFrustumVerts[6], Color, SDPG_World, Thickness, 0.f)
189 Вызывает LineBatcher->DrawLine(PreviewFrustumVerts[6], PreviewFrustumVerts[4], Color, SDPG_World, Thickness, 0.f)
```

<a id="sym-801817"></a>

## FDisplayClusterViewportManagerPreview::RenderClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Render.cpp, строка 44 · function

```
int32 FDisplayClusterViewportManagerPreview::RenderClusterNodePreview(const int32 InViewportsAmmount,FViewport * InViewport,FCanvas * InSceneCanvas)
```

AST · строки 44–104

```
46 Если (!InViewportsAmmount)
48   Возвращает 0
51 Если (!PreviewRenderFrame.IsValid())
53   Возвращает InViewportsAmmount
58 Объявляет — int32 RenderedViewportsAmount = 0;
59 Цикл с условием — while (RenderViewportPreview(InViewport, InSceneCanvas))
61   Операция — RenderedViewportsAmount++
64   Если (InViewportsAmmount >= 0 && RenderedViewportsAmount >= InViewportsAmmount)
66     Возвращает 0
70 Если (!PreviewRenderFrame.IsValid())
73   Возвращает InViewportsAmmount
77 Если (PreviewRenderFrame->RenderTargets.IsEmpty())
80   Вызывает PreviewRenderFrame.Reset()
81   Операция — RenderedViewportsAmount++
83   Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
87     Вызывает ViewportManager->FinalizeNewFrame()
90     Вызывает ViewportManager->RenderFrame(InViewport)
94   Вызывает OnClusterNodePreviewGenerated.ExecuteIfBound(Configuration->GetClusterNodeId())
98 Если (InViewportsAmmount >= 0)
100   Возвращает FMath::Max(0, InViewportsAmmount - RenderedViewportsAmount)
103 Возвращает 0
```

<a id="sym-801818"></a>

## FDisplayClusterViewportManagerPreview::InitializeClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Render.cpp, строка 106 · function

```
bool FDisplayClusterViewportManagerPreview::InitializeClusterNodePreview(const EDisplayClusterRenderFrameMode InRenderMode,UWorld * InWorld,const FString & InClusterNodeId,FViewport * InViewport)
```

AST · строки 106–138

```
108 Вызывает check(InWorld)
110 Вызывает PreviewRenderFrame.Reset()
112 Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
115   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FDisplayClusterViewportManagerPreview::BeginClusterNodeRendering"), STAT_DisplayClusterViewportManagerPreview_BeginClusterNodeRendering, STATGROUP_NDisplay)
118   Если (Configuration->UpdateConfigurationForClusterNode(InRenderMode, InWorld, InClusterNodeId))
121     Записывает в PreviewRenderFrame значение MakeUnique<FDisplayClusterRenderFrame>()
122     Если (ViewportManager->BeginNewFrame(InViewport, *PreviewRenderFrame))
125       Вызывает ViewportManager->InitializeNewFrame()
128       Вызывает Update()
130       Возвращает true
135 Вызывает PreviewRenderFrame.Reset()
137 Возвращает false
```

<a id="sym-801819"></a>

## FDisplayClusterViewportManagerPreview::RenderViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Render.cpp, строка 140 · function

```
bool FDisplayClusterViewportManagerPreview::RenderViewportPreview(FViewport * InViewport,FCanvas * InSceneCanvas)
```

AST · строки 140–290

```
149 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl();
150 Объявляет — UWorld* PreviewWorld = Configuration->GetCurrentWorld();
151 Если (!ViewportManager || !PreviewWorld)
154   Вызывает PreviewRenderFrame.Reset()
156   Возвращает false
159 Объявляет — FSceneInterface* PreviewScene = PreviewWorld->Scene;
160 Объявляет — FEngineShowFlags EngineShowFlags = FEngineShowFlags(EShowFlagInitMode::ESFIM_Game);
162 Цикл с условием — while(!PreviewRenderFrame->RenderTargets.IsEmpty())
164   Если (PreviewRenderFrame->RenderTargets[0].ViewFamilies.IsEmpty())
166     Вызывает PreviewRenderFrame->RenderTargets.RemoveAt(0)
167     Переходит к следующей итерации — continue;
171   Объявляет — bool bAdditionalViewFamily = false;
172   Цикл с условием — while(!PreviewRenderFrame->RenderTargets[0].ViewFamilies.IsEmpty())
174     Если (PreviewRenderFrame->RenderTargets[0].ViewFamilies[0].Views.IsEmpty())
176       Вызывает PreviewRenderFrame->RenderTargets[0].ViewFamilies.RemoveAt(0)
177       Переходит к следующей итерации — continue;
181     Объявляет — const FDisplayClusterRenderFrameTarget& RenderTargetIt = PreviewRenderFrame->RenderTargets[0];
182     Объявляет — const FDisplayClusterRenderFrameTargetViewFamily& ViewFamiliesIt = PreviewRenderFrame->RenderTargets[0].ViewFamilies[0];
185     Объявляет — FSceneViewFamilyContext ViewFamily = ViewportManager->CreateViewFamilyConstructionValues( RenderTargetIt, PreviewScene, EngineShowFlags, bAdditionalViewFamily );
192     Вызывает ViewportManager->ConfigureViewFamily(RenderTargetIt, ViewFamiliesIt, ViewFamily)
194     Если (RenderTargetIt.CaptureMode == EDisplayClusterViewportCaptureMode::Default && Configuration->GetRenderFrameSettings().IsPostProcessDisabled())
196       Если (ViewFamily.EngineShowFlags.TemporalAA)
198         Вызывает ViewFamily.EngineShowFlags.SetTemporalAA(false)
199         Вызывает ViewFamily.EngineShowFlags.SetAntiAliasing(true)
205     Объявляет — TArray<TSharedPtr<FSceneViewStateReference, ESPMode::ThreadSafe>> ViewStatesToKeepAlive;
207     Объявляет — TArray<FSceneView*> Views;
208     Перебор — for(const FDisplayClusterRenderFrameTargetView& ViewIt : ViewFamiliesIt.Views)
210       Объявляет — FDisplayClusterViewport* ViewportPtr = static_cast<FDisplayClusterViewport*>(ViewIt.Viewport.Get());
211       Если (!ViewportPtr)
213         Переходит к следующей итерации — continue;
216       Вызывает check(ViewportPtr->GetContexts().IsValidIndex(ViewIt.ContextNum))
220       Объявляет — TSharedPtr<FSceneViewStateReference, ESPMode::ThreadSafe> ReferencedViewState;
221       Объявляет — FSceneView* View = ViewportPtr->ViewportPreview->CalcSceneView(ViewFamily, ViewIt.ContextNum, ReferencedViewState);
224       Если (View && (!ViewIt.IsViewportContextCanBeRendered() || ViewFamily.RenderTarget == nullptr))
226         Вызывает ViewFamily.Views.Remove(View)
228         Операция — delete View
229         Записывает в View значение nullptr
232       Если (View)
234         Вызывает Views.Add(View)
237         Если (ReferencedViewState.IsValid())
239           Вызывает ViewStatesToKeepAlive.Add(ReferencedViewState)
244     Объявляет — const bool bShouldRenderViewport = !ViewFamily.Views.IsEmpty();
245     Если (bShouldRenderViewport)
247       Вызывает ViewportManager->PostConfigureViewFamily(RenderTargetIt, ViewFamiliesIt, ViewFamily, Views)
249       Если (InSceneCanvas)
251         Вызывает GetRendererModule().BeginRenderingViewFamily(InSceneCanvas, &ViewFamily)
253       Иначе
255         Объявляет — const ERHIFeatureLevel::Type FeatureLevel = PreviewWorld ? PreviewWorld->GetFeatureLevel() : GMaxRHIFeatureLevel;
256         Объявляет — FCanvas Canvas((FRenderTarget*)ViewFamily.RenderTarget, nullptr, PreviewWorld, FeatureLevel, FCanvas::CDM_DeferDrawing /*FCanvas::CDM_ImmediateDrawing*/, 1.0f);
257         Вызывает Canvas.Clear(FLinearColor::Black)
259         Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, &ViewFamily)
263       Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterViewportManagerPreview_KeepViewStatesAlive)( [ViewStatesToKeepAlive = MoveTemp(ViewStatesToKeepAlive)](FRHICommandListImmediate& RHICmdList) { })
266       Если (GNumExplicitGPUsForRendering > 1)
268         Объявляет — const FRHIGPUMask SubmitGPUMask = ViewFamily.Views.Num() == 1 ? ViewFamily.Views[0]->GPUMask : FRHIGPUMask::All();
269         Вызывает ENQUEUE_RENDER_COMMAND(UDisplayClusterViewportClient_SubmitCommandList)( [SubmitGPUMask](FRHICommandListImmediate& RHICmdList) { SCOPED_GPU_MASK(RHICmdList, SubmitGPUMask); RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread); })
279     Вызывает PreviewRenderFrame->RenderTargets[0].ViewFamilies[0].Views.Reset()
282     Если (bShouldRenderViewport)
284       Возвращает true
289 Возвращает false
```

<a id="sym-801820"></a>

## FDisplayClusterViewportManagerPreview::RenderViewportPreview::__anoncffc8c610102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Render.cpp, строка 264 · function

```
FDisplayClusterViewportManagerPreview::RenderViewportPreview::__anoncffc8c610102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [ViewStatesToKeepAlive = MoveTemp(ViewStatesToKeepAlive)]
264 Пустое тело функции.
```

<a id="sym-801821"></a>

## FDisplayClusterViewportManagerPreview::RenderViewportPreview::__anoncffc8c610202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportManagerPreview_Render.cpp, строка 271 · function

```
FDisplayClusterViewportManagerPreview::RenderViewportPreview::__anoncffc8c610202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [SubmitGPUMask]
272 Вызывает SCOPED_GPU_MASK(RHICmdList, SubmitGPUMask)
273 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
```

<a id="sym-801822"></a>

## FDisplayClusterViewportPreview::FDisplayClusterViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 17 · function

```
FDisplayClusterViewportPreview::FDisplayClusterViewportPreview(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & InViewportId)
```

AST · строки 17–23

```
18 Инициализирует — : Configuration(InConfiguration) , ViewportId(InViewportId) , ClusterNodeId(InConfiguration->GetClusterNodeId()) , PreviewMesh(EDisplayClusterDisplayDeviceMeshType::PreviewMesh, InConfiguration) , PreviewEditableMesh(EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh, InConfiguration)
23 Пустое тело функции.
```

<a id="sym-801823"></a>

## FDisplayClusterViewportPreview::~FDisplayClusterViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 25 · function

```
FDisplayClusterViewportPreview::~FDisplayClusterViewportPreview()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Release()
```

<a id="sym-801824"></a>

## FDisplayClusterViewportPreview::GetOwningViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 30 · function

```
TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::GetOwningViewport() const
```

Возвращает результат OwningViewportWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает OwningViewportWeakPtr.Pin()
```

<a id="sym-801825"></a>

## FDisplayClusterViewportPreview::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 35 · function

```
void FDisplayClusterViewportPreview::Initialize(FDisplayClusterViewport & InViewport)
```

AST · строки 35–38

```
37 Записывает в OwningViewportWeakPtr значение InViewport.AsShared()
```

<a id="sym-801826"></a>

## FDisplayClusterViewportPreview::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 40 · function

```
void FDisplayClusterViewportPreview::Release()
```

AST · строки 40–50

```
42 Вызывает PreviewRTT.Reset()
43 Записывает в RuntimeFlags значение EDisplayClusterViewportPreviewFlags::None
46 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> OwningViewport = OwningViewportWeakPtr.Pin();
48 Вызывает PreviewMesh.Release(OwningViewport.Get())
49 Вызывает PreviewEditableMesh.Release(OwningViewport.Get())
```

<a id="sym-801827"></a>

## FDisplayClusterViewportPreview::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 52 · function

```
void FDisplayClusterViewportPreview::Update(TSet<const UMeshComponent * > & MeshComponentsVisited)
```

AST · строки 52–153

```
54 Записывает в RuntimeFlags значение EDisplayClusterViewportPreviewFlags::None
57 Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> NewPreviewRTT = GetOutputPreviewTargetableResources();
58 Если (NewPreviewRTT != PreviewRTT)
60   Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewFlags::HasChangedPreviewRTT)
61   Записывает в PreviewRTT значение NewPreviewRTT
64 Если (PreviewRTT.IsValid() && EnumHasAnyFlags(PreviewRTT->GetResourceState(), EDisplayClusterViewportResourceState::UpdatedOnRenderingThread))
67   Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewFlags::HasValidPreviewRTT)
71 Если (MeshComponentsVisited.Contains(PreviewMesh.GetMeshComponent()) || MeshComponentsVisited.Contains(PreviewEditableMesh.GetMeshComponent()))
73   Завершает вызов без значения
77 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> OwningViewport = OwningViewportWeakPtr.Pin();
79 Объявляет — UDisplayClusterCameraComponent* ViewPointComponent = nullptr;
80 Объявляет — UDisplayClusterDisplayDeviceBaseComponent* DisplayDeviceComponent = nullptr;
82 Если (OwningViewport.IsValid())
84   Записывает в ViewPointComponent значение OwningViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration)
85   Записывает в DisplayDeviceComponent значение OwningViewport->GetDisplayDeviceComponent(Configuration->GetPreviewSettings().DisplayDeviceRootActorType)
89 Объявляет — auto UpdatePreviewMeshAndMaterial = [&]( FDisplayClusterViewportPreviewMesh& PreviewMeshObj, EDisplayClusterViewportPreviewFlags ChangedMaterialFlag, EDisplayClusterDisplayDeviceMeshType InMeshType) { EDisplayClusterDisplayDeviceMeshType MeshType = InMeshType; if (!EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportPreviewFlags::HasValidPreviewRTT)) { // Use mesh without preview. MeshType = EDisplayClusterDisplayDeviceMeshType::DefaultMesh; } PreviewMeshObj.Update(OwningViewport.Get(), DisplayDeviceComponent, ViewPointComponent); // Update Runtime Flags if (PreviewMeshObj.HasAnyFlag(EDisplayClusterViewportPreviewMeshFlags::HasDeletedMaterialInstance | EDisplayClusterViewportPreviewMeshFlags::HasChangedMaterialInstance)) { EnumAddFlags(RuntimeFlags, ChangedMaterialFlag); } // Record that these meshes have been updated so that other viewports don't try to. if (const UMeshComponent* MeshComponent = PreviewMeshObj.GetMeshComponent()) { MeshComponentsVisited.Add(MeshComponent); } // Update the preview mesh and materials in the DisplayDevice component if (DisplayDeviceComponent) { DisplayDeviceComponent->OnUpdateDisplayDeviceMeshAndMaterialInstance( *this, MeshType, PreviewMeshObj.GetCurrentMaterialType(), PreviewMeshObj.GetMeshComponent(), PreviewMeshObj.GetMaterialInstance() ); } // Update the preview mesh and materials in the ViewPointComponent component if (ViewPointComponent) { ViewPointComponent->OnUpdateDisplayDeviceMeshAndMaterialInstance( *this, MeshType, PreviewMeshObj.GetCurrentMaterialType(), PreviewMeshObj.GetMeshComponent(), PreviewMeshObj.GetMaterialInstance() ); } };
142 Вызывает UpdatePreviewMeshAndMaterial( PreviewMesh, // PreviewMeshObj EDisplayClusterViewportPreviewFlags::HasChangedPreviewMeshMaterialInstance, // ChangedMaterialFlag EDisplayClusterDisplayDeviceMeshType::PreviewMesh // MeshType )
148 Вызывает UpdatePreviewMeshAndMaterial( PreviewEditableMesh, // PreviewMeshObj EDisplayClusterViewportPreviewFlags::HasChangedPreviewEditableMeshMaterialInstance, // ChangedMaterialFlag EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh // MeshType )
```

<a id="sym-801828"></a>

## FDisplayClusterViewportPreview::Update::__anona9b935e70102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 93 · function

```
FDisplayClusterViewportPreview::Update::__anona9b935e70102( FDisplayClusterViewportPreviewMesh& PreviewMeshObj, EDisplayClusterViewportPreviewFlags ChangedMaterialFlag, EDisplayClusterDisplayDeviceMeshType InMeshType)
```

Лямбда AST · строки 93–138

```
89 Захват лямбды — [&]
94 Объявляет — EDisplayClusterDisplayDeviceMeshType MeshType = InMeshType;
95 Если (!EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportPreviewFlags::HasValidPreviewRTT))
98   Записывает в MeshType значение EDisplayClusterDisplayDeviceMeshType::DefaultMesh
101 Вызывает PreviewMeshObj.Update(OwningViewport.Get(), DisplayDeviceComponent, ViewPointComponent)
104 Если (PreviewMeshObj.HasAnyFlag(EDisplayClusterViewportPreviewMeshFlags::HasDeletedMaterialInstance | EDisplayClusterViewportPreviewMeshFlags::HasChangedMaterialInstance))
106   Вызывает EnumAddFlags(RuntimeFlags, ChangedMaterialFlag)
110 Если (const UMeshComponent* MeshComponent = PreviewMeshObj.GetMeshComponent())
112   Вызывает MeshComponentsVisited.Add(MeshComponent)
116 Если (DisplayDeviceComponent)
118   Вызывает DisplayDeviceComponent->OnUpdateDisplayDeviceMeshAndMaterialInstance( *this, MeshType, PreviewMeshObj.GetCurrentMaterialType(), PreviewMeshObj.GetMeshComponent(), PreviewMeshObj.GetMaterialInstance() )
128 Если (ViewPointComponent)
130   Вызывает ViewPointComponent->OnUpdateDisplayDeviceMeshAndMaterialInstance( *this, MeshType, PreviewMeshObj.GetCurrentMaterialType(), PreviewMeshObj.GetMeshComponent(), PreviewMeshObj.GetMaterialInstance() )
```

<a id="sym-801829"></a>

## FDisplayClusterViewportPreview::GetOutputPreviewTargetableResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 155 · function

```
TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::GetOutputPreviewTargetableResources() const
```

AST · строки 155–169

```
158 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> OwningViewport = OwningViewportWeakPtr.Pin();
159 Если (OwningViewport.IsValid())
161   Объявляет — const TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>>& PreviewResources = OwningViewport->GetViewportResources(EDisplayClusterViewportResource::OutputPreviewTargetableResources);
162   Если (!PreviewResources.IsEmpty())
164     Возвращает PreviewResources[0]
168 Возвращает nullptr
```

<a id="sym-801830"></a>

## FDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.cpp, строка 171 · function

```
UTextureRenderTarget2D * FDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D() const
```

AST · строки 171–179

```
173 Если (PreviewRTT.IsValid())
175   Возвращает PreviewRTT->GetTextureRenderTarget2D()
178 Возвращает nullptr
```

<a id="sym-801831"></a>

## FDisplayClusterViewportPreview::FDisplayClusterViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 23 · prototype

```
FDisplayClusterViewportPreview::FDisplayClusterViewportPreview(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & ViewportId)
```

[Разбор связанной реализации](symbols-0802.md#sym-801822)

<a id="sym-801832"></a>

## FDisplayClusterViewportPreview::~FDisplayClusterViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 24 · prototype

```
FDisplayClusterViewportPreview::~FDisplayClusterViewportPreview()
```

[Разбор связанной реализации](symbols-0802.md#sym-801823)

<a id="sym-801833"></a>

## FDisplayClusterViewportPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 28 · function

```
TSharedPtr<IDisplayClusterViewportPreview,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает AsShared()
```

<a id="sym-801834"></a>

## FDisplayClusterViewportPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 33 · function

```
TSharedPtr<const IDisplayClusterViewportPreview,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает AsShared()
```

<a id="sym-801835"></a>

## FDisplayClusterViewportPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 38 · function

```
IDisplayClusterViewportConfiguration & FDisplayClusterViewportPreview::GetConfiguration()
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает Configuration.Get()
```

<a id="sym-801836"></a>

## FDisplayClusterViewportPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 43 · function

```
const IDisplayClusterViewportConfiguration & FDisplayClusterViewportPreview::GetConfiguration() const
```

Возвращает результат Configuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–46

```
45 Возвращает Configuration.Get()
```

<a id="sym-801837"></a>

## FDisplayClusterViewportPreview::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 48 · function

```
FString FDisplayClusterViewportPreview::GetId() const
```

AST · строки 48–51

```
50 Возвращает ViewportId
```

<a id="sym-801838"></a>

## FDisplayClusterViewportPreview::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 53 · function

```
FString FDisplayClusterViewportPreview::GetClusterNodeId() const
```

AST · строки 53–56

```
55 Возвращает ClusterNodeId
```

<a id="sym-801839"></a>

## FDisplayClusterViewportPreview::GetOwningViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 58 · prototype

```
TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::GetOwningViewport() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801824)

<a id="sym-801840"></a>

## FDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 60 · prototype

```
UTextureRenderTarget2D * FDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801830)

<a id="sym-801841"></a>

## FDisplayClusterViewportPreview::GetPreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 62 · function

```
UMeshComponent * FDisplayClusterViewportPreview::GetPreviewMeshComponent() const
```

Возвращает результат PreviewMesh.GetMeshComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает PreviewMesh.GetMeshComponent()
```

<a id="sym-801842"></a>

## FDisplayClusterViewportPreview::GetPreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 66 · function

```
UMeshComponent * FDisplayClusterViewportPreview::GetPreviewEditableMeshComponent() const
```

Возвращает результат PreviewEditableMesh.GetMeshComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает PreviewEditableMesh.GetMeshComponent()
```

<a id="sym-801843"></a>

## FDisplayClusterViewportPreview::HasAnyFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 71 · function

```
bool FDisplayClusterViewportPreview::HasAnyFlags(const EDisplayClusterViewportPreviewFlags InPreviewFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами RuntimeFlags, InPreviewFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает EnumHasAnyFlags(RuntimeFlags, InPreviewFlags)
```

<a id="sym-801844"></a>

## FDisplayClusterViewportPreview::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 80 · prototype

```
void FDisplayClusterViewportPreview::Update(TSet<const UMeshComponent * > & MeshComponentsVisited)
```

[Разбор связанной реализации](symbols-0802.md#sym-801827)

Комментарий исходника

```
Update preview resources for this viewport.
```

<a id="sym-801845"></a>

## FDisplayClusterViewportPreview::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 83 · prototype

```
void FDisplayClusterViewportPreview::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801826)

Комментарий исходника

```
Release preview resources and materials for this viewport.
```

<a id="sym-801846"></a>

## FDisplayClusterViewportPreview::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 86 · prototype

```
void FDisplayClusterViewportPreview::Initialize(FDisplayClusterViewport & InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801825)

Комментарий исходника

```
Initialize reference to viewport.
```

<a id="sym-801847"></a>

## FDisplayClusterViewportPreview::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 99 · prototype

```
FSceneView * FDisplayClusterViewportPreview::CalcSceneView(class FSceneViewFamilyContext & InOutViewFamily,uint32 ContextNum,TSharedPtr<FSceneViewStateReference,ESPMode::ThreadSafe> & OutViewState)
```

[Разбор связанной реализации](symbols-0802.md#sym-801883)

Комментарий исходника

```
Creates an FSceneView for the viewport.
This function is based on similar LocalPlayer logic.

@param InOutViewFamily View family used to render this viewport.
@param ContextNum      Rendering context index.
@param OutViewState    Receives the ViewState used by the SceneView.
                       This must be passed to the render thread to ensure it is not destroyed before rendering is complete.

@return A pointer to the created FSceneView, or nullptr if creation fails.
```

<a id="sym-801848"></a>

## FDisplayClusterViewportPreview::CanShowLogMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 103 · function

```
bool FDisplayClusterViewportPreview::CanShowLogMsgOnce(const EDisplayClusterViewportPreviewShowLogMsgOnce & InLogState)
```

AST · строки 103–113

```
105 Если (!EnumHasAnyFlags(ShowLogMsgOnceFlags, InLogState))
107   Вызывает EnumAddFlags(ShowLogMsgOnceFlags, InLogState)
109   Возвращает true
112 Возвращает false
```

<a id="sym-801849"></a>

## FDisplayClusterViewportPreview::ResetShowLogMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 116 · function

```
void FDisplayClusterViewportPreview::ResetShowLogMsgOnce(const EDisplayClusterViewportPreviewShowLogMsgOnce & InLogState)
```

Передаёт управление EnumRemoveFlags с аргументами ShowLogMsgOnceFlags, InLogState. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает EnumRemoveFlags(ShowLogMsgOnceFlags, InLogState)
```

<a id="sym-801850"></a>

## FDisplayClusterViewportPreview::GetOutputPreviewTargetableResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 123 · prototype

```
TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe> FDisplayClusterViewportPreview::GetOutputPreviewTargetableResources() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801829)

Комментарий исходника

```
Return output preview resource.
```

<a id="sym-801851"></a>

## FDisplayClusterViewportPreview::CalculateStereoViewOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 126 · prototype

```
bool FDisplayClusterViewportPreview::CalculateStereoViewOffset(const TSharedRef<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const uint32 InContextNum,FRotator & ViewRotation,FVector & ViewLocation,FVector & StereoViewLocation)
```

[Разбор связанной реализации](symbols-0802.md#sym-801885)

Комментарий исходника

```
Calculating stereoviewer offset for preview.
```

<a id="sym-801852"></a>

## FDisplayClusterViewportPreview::GetStereoProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview.h, строка 134 · prototype

```
FMatrix FDisplayClusterViewportPreview::GetStereoProjectionMatrix(FDisplayClusterViewport & InViewport,const uint32 InContextNum)
```

[Разбор связанной реализации](symbols-0802.md#sym-801884)

Комментарий исходника

```
Get viewport context projection matrix.
```

<a id="sym-801853"></a>

## UE::DisplayCluster::ViewportPreviewMesh::RestoreMeshMaterialsFromArchetype

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 17 · function

```
bool UE::DisplayCluster::ViewportPreviewMesh::RestoreMeshMaterialsFromArchetype(UMeshComponent * InMeshComponent)
```

AST · строки 17–34

```
19 Если (IsValid(InMeshComponent))
21   Если (const UMeshComponent* MeshArchetype = Cast<UMeshComponent>(InMeshComponent->GetArchetype()))
24     Если (UMaterialInterface* OrigMaterial = MeshArchetype->OverrideMaterials.IsValidIndex(0) ? MeshArchetype->OverrideMaterials[0] : nullptr)
26       Вызывает InMeshComponent->SetMaterial(0, OrigMaterial)
28       Возвращает true
33 Возвращает false
```

<a id="sym-801854"></a>

## UE::DisplayCluster::ViewportPreviewMesh::FindPreviewMeshMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 37 · function

```
TObjectPtr<UMaterial> UE::DisplayCluster::ViewportPreviewMesh::FindPreviewMeshMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UDisplayClusterDisplayDeviceBaseComponent * InDisplayDeviceComponent,UDisplayClusterCameraComponent * ViewPointComponent)
```

AST · строки 37–52

```
39 Объявляет — TObjectPtr<UMaterial> OutMaterial = nullptr;
42 Записывает в OutMaterial значение IsValid(ViewPointComponent) ? ViewPointComponent->GetDisplayDeviceMaterial(InMeshType, InMaterialType) : nullptr
45 Если (!OutMaterial)
47   Записывает в OutMaterial значение IsValid(InDisplayDeviceComponent) ? InDisplayDeviceComponent->GetDisplayDeviceMaterial(InMeshType, InMaterialType) : nullptr
51 Возвращает OutMaterial
```

<a id="sym-801855"></a>

## UE::DisplayCluster::ViewportPreviewMesh::UpdateHoldoutForMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 61 · function

```
void UE::DisplayCluster::ViewportPreviewMesh::UpdateHoldoutForMeshComponent(FDisplayClusterViewportConfiguration & Configuration,UMeshComponent * InMeshComponent,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType=EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial)
```

AST · строки 61–95

```
67 Если (!IsValid(InMeshComponent) || !UCompositeCoreSubsystem::IsProjectSettingsValid())
69   Завершает вызов без значения
72 Объявляет — UCompositeCoreSubsystem* CompositeSubsystem = UWorld::GetSubsystem<UCompositeCoreSubsystem>(Configuration.GetCurrentWorld());
73 Если (!IsValid(CompositeSubsystem))
75   Завершает вызов без значения
79 Объявляет — bool bUseHoldout = true;
80 Если (InMeshType == EDisplayClusterDisplayDeviceMeshType::DefaultMesh)
82   Записывает в bUseHoldout значение false
85 Если (bUseHoldout && Configuration.GetRenderFrameSettings().ShouldUseHoldout())
88   Вызывает CompositeSubsystem->RegisterPrimitive(InMeshComponent)
90 Иначе
93   Вызывает CompositeSubsystem->UnregisterPrimitive(InMeshComponent)
```

<a id="sym-801856"></a>

## FDisplayClusterViewportPreviewMesh::GetCurrentMaterialType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 101 · function

```
EDisplayClusterDisplayDeviceMaterialType FDisplayClusterViewportPreviewMesh::GetCurrentMaterialType() const
```

AST · строки 101–106

```
103 Возвращает Configuration->IsTechvisEnabled() ? EDisplayClusterDisplayDeviceMaterialType::PreviewMeshTechvisMaterial : EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial
```

<a id="sym-801857"></a>

## FDisplayClusterViewportPreviewMesh::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 108 · function

```
void FDisplayClusterViewportPreviewMesh::Update(FDisplayClusterViewport * InViewport,UDisplayClusterDisplayDeviceBaseComponent * InDisplayDeviceComponent,UDisplayClusterCameraComponent * ViewPointComponent)
```

AST · строки 108–182

```
110 Объявляет — using namespace UE::DisplayCluster::ViewportPreviewMesh;
113 Записывает в RuntimeFlags значение EDisplayClusterViewportPreviewMeshFlags::None
115 Если (!InViewport || !InViewport->ViewportPreview->HasAnyFlags(EDisplayClusterViewportPreviewFlags::HasValidPreviewRTT) || !ShouldUseMeshComponent(InViewport) || !InDisplayDeviceComponent)
118   Вызывает Release(InViewport)
120   Завершает вызов без значения
124 Записывает в DefaultMaterialPtr значение FindPreviewMeshMaterial(EDisplayClusterDisplayDeviceMeshType::DefaultMesh, GetCurrentMaterialType(), InDisplayDeviceComponent, ViewPointComponent)
127 Объявляет — UMaterial* InMeshMaterial = FindPreviewMeshMaterial(MeshType, GetCurrentMaterialType(), InDisplayDeviceComponent, ViewPointComponent);
128 Если (!InMeshMaterial)
131   Вызывает Release(InViewport)
133   Завершает вызов без значения
137 Объявляет — bool bNewIsRootActorPreviewMesh = false;
138 Объявляет — UMeshComponent* NewMeshComponent = GetOrCreatePreviewMeshComponent(InViewport, bNewIsRootActorPreviewMesh);
139 Если (GetMeshComponent() != NewMeshComponent || bNewIsRootActorPreviewMesh != bIsRootActorMeshComponent)
142   Вызывает Release(InViewport)
144 Иначе
144   Если (CurrentMaterialPtr != InMeshMaterial)
147     Вызывает ReleaseMaterialInstance()
150 Если (NewMeshComponent != GetMeshComponent())
153   Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewMeshFlags::HasChangedMeshComponent)
156   Записывает в bIsRootActorMeshComponent значение bNewIsRootActorPreviewMesh
157   Записывает в MeshComponentPtr значение NewMeshComponent
158   Вызывает MeshComponentBinding.SetSceneComponent(NewMeshComponent)
162 Если (UMeshComponent* MeshComponent = GetMeshComponent())
165   Если (!MaterialInstancePtr.IsValid())
167     Записывает в CurrentMaterialPtr значение InMeshMaterial
169     Записывает в MaterialInstancePtr значение UMaterialInstanceDynamic::Create(InMeshMaterial, MeshComponent)
170     Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewMeshFlags::HasChangedMaterialInstance)
174   Вызывает MeshComponent->SetMaterial(0, MaterialInstancePtr.Get())
177   Вызывает UpdateHoldoutForMeshComponent(*Configuration, MeshComponent, MeshType, GetCurrentMaterialType())
181 Вызывает UpdateOverlayMaterial(InViewport)
```

<a id="sym-801858"></a>

## FDisplayClusterViewportPreviewMesh::SetCustomOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 184 · function

```
void FDisplayClusterViewportPreviewMesh::SetCustomOverlayMaterial(UMeshComponent * InMeshComponent,UMaterialInterface * InOverlayMaterial)
```

AST · строки 184–195

```
186 Если (InMeshComponent)
188   Если (!OrigOverlayMaterialPtr.IsValid())
190     Записывает в OrigOverlayMaterialPtr значение InMeshComponent->GetOverlayMaterial()
193   Вызывает InMeshComponent->SetOverlayMaterial(InOverlayMaterial)
```

<a id="sym-801859"></a>

## FDisplayClusterViewportPreviewMesh::RestoreOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 197 · function

```
void FDisplayClusterViewportPreviewMesh::RestoreOverlayMaterial(UMeshComponent * InMeshComponent)
```

AST · строки 197–217

```
199 Если (InMeshComponent)
201   Если (UMaterialInterface* const OrigOverlayMaterial = OrigOverlayMaterialPtr.Get())
203     Вызывает InMeshComponent->SetOverlayMaterial(OrigOverlayMaterial)
205   Иначе
207     Если (const UMeshComponent* MeshArchetype = Cast<UMeshComponent>(InMeshComponent->GetArchetype()))
210       Если (UMaterialInterface* ArchetypeOverlayMaterial = MeshArchetype->GetOverlayMaterial())
212         Вызывает InMeshComponent->SetOverlayMaterial(ArchetypeOverlayMaterial)
```

<a id="sym-801860"></a>

## FDisplayClusterViewportPreviewMesh::UpdateOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 219 · function

```
void FDisplayClusterViewportPreviewMesh::UpdateOverlayMaterial(FDisplayClusterViewport * InViewport)
```

AST · строки 219–235

```
222 Если (UMeshComponent* MeshComponent = GetMeshComponent())
224   Если (Configuration->GetPreviewSettings().bPreviewEnableOverlayMaterial)
227     Вызывает RestoreOverlayMaterial(MeshComponent)
229   Иначе
232     Вызывает SetCustomOverlayMaterial(MeshComponent, nullptr)
```

<a id="sym-801861"></a>

## FDisplayClusterViewportPreviewMesh::ReleaseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 237 · function

```
void FDisplayClusterViewportPreviewMesh::ReleaseMeshComponent(FDisplayClusterViewport * InViewport)
```

AST · строки 237–285

```
239 Объявляет — using namespace UE::DisplayCluster::ViewportPreviewMesh;
244 Объявляет — UMeshComponent* MeshComponent = GetMeshComponent();
245 Если (MeshComponent == nullptr)
247   Если (USceneComponent* PreviewMeshComp = MeshComponentBinding.GetOrFindSceneComponent())
249     Записывает в MeshComponent значение Cast<UMeshComponent>(PreviewMeshComp)
253 Если (MeshComponent)
255   Вызывает UpdateHoldoutForMeshComponent(*Configuration, MeshComponent, EDisplayClusterDisplayDeviceMeshType::DefaultMesh)
257   Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewMeshFlags::HasDeletedMeshComponent)
259   Объявляет — UMaterial* const DefaultMaterial = DefaultMaterialPtr.Get();
262   Вызывает RestoreOverlayMaterial(MeshComponent)
264   Объявляет — const bool bRestored = RestoreMeshMaterialsFromArchetype(MeshComponent);
265   Если (!bRestored && DefaultMaterial)
267     Вызывает MeshComponent->SetMaterial(0, DefaultMaterial)
270   Если (!bIsRootActorMeshComponent)
273     Вызывает MeshComponent->UnregisterComponent()
274     Вызывает MeshComponent->DestroyComponent()
276   Иначе
279     Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewMeshFlags::HasRestoredDefaultMaterial)
283 Вызывает MeshComponentPtr.Reset()
284 Вызывает MeshComponentBinding.ResetSceneComponent()
```

<a id="sym-801862"></a>

## FDisplayClusterViewportPreviewMesh::ReleaseMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 287 · function

```
void FDisplayClusterViewportPreviewMesh::ReleaseMaterialInstance()
```

AST · строки 287–298

```
290 Если (UMaterialInstanceDynamic* MaterialInstance = MaterialInstancePtr.Get())
292   Вызывает EnumAddFlags(RuntimeFlags, EDisplayClusterViewportPreviewMeshFlags::HasDeletedMaterialInstance)
293   Вызывает MaterialInstance->ClearParameterValues()
296 Вызывает MaterialInstancePtr.Reset()
297 Вызывает CurrentMaterialPtr.Reset()
```

<a id="sym-801863"></a>

## FDisplayClusterViewportPreviewMesh::ShouldUseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 300 · function

```
bool FDisplayClusterViewportPreviewMesh::ShouldUseMeshComponent(FDisplayClusterViewport * InViewport) const
```

AST · строки 300–326

```
302 Если (!InViewport || !InViewport->GetRenderSettings().bEnable)
305   Возвращает false
308 Объявляет — const FDisplayClusterViewport_PreviewSettings PreviewSettings = Configuration->GetRenderFrameSettings().PreviewSettings;
309 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> ProjectionPolicy = InViewport->GetProjectionPolicy();
310 Если (ProjectionPolicy.IsValid())
312   Выбор ветви — switch (MeshType)
314     Ветка EDisplayClusterDisplayDeviceMeshType::PreviewMesh
315       Возвращает ProjectionPolicy->HasPreviewMesh(InViewport) && PreviewSettings.bEnablePreviewMesh
317     Ветка EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh
318       Возвращает ProjectionPolicy->HasPreviewEditableMesh(InViewport) && PreviewSettings.bEnablePreviewEditableMesh
320     Ветка default
321       Выходит из ближайшего цикла или switch — break;
325 Возвращает false
```

<a id="sym-801864"></a>

## FDisplayClusterViewportPreviewMesh::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 328 · function

```
UMeshComponent * FDisplayClusterViewportPreviewMesh::GetOrCreatePreviewMeshComponent(FDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent) const
```

AST · строки 328–353

```
330 Если (!ShouldUseMeshComponent(InViewport))
332   Возвращает nullptr
335 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> ProjectionPolicy = InViewport ? InViewport->GetProjectionPolicy() : nullptr;
336 Если (ProjectionPolicy.IsValid())
338   Выбор ветви — switch (MeshType)
340     Ветка EDisplayClusterDisplayDeviceMeshType::PreviewMesh
341       Возвращает ProjectionPolicy->GetOrCreatePreviewMeshComponent(InViewport, bOutIsRootActorComponent)
343     Ветка EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh
344       Записывает в bOutIsRootActorComponent значение false
345       Возвращает ProjectionPolicy->GetOrCreatePreviewEditableMeshComponent(InViewport)
347     Ветка default
348       Выходит из ближайшего цикла или switch — break;
352 Возвращает nullptr
```

<a id="sym-801865"></a>

## FDisplayClusterViewportPreviewMesh::GetMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 355 · function

```
UMeshComponent * FDisplayClusterViewportPreviewMesh::GetMeshComponent() const
```

Возвращает результат MeshComponentPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает MeshComponentPtr.Get()
```

<a id="sym-801866"></a>

## FDisplayClusterViewportPreviewMesh::GetMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.cpp, строка 360 · function

```
UMaterialInstanceDynamic * FDisplayClusterViewportPreviewMesh::GetMaterialInstance() const
```

Возвращает результат MaterialInstancePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает MaterialInstancePtr.Get()
```

<a id="sym-801867"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 41 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportPreviewMeshFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-801868"></a>

## FDisplayClusterViewportPreviewMesh::FDisplayClusterViewportPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 49 · function

```
FDisplayClusterViewportPreviewMesh::FDisplayClusterViewportPreviewMesh(const EDisplayClusterDisplayDeviceMeshType InMeshType,const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> InConfiguration)
```

AST · строки 49–51

```
50 Инициализирует — : Configuration(InConfiguration), MeshType(InMeshType)
51 Пустое тело функции.
```

<a id="sym-801869"></a>

## FDisplayClusterViewportPreviewMesh::~FDisplayClusterViewportPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 53 · prototype

```
FDisplayClusterViewportPreviewMesh::~FDisplayClusterViewportPreviewMesh()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-801870"></a>

## FDisplayClusterViewportPreviewMesh::GetMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 57 · prototype

```
UMeshComponent * FDisplayClusterViewportPreviewMesh::GetMeshComponent() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801865)

Комментарий исходника

```
Get preview mesh component.
```

<a id="sym-801871"></a>

## FDisplayClusterViewportPreviewMesh::GetMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 60 · prototype

```
UMaterialInstanceDynamic * FDisplayClusterViewportPreviewMesh::GetMaterialInstance() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801866)

Комментарий исходника

```
Get MID used on preview mesh.
```

<a id="sym-801872"></a>

## FDisplayClusterViewportPreviewMesh::GetCurrentMaterialType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 63 · prototype

```
EDisplayClusterDisplayDeviceMaterialType FDisplayClusterViewportPreviewMesh::GetCurrentMaterialType() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801856)

Комментарий исходника

```
Return current material type that used on this mesh.
```

<a id="sym-801873"></a>

## FDisplayClusterViewportPreviewMesh::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 66 · prototype

```
void FDisplayClusterViewportPreviewMesh::Update(FDisplayClusterViewport * InViewport,UDisplayClusterDisplayDeviceBaseComponent * InDisplayDeviceComponent,UDisplayClusterCameraComponent * ViewPointComponent)
```

[Разбор связанной реализации](symbols-0802.md#sym-801857)

Комментарий исходника

```
Update mesh component and materials for viewport.
```

<a id="sym-801874"></a>

## FDisplayClusterViewportPreviewMesh::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 69 · function

```
void FDisplayClusterViewportPreviewMesh::Release(FDisplayClusterViewport * InViewport)
```

AST · строки 69–73

```
71 Вызывает ReleaseMeshComponent(InViewport)
72 Вызывает ReleaseMaterialInstance()
```

<a id="sym-801875"></a>

## FDisplayClusterViewportPreviewMesh::HasAnyFlag

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 76 · function

```
bool FDisplayClusterViewportPreviewMesh::HasAnyFlag(const EDisplayClusterViewportPreviewMeshFlags InMeshFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами RuntimeFlags, InMeshFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает EnumHasAnyFlags(RuntimeFlags, InMeshFlags)
```

<a id="sym-801876"></a>

## FDisplayClusterViewportPreviewMesh::ShouldUseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 83 · prototype

```
bool FDisplayClusterViewportPreviewMesh::ShouldUseMeshComponent(FDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801863)

Комментарий исходника

```
Returns true if this mesh type is supported by the viewport projection policy and DCRA.
```

<a id="sym-801877"></a>

## FDisplayClusterViewportPreviewMesh::ReleaseMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 86 · prototype

```
void FDisplayClusterViewportPreviewMesh::ReleaseMaterialInstance()
```

[Разбор связанной реализации](symbols-0802.md#sym-801862)

Комментарий исходника

```
Release material instance
```

<a id="sym-801878"></a>

## FDisplayClusterViewportPreviewMesh::ReleaseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 89 · prototype

```
void FDisplayClusterViewportPreviewMesh::ReleaseMeshComponent(FDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801861)

Комментарий исходника

```
Release mesh component.
```

<a id="sym-801879"></a>

## FDisplayClusterViewportPreviewMesh::UpdateOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 92 · prototype

```
void FDisplayClusterViewportPreviewMesh::UpdateOverlayMaterial(FDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0802.md#sym-801860)

Комментарий исходника

```
Update overlay materials on mesh.
```

<a id="sym-801880"></a>

## FDisplayClusterViewportPreviewMesh::SetCustomOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 95 · prototype

```
void FDisplayClusterViewportPreviewMesh::SetCustomOverlayMaterial(UMeshComponent * InMeshComponent,UMaterialInterface * InOverlayMaterial)
```

[Разбор связанной реализации](symbols-0802.md#sym-801858)

Комментарий исходника

```
Set custom overlay materials on mesh.
```

<a id="sym-801881"></a>

## FDisplayClusterViewportPreviewMesh::RestoreOverlayMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 98 · prototype

```
void FDisplayClusterViewportPreviewMesh::RestoreOverlayMaterial(UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0802.md#sym-801859)

Комментарий исходника

```
Restore overlay material on mesh.
```

<a id="sym-801882"></a>

## FDisplayClusterViewportPreviewMesh::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreviewMesh.h, строка 101 · prototype

```
UMeshComponent * FDisplayClusterViewportPreviewMesh::GetOrCreatePreviewMeshComponent(FDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801864)

Комментарий исходника

```
Get mesh component.
```

<a id="sym-801883"></a>

## FDisplayClusterViewportPreview::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview_Render.cpp, строка 25 · function

```
FSceneView * FDisplayClusterViewportPreview::CalcSceneView(FSceneViewFamilyContext & InOutViewFamily,uint32 InContextNum,TSharedPtr<FSceneViewStateReference,ESPMode::ThreadSafe> & OutViewState)
```

AST · строки 25–145

```
29 Вызывает OutViewState.Reset()
32 Объявляет — TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> OwningViewport = OwningViewportWeakPtr.Pin();
33 Если (!OwningViewport.IsValid() || !OwningViewport->GetContexts().IsValidIndex(InContextNum))
35   Возвращает nullptr
38 Объявляет — const FDisplayClusterViewport_Context& InViewportContext = OwningViewport->GetContexts()[InContextNum];
40 Объявляет — const float MaxViewDistance = 1000000;
41 Объявляет — const bool bUseSceneColorTexture = false;
42 Объявляет — const float LODDistanceFactor = 1.0f;
44 Объявляет — const AActor* ViewOwner = nullptr;
46 Объявляет — FVector ViewLocation;
47 Объявляет — FVector StereoViewLocation;
48 Объявляет — FRotator ViewRotation;
50 Если (CalculateStereoViewOffset(OwningViewport.ToSharedRef(), InContextNum, ViewRotation, ViewLocation, StereoViewLocation))
52   Объявляет — FMatrix ProjectionMatrix = GetStereoProjectionMatrix(*OwningViewport, InContextNum);
54   Объявляет — FMatrix ViewRotationMatrix = FInverseRotationMatrix(ViewRotation);
55   Записывает в ViewRotationMatrix значение ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
62   Объявляет — FIntRect ViewRect = InViewportContext.RenderTargetRect;
64   Объявляет — FSceneViewInitOptions ViewInitOptions;
66   Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
67   Записывает в ViewInitOptions.ViewFamily значение &InOutViewFamily
70   Записывает в OutViewState значение OwningViewport->GetOrCreateViewState(InContextNum)
71   Записывает в ViewInitOptions.SceneViewStateInterface значение OutViewState.IsValid() ? OutViewState->GetReference() : nullptr
73   Записывает в ViewInitOptions.ViewActor значение ViewOwner
75   Записывает в ViewInitOptions.ViewOrigin значение StereoViewLocation
76   Записывает в ViewInitOptions.ViewLocation значение ViewLocation
77   Записывает в ViewInitOptions.ViewRotation значение ViewRotation
79   Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
80   Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
82   Записывает в ViewInitOptions.OverrideFarClippingPlaneDistance значение MaxViewDistance
83   Записывает в ViewInitOptions.StereoPass значение InViewportContext.StereoscopicPass
84   Записывает в ViewInitOptions.StereoViewIndex значение InViewportContext.StereoViewIndex
86   Записывает в ViewInitOptions.LODDistanceFactor значение FMath::Clamp(LODDistanceFactor, 0.01f, 100.0f)
87   Записывает в ViewInitOptions.WorldToMetersScale значение Configuration->GetWorldToMeters()
88   Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
90   Если (Configuration->GetRenderFrameSettings().IsPostProcessDisabled())
92     Записывает в ViewInitOptions.OverlayColor значение FLinearColor::Black
95   Записывает в ViewInitOptions.bSceneCaptureUsesRayTracing значение false
96   Записывает в ViewInitOptions.bIsPlanarReflection значение false
98   Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
100   Вызывает InOutViewFamily.Views.Add(View)
106   Вызывает View->StartFinalPostprocessSettings(ViewLocation)
107   Вызывает OwningViewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(OwningViewport.Get(), InContextNum, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Start, View->FinalPostProcessSettings)
110   Объявляет — FPostProcessSettings OverridePostProcessingSettings;
111   Объявляет — float OverridePostProcessBlendWeight = 1.0f;
112   Если (OwningViewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(OwningViewport.Get(), InContextNum, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override, OverridePostProcessingSettings, &OverridePostProcessBlendWeight))
114     Вызывает View->OverridePostProcessSettings(OverridePostProcessingSettings, OverridePostProcessBlendWeight)
118   Вызывает OwningViewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(OwningViewport.Get(), InContextNum, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Final, View->FinalPostProcessSettings)
119   Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
122   Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl();
123   Если (ViewportManager && OwningViewport->GetContexts().IsValidIndex(InContextNum))
126     Вызывает ViewportManager->SetCurrentStereoViewIndexForViewPointExtension(OwningViewport->GetContexts()[InContextNum].StereoViewIndex)
130   Цикл — for (int32 ViewExt = 0; ViewExt < InOutViewFamily.ViewExtensions.Num(); ViewExt++)
132     Вызывает InOutViewFamily.ViewExtensions[ViewExt]->SetupView(InOutViewFamily, *View)
135   Если (ViewportManager)
138     Вызывает ViewportManager->SetCurrentStereoViewIndexForViewPointExtension(INDEX_NONE)
141   Возвращает View
144 Возвращает nullptr
```

<a id="sym-801884"></a>

## FDisplayClusterViewportPreview::GetStereoProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview_Render.cpp, строка 147 · function

```
FMatrix FDisplayClusterViewportPreview::GetStereoProjectionMatrix(FDisplayClusterViewport & InViewport,const uint32 InContextNum)
```

AST · строки 147–163

```
149 Вызывает check(IsInGameThread())
151 Объявляет — FMatrix PrjMatrix = FMatrix::Identity;
152 Если (Configuration->IsSceneOpened() && InViewport.GetProjectionMatrix(InContextNum, PrjMatrix) == false)
154   Если (CanShowLogMsgOnce(EDisplayClusterViewportPreviewShowLogMsgOnce::StereoProjectionMatrixIsInvalid))
156     Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Got invalid projection matrix: Viewport %ls, ViewIdx: %d", *InViewport.GetId(), InContextNum)
160 Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportPreviewShowLogMsgOnce::StereoProjectionMatrixIsInvalid)
162 Возвращает PrjMatrix
```

<a id="sym-801885"></a>

## FDisplayClusterViewportPreview::CalculateStereoViewOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Preview/DisplayClusterViewportPreview_Render.cpp, строка 165 · function

```
bool FDisplayClusterViewportPreview::CalculateStereoViewOffset(const TSharedRef<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const uint32 InContextNum,FRotator & ViewRotation,FVector & ViewLocation,FVector & StereoViewLocation)
```

AST · строки 165–200

```
172 Вызывает check(IsInGameThread())
175 Объявляет — FMinimalViewInfo ViewInfo;
176 Если (!InViewport->SetupViewPoint(InContextNum, ViewInfo))
178   Возвращает false
181 Записывает в ViewLocation значение ViewInfo.Location
182 Записывает в ViewRotation значение ViewInfo.Rotation
186 Записывает в StereoViewLocation значение ViewInfo.Location
187 Если (!InViewport->CalculateView(InContextNum, StereoViewLocation, ViewRotation, Configuration->GetWorldToMeters()))
189   Если (CanShowLogMsgOnce(EDisplayClusterViewportPreviewShowLogMsgOnce::CalculateViewIsFailed))
191     Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Couldn't compute preview parameters for Viewport %ls, ViewIdx: %d", *InViewport->GetId(), InContextNum)
194   Возвращает false
197 Вызывает ResetShowLogMsgOnce(EDisplayClusterViewportPreviewShowLogMsgOnce::CalculateViewIsFailed)
199 Возвращает true
```

<a id="sym-801886"></a>

## FDisplayClusterRenderFrameManager::BuildRenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.cpp, строка 16 · function

```
bool FDisplayClusterRenderFrameManager::BuildRenderFrame(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & OutRenderFrame)
```

AST · строки 16–80

```
18 Объявляет — const FDisplayClusterRenderFrameSettings& InRenderFrameSettings = Configuration->GetRenderFrameSettings();
21 Если (!InRenderFrameSettings.IsPreviewRendering())
23   Если (!FindFrameTargetRect(InViewport, InViewports, OutRenderFrame.FrameRect))
25     Возвращает false
34 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> SortedViewports;
35 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> ChildsViewports;
38 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : InViewports)
40   Если (Viewport.IsValid())
42     Если (Viewport->GetRenderSettings().GetParentViewportId().IsEmpty())
44       Вызывает SortedViewports.Add(Viewport)
46     Иначе
48       Вызывает ChildsViewports.Add(Viewport)
53 Вызывает SortedViewports.Append(ChildsViewports)
62 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> ViewportsBeingCaptured = SortedViewports.FilterByPredicate([](const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport) { return Viewport.IsValid() && Viewport->GetRenderSettings().HasAnyMediaStates(EDisplayClusterViewportMediaState::Capture); });
68 Объявляет — const int32 CapturingViewportsAmount = ViewportsBeingCaptured.Num();
69 Если (CapturingViewportsAmount > 0 && CapturingViewportsAmount != SortedViewports.Num())
71   Перебор — for (TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportBeingCaptured : ViewportsBeingCaptured)
73     Вызывает SortedViewports.Remove(ViewportBeingCaptured)
74     Вызывает SortedViewports.Insert(ViewportBeingCaptured, 0)
79 Возвращает BuildSimpleFrame(InViewport, SortedViewports, OutRenderFrame)
```

<a id="sym-801887"></a>

## FDisplayClusterRenderFrameManager::BuildRenderFrame::__anonc9f384940102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.cpp, строка 63 · function

```
FDisplayClusterRenderFrameManager::BuildRenderFrame::__anonc9f384940102(const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает Viewport.IsValid() && Viewport->GetRenderSettings().HasAnyMediaStates(EDisplayClusterViewportMediaState::Capture)
```

<a id="sym-801888"></a>

## FDisplayClusterRenderFrameManager::BuildSimpleFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.cpp, строка 82 · function

```
bool FDisplayClusterRenderFrameManager::BuildSimpleFrame(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & OutRenderFrame)
```

AST · строки 82–133

```
84 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InViewports)
86   Если (ViewportIt.IsValid())
89     Записывает в ViewportIt->GetRenderSettingsImpl().UpscalerSettings.bIsActive значение false
91     Перебор — for (const FDisplayClusterViewport_Context& ContextIt : ViewportIt->GetContexts())
93       Объявляет — FDisplayClusterRenderFrameTargetView FrameView;
95       Записывает в FrameView.ContextNum значение ContextIt.ContextNum
96       Записывает в FrameView.Viewport значение ViewportIt.ToSharedRef()
97       Записывает в FrameView.bDisableRender значение ContextIt.bDisableRender
98       Записывает в FrameView.bFreezeRendering значение ViewportIt->GetRenderSettings().bFreezeRendering
101       Объявляет — FDisplayClusterRenderFrameTargetViewFamily FrameViewFamily;
103       Вызывает FrameViewFamily.Views.Add(FrameView)
104       Записывает в FrameViewFamily.CustomBufferRatio значение ContextIt.CustomBufferRatio
105       Записывает в FrameViewFamily.UpscalerSettings значение ViewportIt->GetRenderSettings().UpscalerSettings
108       Записывает в FrameViewFamily.ViewExtensions значение ViewportIt->GatherActiveExtensions(ContextIt.ContextNum, InViewport)
111       Объявляет — FDisplayClusterRenderFrameTarget FrameRenderTarget;
113       Записывает в FrameRenderTarget.Viewport значение InViewport
116       Записывает в FrameRenderTarget.bShouldUseRenderTarget значение ViewportIt->GetViewportResources(EDisplayClusterViewportResource::RenderTargets).Num() > 0
118       Вызывает FrameRenderTarget.ViewFamilies.Add(FrameViewFamily)
120       Записывает в FrameRenderTarget.RenderTargetSize значение ContextIt.RenderTargetRect.Max
121       Записывает в FrameRenderTarget.CaptureMode значение ViewportIt->GetRenderSettings().CaptureMode
124       Вызывает OutRenderFrame.RenderTargets.Add(FrameRenderTarget)
128     Записывает в ViewportIt->GetRenderSettingsImpl().UpscalerSettings.bIsActive значение true
132 Возвращает true
```

<a id="sym-801889"></a>

## FDisplayClusterRenderFrameManager::FindFrameTargetRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.cpp, строка 135 · function

```
bool FDisplayClusterRenderFrameManager::FindFrameTargetRect(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InOutViewports,FIntRect & OutFrameTargetRect) const
```

AST · строки 135–180

```
138 Объявляет — bool bIsUsed = false;
140 Если (InViewport && Configuration->GetRenderFrameSettings().bShouldUseFullSizeFrameTargetableResource)
143   Записывает в OutFrameTargetRect значение FIntRect(FIntPoint(0, 0), InViewport->GetSizeXY())
144   Записывает в bIsUsed значение true
148 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InOutViewports)
150   Если (ViewportIt.IsValid() && ViewportIt->GetRenderSettings().bEnable && ViewportIt->GetRenderSettings().bVisible)
152     Перебор — for (const auto& ContextIt : ViewportIt->GetContexts())
154       Если (!bIsUsed)
156         Записывает в OutFrameTargetRect значение ContextIt.FrameTargetRect
157         Записывает в bIsUsed значение true
159       Иначе
161         Вызывает OutFrameTargetRect.Include(ContextIt.FrameTargetRect.Min)
162         Вызывает OutFrameTargetRect.Include(ContextIt.FrameTargetRect.Max)
168 Если (OutFrameTargetRect.Width() <= 0 || OutFrameTargetRect.Height() <= 0)
173   Если (Configuration->IsClusterNodeRenderingOffscreen())
175     Записывает в bIsUsed значение true
179 Возвращает bIsUsed
```

<a id="sym-801890"></a>

## FDisplayClusterRenderFrameManager::FDisplayClusterRenderFrameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.h, строка 15 · function

```
FDisplayClusterRenderFrameManager::FDisplayClusterRenderFrameManager(const TSharedRef<const FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 15–17

```
16 Инициализирует — : Configuration(InConfiguration)
17 Пустое тело функции.
```

<a id="sym-801891"></a>

## FDisplayClusterRenderFrameManager::BuildRenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.h, строка 20 · prototype

```
bool FDisplayClusterRenderFrameManager::BuildRenderFrame(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & OutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801886)

<a id="sym-801892"></a>

## FDisplayClusterRenderFrameManager::FindFrameTargetRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.h, строка 23 · prototype

```
bool FDisplayClusterRenderFrameManager::FindFrameTargetRect(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FIntRect & OutFrameTargetRect) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801889)

<a id="sym-801893"></a>

## FDisplayClusterRenderFrameManager::BuildSimpleFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameManager.h, строка 24 · prototype

```
bool FDisplayClusterRenderFrameManager::BuildSimpleFrame(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & OutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801888)

<a id="sym-801894"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewFreezeRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 21 · function

```
bool FDisplayClusterRenderFrameSettings::IsPreviewFreezeRender() const
```

AST · строки 21–24

```
23 Возвращает IsPreviewRendering() && PreviewSettings.bFreezePreviewRender
```

<a id="sym-801895"></a>

## FDisplayClusterRenderFrameSettings::GetPreviewMultiGPURendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 25 · function

```
const FIntPoint * FDisplayClusterRenderFrameSettings::GetPreviewMultiGPURendering() const
```

AST · строки 25–37

```
27 Если (IsPreviewRendering() && PreviewMultiGPURendering.IsSet())
29   Объявляет — const FIntPoint& GPURange = PreviewMultiGPURendering.GetValue();
30   Если (GPURange.X <= GPURange.Y)
32     Возвращает &GPURange
36 Возвращает nullptr
```

<a id="sym-801896"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredRTTSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 39 · function

```
FIntPoint FDisplayClusterRenderFrameSettings::GetDesiredRTTSize(const FIntPoint & InSize) const
```

AST · строки 39–44

```
41 Объявляет — FVector2D NewSize = GetDesiredRTTSize(FVector2D(InSize.X, InSize.Y));
43 Возвращает FIntPoint(NewSize.X, NewSize.Y)
```

<a id="sym-801897"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredFrameMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 46 · function

```
FVector2D FDisplayClusterRenderFrameSettings::GetDesiredFrameMult() const
```

AST · строки 46–51

```
48 Объявляет — const float BaseMult = IsPreviewRendering() ? FMath::Clamp(PreviewSettings.PreviewRenderTargetRatioMult, 0.f, 1.f) : 1.f;
50 Возвращает GetDesiredRTTSize(FVector2D(BaseMult, BaseMult))
```

<a id="sym-801898"></a>

## FDisplayClusterRenderFrameSettings::CanReuseViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 53 · function

```
bool FDisplayClusterRenderFrameSettings::CanReuseViewportWithinClusterNodes() const
```

AST · строки 53–64

```
55 Если (GDisplayClusterPreviewEnableReuseViewportInCluster > 0)
57   Если (IsPreviewRendering())
59     Возвращает true
63 Возвращает false
```

<a id="sym-801899"></a>

## FDisplayClusterRenderFrameSettings::ApplyViewportSizeConstraint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 66 · function

```
FIntPoint FDisplayClusterRenderFrameSettings::ApplyViewportSizeConstraint(const FDisplayClusterViewport & InViewport,const FIntPoint & InSize) const
```

AST · строки 66–112

```
69 Объявляет — FIntPoint OutSize = InSize;
71 Если (InViewport.ShouldApplyMaxTextureConstraints())
74   Объявляет — const int32 MaxTextureArea = FDisplayClusterViewportHelpers::GetMaxTextureArea();
75   Если (MaxTextureArea > 0)
77     Объявляет — const int32 OutArea = OutSize.X * OutSize.Y;
78     Если (OutArea > MaxTextureArea)
81       Объявляет — const double DownsizeMult = FMath::Sqrt(double(MaxTextureArea) / OutArea);
82       Записывает в OutSize значение FDisplayClusterViewportHelpers::ScaleTextureSize(OutSize, DownsizeMult)
87 Объявляет — const int32 MinTextureDimension = FDisplayClusterViewportHelpers::GetMinTextureDimension();
88 Объявляет — int32 MaxTextureDimension = FDisplayClusterViewportHelpers::GetMaxTextureDimension();
91 Если (IsPreviewRendering() && PreviewSettings.PreviewMaxTextureDimension > 0)
93   Объявляет — const int32 MaxPreviewTextureDimension = FMath::Clamp(PreviewSettings.PreviewMaxTextureDimension, MinTextureDimension, MaxTextureDimension);
96   Записывает в MaxTextureDimension значение MaxPreviewTextureDimension
100 Если (MaxTextureDimension < OutSize.GetMax())
103   Объявляет — const double DownsizeMult = double(MaxTextureDimension) / OutSize.GetMax();
104   Записывает в OutSize значение FDisplayClusterViewportHelpers::ScaleTextureSize(OutSize, DownsizeMult)
108 Записывает в OutSize.X значение FMath::Clamp(OutSize.X, MinTextureDimension, MaxTextureDimension)
109 Записывает в OutSize.Y значение FMath::Clamp(OutSize.Y, MinTextureDimension, MaxTextureDimension)
111 Возвращает OutSize
```

<a id="sym-801900"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseLinearGamma

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 114 · function

```
bool FDisplayClusterRenderFrameSettings::ShouldUseLinearGamma() const
```

AST · строки 114–122

```
116 Если (IsPreviewRendering())
118   Возвращает !PreviewSettings.bPreviewEnablePostProcess
121 Возвращает false
```

<a id="sym-801901"></a>

## FDisplayClusterRenderFrameSettings::IsEnabledOpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 124 · function

```
bool FDisplayClusterRenderFrameSettings::IsEnabledOpenColorIO() const
```

AST · строки 124–134

```
126 Если (IsPreviewRendering() && !PreviewSettings.bPreviewEnableOCIO)
129   Возвращает false
133 Возвращает true
```

<a id="sym-801902"></a>

## FDisplayClusterRenderFrameSettings::IsPostProcessDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 136 · function

```
bool FDisplayClusterRenderFrameSettings::IsPostProcessDisabled() const
```

AST · строки 136–144

```
138 Если (IsPreviewRendering())
140   Возвращает !PreviewSettings.bPreviewEnablePostProcess
143 Возвращает false
```

<a id="sym-801903"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseHoldout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 146 · function

```
bool FDisplayClusterRenderFrameSettings::ShouldUseHoldout() const
```

AST · строки 146–154

```
148 Если (IsPreviewRendering())
150   Возвращает PreviewSettings.bPreviewEnableHoldoutComposite
153 Возвращает false
```

<a id="sym-801904"></a>

## FDisplayClusterRenderFrameSettings::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 156 · function

```
bool FDisplayClusterRenderFrameSettings::IsICVFXEnabled() const
```

AST · строки 156–169

```
159 Выбор ветви — switch (RenderMode)
161   Ветка EDisplayClusterRenderFrameMode::MRG_Mono
162   Ветка EDisplayClusterRenderFrameMode::MRG_Stereo
163   Ветка EDisplayClusterRenderFrameMode::MRQ_Mono
164   Ветка EDisplayClusterRenderFrameMode::MRQ_Stereo
165     Возвращает false
168 Возвращает true
```

<a id="sym-801905"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 171 · function

```
bool FDisplayClusterRenderFrameSettings::IsPreviewRendering() const
```

AST · строки 171–180

```
173 Если (RenderMode == EDisplayClusterRenderFrameMode::PreviewInScene || RenderMode == EDisplayClusterRenderFrameMode::PreviewProxyHitInScene)
176   Возвращает PreviewSettings.bPreviewEnable
179 Возвращает false
```

<a id="sym-801906"></a>

## FDisplayClusterRenderFrameSettings::IsClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 183 · function

```
bool FDisplayClusterRenderFrameSettings::IsClusterRendering() const
```

AST · строки 183–198

```
185 Выбор ветви — switch (RenderMode)
187   Ветка EDisplayClusterRenderFrameMode::Mono
188   Ветка EDisplayClusterRenderFrameMode::Stereo
189   Ветка EDisplayClusterRenderFrameMode::SideBySide
190   Ветка EDisplayClusterRenderFrameMode::TopBottom
191     Возвращает true
193   Ветка default
194     Выходит из ближайшего цикла или switch — break;
197 Возвращает false
```

<a id="sym-801907"></a>

## FDisplayClusterRenderFrameSettings::IsTechvisEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 200 · function

```
bool FDisplayClusterRenderFrameSettings::IsTechvisEnabled() const
```

AST · строки 200–205

```
203 Возвращает RenderMode == EDisplayClusterRenderFrameMode::PreviewInScene && PreviewSettings.bEnablePreviewTechvis
```

<a id="sym-801908"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewInGameEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 207 · function

```
bool FDisplayClusterRenderFrameSettings::IsPreviewInGameEnabled() const
```

AST · строки 207–212

```
210 Возвращает RenderMode == EDisplayClusterRenderFrameMode::PreviewInScene && PreviewSettings.bPreviewInGameEnable
```

<a id="sym-801909"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredRTTSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 214 · function

```
FVector2D FDisplayClusterRenderFrameSettings::GetDesiredRTTSize(const FVector2D & InSize) const
```

AST · строки 214–231

```
216 Выбор ветви — switch (RenderMode)
218   Ветка EDisplayClusterRenderFrameMode::SideBySide
219   Ветка EDisplayClusterRenderFrameMode::PIE_SideBySide
220     Возвращает FVector2D(InSize.X * 0.5f, InSize.Y)
222   Ветка EDisplayClusterRenderFrameMode::TopBottom
223   Ветка EDisplayClusterRenderFrameMode::PIE_TopBottom
224     Возвращает FVector2D(InSize.X, InSize.Y * 0.5f)
226   Ветка default
227     Выходит из ближайшего цикла или switch — break;
230 Возвращает InSize
```

<a id="sym-801910"></a>

## FDisplayClusterRenderFrameSettings::GetViewPerViewportAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 233 · function

```
int32 FDisplayClusterRenderFrameSettings::GetViewPerViewportAmount() const
```

AST · строки 233–258

```
235 Выбор ветви — switch (RenderMode)
238   Ветка EDisplayClusterRenderFrameMode::Stereo
239     Возвращает 2
242   Ветка EDisplayClusterRenderFrameMode::SideBySide
243   Ветка EDisplayClusterRenderFrameMode::TopBottom
244   Ветка EDisplayClusterRenderFrameMode::PIE_SideBySide
245   Ветка EDisplayClusterRenderFrameMode::PIE_TopBottom
246     Возвращает 2
249   Ветка EDisplayClusterRenderFrameMode::MRQ_Stereo
250   Ветка EDisplayClusterRenderFrameMode::MRG_Stereo
251     Возвращает 2
253   Ветка default
254     Выходит из ближайшего цикла или switch — break;
257 Возвращает 1
```

<a id="sym-801911"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseStereoRenderingOnMonoscopicDisplay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.cpp, строка 260 · function

```
bool FDisplayClusterRenderFrameSettings::ShouldUseStereoRenderingOnMonoscopicDisplay() const
```

AST · строки 260–275

```
262 Выбор ветви — switch (RenderMode)
264   Ветка EDisplayClusterRenderFrameMode::SideBySide
265   Ветка EDisplayClusterRenderFrameMode::TopBottom
266   Ветка EDisplayClusterRenderFrameMode::PIE_SideBySide
267   Ветка EDisplayClusterRenderFrameMode::PIE_TopBottom
268     Возвращает true
270   Ветка default
271     Выходит из ближайшего цикла или switch — break;
274 Возвращает false
```

<a id="sym-801912"></a>

## FDisplayClusterRenderFrameSettings::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 127 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsICVFXEnabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801904)

Комментарий исходника

```
Returns true if ICVFX rendering can be used.
```

<a id="sym-801913"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 130 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsPreviewRendering() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801905)

Комментарий исходника

```
Current frame is preview.
```

<a id="sym-801914"></a>

## FDisplayClusterRenderFrameSettings::IsClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 133 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsClusterRendering() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801906)

Комментарий исходника

```
Returns true if this DCRA is using cluster rendering.
```

<a id="sym-801915"></a>

## FDisplayClusterRenderFrameSettings::IsTechvisEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 136 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsTechvisEnabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801907)

Комментарий исходника

```
Returns true, if Techvis is used.
```

<a id="sym-801916"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewInGameEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 139 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsPreviewInGameEnabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801908)

Комментарий исходника

```
Returns true if the DCRA preview feature in Standalone/Package builds is used.
```

<a id="sym-801917"></a>

## FDisplayClusterRenderFrameSettings::IsPreviewFreezeRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 142 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsPreviewFreezeRender() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801894)

Комментарий исходника

```
returns true if the preview rendering has been updated.If this function returns false, the DCRA preview image should be frozen.
```

<a id="sym-801918"></a>

## FDisplayClusterRenderFrameSettings::GetPreviewMultiGPURendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 147 · prototype

```
const FIntPoint * FDisplayClusterRenderFrameSettings::GetPreviewMultiGPURendering() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801895)

Комментарий исходника

```
[Experimental] Get the GPU range used for rendering preview.
returns nullptr if this rendering function is disabled on mGPU
```

<a id="sym-801919"></a>

## FDisplayClusterRenderFrameSettings::IsEnabledOpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 150 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsEnabledOpenColorIO() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801901)

Комментарий исходника

```
True if OCIO is enabled for nDisplay.
```

<a id="sym-801920"></a>

## FDisplayClusterRenderFrameSettings::IsPostProcessDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 153 · prototype

```
bool FDisplayClusterRenderFrameSettings::IsPostProcessDisabled() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801902)

Комментарий исходника

```
PostProcess should be disabled for the current frame.
```

<a id="sym-801921"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseLinearGamma

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 156 · prototype

```
bool FDisplayClusterRenderFrameSettings::ShouldUseLinearGamma() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801900)

Комментарий исходника

```
Should use linear gamma.
```

<a id="sym-801922"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseHoldout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 159 · prototype

```
bool FDisplayClusterRenderFrameSettings::ShouldUseHoldout() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801903)

Комментарий исходника

```
Should use Holdout.
```

<a id="sym-801923"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseStereoRenderingOnMonoscopicDisplay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 162 · prototype

```
bool FDisplayClusterRenderFrameSettings::ShouldUseStereoRenderingOnMonoscopicDisplay() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801911)

Комментарий исходника

```
Is stereo rendering on monoscopic display (sbs, tb) .
```

<a id="sym-801924"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredFrameMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 165 · prototype

```
FVector2D FDisplayClusterRenderFrameSettings::GetDesiredFrameMult() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801897)

Комментарий исходника

```
Getting the desired frame size multipliers.
```

<a id="sym-801925"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredRTTSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 168 · prototype

```
FVector2D FDisplayClusterRenderFrameSettings::GetDesiredRTTSize(const FVector2D & InSize) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801909)

Комментарий исходника

```
Obtain the desired RTT size (for sbs and tb this is half the size in one of the dimensions).
```

<a id="sym-801926"></a>

## FDisplayClusterRenderFrameSettings::GetDesiredRTTSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 169 · prototype

```
FIntPoint FDisplayClusterRenderFrameSettings::GetDesiredRTTSize(const FIntPoint & InSize) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801896)

<a id="sym-801927"></a>

## FDisplayClusterRenderFrameSettings::ApplyViewportSizeConstraint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 179 · prototype

```
FIntPoint FDisplayClusterRenderFrameSettings::ApplyViewportSizeConstraint(const class FDisplayClusterViewport & InViewport,const FIntPoint & InSize) const
```

[Разбор связанной реализации](symbols-0802.md#sym-801899)

Комментарий исходника

```
Limit viewport size within:
1. MaxArea - for main viewports only, controlled by ShouldApplyMaxTextureConstraints().
2. Maximum texture size based on hardware limitations	* The output size will have the same aspect ratio as the input size.

@param InViewport - the nDisplay viewport for which the size is used.
@param InSize     - The base size of the viewport.
```

<a id="sym-801928"></a>

## FDisplayClusterRenderFrameSettings::ShouldUseCrossGPUTransfers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 182 · function

```
bool FDisplayClusterRenderFrameSettings::ShouldUseCrossGPUTransfers() const
```

AST · строки 182–185

```
184 Возвращает bUseDisplayClusterRenderDevice || GetPreviewMultiGPURendering() != nullptr
```

<a id="sym-801929"></a>

## FDisplayClusterRenderFrameSettings::CanReuseViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 188 · prototype

```
bool FDisplayClusterRenderFrameSettings::CanReuseViewportWithinClusterNodes() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801898)

Комментарий исходника

```
Ability to reuse the viewport across all nodes in the cluster (DCRA Preview).
```

<a id="sym-801930"></a>

## FDisplayClusterRenderFrameSettings::GetViewPerViewportAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 191 · prototype

```
int32 FDisplayClusterRenderFrameSettings::GetViewPerViewportAmount() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801910)

Комментарий исходника

```
Return number of views per viewport.
```

<a id="sym-801931"></a>

## FDisplayClusterRenderFrameSettings::GetFrameNumber

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderFrame/DisplayClusterRenderFrameSettings.h, строка 194 · function

```
uint32 FDisplayClusterRenderFrameSettings::GetFrameNumber() const
```

AST · строки 194–202

```
196 Если (FrameNumberOverride.IsSet())
198   Возвращает *FrameNumberOverride
201 Возвращает GFrameNumber
```

<a id="sym-801932"></a>

## UE::DisplayCluster::RenderTargetManager::ImplGetCustomFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 33 · function

```
EDisplayClusterViewportResourceSettingsFlags UE::DisplayCluster::RenderTargetManager::ImplGetCustomFlags(EDisplayClusterViewportCaptureMode CaptureMode)
```

AST · строки 33–48

```
35 Выбор ветви — switch (CaptureMode)
37   Ветка EDisplayClusterViewportCaptureMode::Chromakey
38   Ветка EDisplayClusterViewportCaptureMode::Lightcard
41     Возвращает EDisplayClusterViewportResourceSettingsFlags::LinearColorSpace
43   Ветка default
44     Выходит из ближайшего цикла или switch — break;
47 Возвращает EDisplayClusterViewportResourceSettingsFlags::None
```

<a id="sym-801933"></a>

## UE::DisplayCluster::RenderTargetManager::ImplGetCustomFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 51 · function

```
EPixelFormat UE::DisplayCluster::RenderTargetManager::ImplGetCustomFormat(EDisplayClusterViewportCaptureMode CaptureMode)
```

AST · строки 51–96

```
53 Объявляет — EPixelFormat OutPixelFormat = EPixelFormat::PF_Unknown;
56 Выбор ветви — switch (CaptureMode)
58   Ветка EDisplayClusterViewportCaptureMode::Chromakey
59   Ветка EDisplayClusterViewportCaptureMode::Lightcard
61     Записывает в OutPixelFormat значение EPixelFormat::PF_FloatRGBA
62     Выходит из ближайшего цикла или switch — break;
64   Ветка EDisplayClusterViewportCaptureMode::MoviePipeline
66     Записывает в OutPixelFormat значение EPixelFormat::PF_FloatRGBA
67     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Выбор ветви — switch (GDisplayClusterSceneColorFormat)
72       Ветка 1
73         Записывает в OutPixelFormat значение EPixelFormat::PF_FloatRGBA
74         Выходит из ближайшего цикла или switch — break;
75       Ветка 2
76         Записывает в OutPixelFormat значение EPixelFormat::PF_A32B32G32R32F
77         Выходит из ближайшего цикла или switch — break;
79       Ветка default
81         Выходит из ближайшего цикла или switch — break;
83     Выходит из ближайшего цикла или switch — break;
86 Если (OutPixelFormat != EPixelFormat::PF_Unknown)
89   Если (!GPixelFormats[OutPixelFormat].Supported)
91     Записывает в OutPixelFormat значение PF_FloatRGBA
95 Возвращает OutPixelFormat
```

<a id="sym-801934"></a>

## UE::DisplayCluster::RenderTargetManager::ImplViewportTextureResourceLogging

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 98 · function

```
void UE::DisplayCluster::RenderTargetManager::ImplViewportTextureResourceLogging(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const uint32 ContextNum,const FString & ResourceId,const TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe> & InTextureResource)
```

AST · строки 98–105

```
100 Если (InViewport.IsValid() && InTextureResource != nullptr && EnumHasAnyFlags(InTextureResource->GetResourceState(), EDisplayClusterViewportResourceState::Initialized) == false)
103   Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Created new %ls resource (%dx%d) for viewport '%ls':%d", *ResourceId, InTextureResource->GetResourceSettings().GetSizeXY().X, InTextureResource->GetResourceSettings().GetSizeXY().Y, *InViewport->GetId(), ContextNum)
```

<a id="sym-801935"></a>

## FDisplayClusterRenderTargetManager::FDisplayClusterRenderTargetManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 114 · function

```
FDisplayClusterRenderTargetManager::FDisplayClusterRenderTargetManager(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 114–118

```
115 Инициализирует — : Configuration(InConfiguration)
117 Записывает в ResourcesPool значение MakeUnique<FDisplayClusterRenderTargetResourcesPool>()
```

<a id="sym-801936"></a>

## FDisplayClusterRenderTargetManager::~FDisplayClusterRenderTargetManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 120 · function

```
FDisplayClusterRenderTargetManager::~FDisplayClusterRenderTargetManager()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Release()
```

<a id="sym-801937"></a>

## FDisplayClusterRenderTargetManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 125 · function

```
void FDisplayClusterRenderTargetManager::Release()
```

Передаёт управление ResourcesPool->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает ResourcesPool->Release()
```

<a id="sym-801938"></a>

## FDisplayClusterRenderTargetManager::AllocateRenderFrameResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 130 · function

```
bool FDisplayClusterRenderTargetManager::AllocateRenderFrameResources(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & InOutRenderFrame)
```

AST · строки 130–251

```
132 Объявляет — bool bResult = true;
134 Если (ResourcesPool->BeginReallocateResources(InViewport, Configuration->GetRenderFrameSettings()))
137   Перебор — for (FDisplayClusterRenderFrameTarget& FrameRenderTargetIt : InOutRenderFrame.RenderTargets)
139     Если (FrameRenderTargetIt.bShouldUseRenderTarget)
141       Объявляет — const EDisplayClusterViewportResourceSettingsFlags CustomFlags = ImplGetCustomFlags(FrameRenderTargetIt.CaptureMode);
142       Объявляет — const EPixelFormat CustomFormat = ImplGetCustomFormat(FrameRenderTargetIt.CaptureMode);
145       Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> NewResource = ResourcesPool->AllocateResource(EmptyString, FrameRenderTargetIt.RenderTargetSize, CustomFormat, EDisplayClusterViewportResourceSettingsFlags::RenderTarget | CustomFlags);
146       Если (NewResource.IsValid())
149         Записывает в FrameRenderTargetIt.RenderTargetResource значение NewResource
152         Перебор — for (FDisplayClusterRenderFrameTargetViewFamily& ViewFamily : FrameRenderTargetIt.ViewFamilies)
154           Перебор — for (FDisplayClusterRenderFrameTargetView& ViewIt : ViewFamily.Views)
156             Если (FDisplayClusterViewport* ViewportPtr = static_cast<FDisplayClusterViewport*>(ViewIt.Viewport.Get()))
159               Вызывает check(ViewportPtr->GetViewportResources(EDisplayClusterViewportResource::RenderTargets).IsValidIndex(ViewIt.ContextNum))
161               Записывает в ViewportPtr->GetViewportResourcesImpl(EDisplayClusterViewportResource::RenderTargets)[ViewIt.ContextNum] значение NewResource
163               Если (EnumHasAnyFlags(NewResource->GetResourceState(), EDisplayClusterViewportResourceState::Initialized) == false)
166                 Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Created new ViewportRenderTarget resource %08llX (%dx%d) for viewport '%ls'", NewResource.Get(), NewResource->GetResourceSettings().GetSizeX(), NewResource->GetResourceSettings().GetSizeY(), *ViewportPtr->GetId())
176   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InViewports)
178     Если (ViewportIt.IsValid())
180       Объявляет — const EDisplayClusterViewportCaptureMode CaptureMode = ViewportIt->GetRenderSettings().CaptureMode;
182       Объявляет — const EDisplayClusterViewportResourceSettingsFlags CustomFlags = ImplGetCustomFlags(CaptureMode);
183       Объявляет — const EPixelFormat CustomFormat = ImplGetCustomFormat(CaptureMode);
186       Перебор — for (const FDisplayClusterViewport_Context& ContextIt : ViewportIt->GetContexts())
188         Объявляет — const FIntPoint& ContextSize = ContextIt.ContextSize;
189         Объявляет — const uint32& ContextNum = ContextIt.ContextNum;
192         Если (ViewportIt->GetViewportResources(EDisplayClusterViewportResource::OutputPreviewTargetableResources).IsValidIndex(ContextNum))
194           Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ReallocResource = ViewportIt->GetViewportResourcesImpl(EDisplayClusterViewportResource::OutputPreviewTargetableResources)[ContextNum];
195           Если (!ReallocResource.IsValid() || !EnumHasAnyFlags(ReallocResource->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate))
197             Записывает в ReallocResource значение ResourcesPool->AllocateResource(ViewportIt->GetId(), ContextSize, CustomFormat, EDisplayClusterViewportResourceSettingsFlags::PreviewTargetableTexture | CustomFlags)
198             Вызывает ImplViewportTextureResourceLogging(ViewportIt, ContextNum, TEXT("InputShader"), ViewportIt->GetViewportResources(EDisplayClusterViewportResource::OutputPreviewTargetableResources)[ContextNum])
202         Если (ViewportIt->GetViewportResources(EDisplayClusterViewportResource::InputShaderResources).IsValidIndex(ContextNum))
204           Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ReallocResource = ViewportIt->GetViewportResourcesImpl(EDisplayClusterViewportResource::InputShaderResources)[ContextNum];
205           Если (!ReallocResource.IsValid() || !EnumHasAnyFlags(ReallocResource->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate))
207             Записывает в ReallocResource значение ResourcesPool->AllocateResource(EmptyString, ContextSize, CustomFormat, EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture // 'InputShader' resource can be used as RTT. | EDisplayClusterViewportResourceSettingsFlags::ResolveTargetableTexture | CustomFlags)
210             Вызывает ImplViewportTextureResourceLogging(ViewportIt, ContextNum, TEXT("InputShader"), ViewportIt->GetViewportResources(EDisplayClusterViewportResource::InputShaderResources)[ContextNum])
215         Если (ViewportIt->GetViewportResources(EDisplayClusterViewportResource::AdditionalTargetableResources).IsValidIndex(ContextNum))
217           Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ReallocResource = ViewportIt->GetViewportResourcesImpl(EDisplayClusterViewportResource::AdditionalTargetableResources)[ContextNum];
218           Если (!ReallocResource.IsValid() || !EnumHasAnyFlags(ReallocResource->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate))
220             Записывает в ReallocResource значение ResourcesPool->AllocateResource(EmptyString, ContextSize, CustomFormat, EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture | CustomFlags)
221             Вызывает ImplViewportTextureResourceLogging(ViewportIt, ContextNum, TEXT("AdditionalRTT"), ViewportIt->GetViewportResources(EDisplayClusterViewportResource::AdditionalTargetableResources)[ContextNum])
225         Если (ViewportIt->GetViewportResources(EDisplayClusterViewportResource::MipsShaderResources).IsValidIndex(ContextNum))
227           Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ReallocResource = ViewportIt->GetViewportResourcesImpl(EDisplayClusterViewportResource::MipsShaderResources)[ContextNum];
228           Если (!ReallocResource.IsValid() || !EnumHasAnyFlags(ReallocResource->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate))
230             Записывает в ReallocResource значение ResourcesPool->AllocateResource(EmptyString, ContextSize, CustomFormat, EDisplayClusterViewportResourceSettingsFlags::ResolveTargetableTexture | CustomFlags, ContextIt.NumMips)
231             Вызывает ImplViewportTextureResourceLogging(ViewportIt, ContextNum, TEXT("Mips"), ViewportIt->GetViewportResources(EDisplayClusterViewportResource::MipsShaderResources)[ContextNum])
239   Объявляет — FIntPoint ViewportSize = InViewport ? InViewport->GetSizeXY() : FIntPoint(0, 0);
241   Если (!AllocateFrameTargets(ViewportSize, InOutRenderFrame))
243     Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "DisplayClusterRenderTargetManager: Can't allocate frame targets.")
244     Записывает в bResult значение false
247   Вызывает ResourcesPool->EndReallocateResources()
250 Возвращает bResult
```

<a id="sym-801939"></a>

## FDisplayClusterRenderTargetManager::AllocateFrameTargets

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.cpp, строка 253 · function

```
bool FDisplayClusterRenderTargetManager::AllocateFrameTargets(const FIntPoint & InViewportSize,FDisplayClusterRenderFrame & InOutRenderFrame)
```

AST · строки 253–341

```
257 Если (!Configuration->GetRenderFrameSettings().bShouldUseOutputFrameTargetableResources)
260   Возвращает true
263 Объявляет — const uint32 FrameTargetsAmount = Configuration->GetRenderFrameSettings().GetViewPerViewportAmount();
264 Объявляет — const FIntPoint DesiredRTTSize = Configuration->GetRenderFrameSettings().GetDesiredRTTSize(InViewportSize);
265 Объявляет — FIntPoint TargetLocation(ForceInitToZero);
268 Объявляет — const FIntPoint TargetOffset( DesiredRTTSize.X < InViewportSize.X ? DesiredRTTSize.X : 0, DesiredRTTSize.Y < InViewportSize.Y ? DesiredRTTSize.Y : 0 );
274 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>> NewFrameTargetResources;
275 Объявляет — TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>> NewAdditionalFrameTargetableResources;
277 Цикл — for (uint32 FrameTargetsIt = 0; FrameTargetsIt < FrameTargetsAmount; FrameTargetsIt++)
279   Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> NewResource = ResourcesPool->AllocateResource(EmptyString, InOutRenderFrame.FrameRect.Size(), PF_Unknown, EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture);
280   Если (NewResource.IsValid())
282     Если (EnumHasAnyFlags(NewResource->GetResourceState(), EDisplayClusterViewportResourceState::Initialized) == false)
285       Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Created new RenderFrame resource (%dx%d)", NewResource->GetResourceSettings().GetSizeX(), NewResource->GetResourceSettings().GetSizeY())
289     Вызывает NewResource->SetBackbufferFrameOffset(InOutRenderFrame.FrameRect.Min + TargetLocation)
290     Обновляет TargetLocation операцией += с TargetOffset
291     Вызывает NewFrameTargetResources.Add(NewResource)
294   Если (Configuration->GetRenderFrameSettings().bShouldUseAdditionalFrameTargetableResource)
296     Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> NewAdditionalResource = ResourcesPool->AllocateResource(EmptyString, InOutRenderFrame.FrameRect.Size(), PF_Unknown, EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture);
297     Если (NewAdditionalResource.IsValid())
299       Если (EnumHasAnyFlags(NewAdditionalResource->GetResourceState(), EDisplayClusterViewportResourceState::Initialized) == false)
302         Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Created new RenderFrame2 resource (%dx%d)", NewAdditionalResource->GetResourceSettings().GetSizeX(), NewAdditionalResource->GetResourceSettings().GetSizeY())
305       Вызывает NewAdditionalFrameTargetableResources.Add(NewAdditionalResource)
311 Перебор — for (FDisplayClusterRenderFrameTarget& RenderTargetIt : InOutRenderFrame.RenderTargets)
313   Перебор — for (FDisplayClusterRenderFrameTargetViewFamily& ViewFamilieIt : RenderTargetIt.ViewFamilies)
315     Перебор — for (FDisplayClusterRenderFrameTargetView& ViewIt : ViewFamilieIt.Views)
317       Объявляет — FDisplayClusterViewport* ViewportPtr = static_cast<FDisplayClusterViewport*>(ViewIt.Viewport.Get());
318       Если (ViewportPtr && ViewportPtr->GetRenderSettings().bVisible)
320         Записывает в ViewportPtr->GetViewportResourcesImpl(EDisplayClusterViewportResource::OutputFrameTargetableResources) значение NewFrameTargetResources
321         Записывает в ViewportPtr->GetViewportResourcesImpl(EDisplayClusterViewportResource::AdditionalFrameTargetableResources) значение NewAdditionalFrameTargetableResources
324         Если (ViewportPtr->GetContexts().IsValidIndex(ViewIt.ContextNum))
326           Объявляет — TArray<FDisplayClusterViewport_Context> ViewportContexts = ViewportPtr->GetContexts();
328           Объявляет — FDisplayClusterViewport_Context& Context = ViewportContexts[ViewIt.ContextNum];
329           Обновляет Context.FrameTargetRect.Min операцией -= с InOutRenderFrame.FrameRect.Min
330           Обновляет Context.FrameTargetRect.Max операцией -= с InOutRenderFrame.FrameRect.Min
333           Вызывает ViewportPtr->SetContexts(ViewportContexts)
340 Возвращает true
```

<a id="sym-801940"></a>

## FDisplayClusterRenderTargetManager::FDisplayClusterRenderTargetManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.h, строка 16 · prototype

```
FDisplayClusterRenderTargetManager::FDisplayClusterRenderTargetManager(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

[Разбор связанной реализации](symbols-0802.md#sym-801935)

<a id="sym-801941"></a>

## FDisplayClusterRenderTargetManager::~FDisplayClusterRenderTargetManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.h, строка 17 · prototype

```
FDisplayClusterRenderTargetManager::~FDisplayClusterRenderTargetManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801936)

<a id="sym-801942"></a>

## FDisplayClusterRenderTargetManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.h, строка 19 · prototype

```
void FDisplayClusterRenderTargetManager::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801937)

<a id="sym-801943"></a>

## FDisplayClusterRenderTargetManager::AllocateRenderFrameResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.h, строка 22 · prototype

```
bool FDisplayClusterRenderTargetManager::AllocateRenderFrameResources(FViewport * InViewport,const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,FDisplayClusterRenderFrame & InOutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801938)

<a id="sym-801944"></a>

## FDisplayClusterRenderTargetManager::AllocateFrameTargets

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetManager.h, строка 25 · prototype

```
bool FDisplayClusterRenderTargetManager::AllocateFrameTargets(const FIntPoint & InViewportSize,FDisplayClusterRenderFrame & InOutRenderFrame)
```

[Разбор связанной реализации](symbols-0802.md#sym-801939)

<a id="sym-801945"></a>

## FDisplayClusterViewportTextureResource::FDisplayClusterViewportTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.cpp, строка 12 · function

```
FDisplayClusterViewportTextureResource::FDisplayClusterViewportTextureResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

AST · строки 12–17

```
13 Инициализирует — : FDisplayClusterViewportResource(InResourceSettings)
15 Записывает в bSRGB значение EnumHasAnyFlags(GetResourceSettings().GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB)
16 Записывает в bGreyScaleFormat значение false
```

<a id="sym-801946"></a>

## FDisplayClusterViewportTextureResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.cpp, строка 19 · function

```
void FDisplayClusterViewportTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 19–34

```
21 Объявляет — FTextureRHIRef NewTextureRHI;
23 Если (GetResourceSettings().GetNumMips() > 1)
25   Объявляет — FTextureRHIRef DummyTextureRHI;
26   Вызывает ImplInitDynamicRHI_RenderTargetResource2D(RHICmdList, NewTextureRHI, DummyTextureRHI)
28 Иначе
30   Вызывает ImplInitDynamicRHI_TextureResource2D(RHICmdList, NewTextureRHI)
33 Записывает в TextureRHI значение (FTextureRHIRef&)NewTextureRHI
```

<a id="sym-801947"></a>

## FDisplayClusterViewportRenderTargetResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.cpp, строка 39 · function

```
void FDisplayClusterViewportRenderTargetResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 39–55

```
42 Объявляет — FTextureRHIRef NewTextureRHI;
43 Вызывает ImplInitDynamicRHI_RenderTargetResource2D(RHICmdList, RenderTargetTextureRHI, NewTextureRHI)
44 Записывает в TextureRHI значение (FTextureRHIRef&)NewTextureRHI
47 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp );
54 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-801948"></a>

## FDisplayClusterViewportTextureResource::FDisplayClusterViewportTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 19 · prototype

```
FDisplayClusterViewportTextureResource::FDisplayClusterViewportTextureResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

[Разбор связанной реализации](symbols-0802.md#sym-801945)

<a id="sym-801949"></a>

## FDisplayClusterViewportTextureResource::~FDisplayClusterViewportTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 21 · function

```
FDisplayClusterViewportTextureResource::~FDisplayClusterViewportTextureResource()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-801950"></a>

## FDisplayClusterViewportTextureResource::GetViewportResourceRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 26 · function

```
FRHITexture * FDisplayClusterViewportTextureResource::GetViewportResourceRHI_RenderThread() const
```

AST · строки 26–31

```
28 Вызывает check(IsInRenderingThread())
30 Возвращает TextureRHI.IsValid() ? TextureRHI->GetTexture2D() : nullptr
```

<a id="sym-801951"></a>

## FDisplayClusterViewportTextureResource::GetBackbufferFrameOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 33 · function

```
FIntPoint FDisplayClusterViewportTextureResource::GetBackbufferFrameOffset() const
```

AST · строки 33–36

```
35 Возвращает BackbufferFrameOffset
```

<a id="sym-801952"></a>

## FDisplayClusterViewportTextureResource::SetBackbufferFrameOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 38 · function

```
void FDisplayClusterViewportTextureResource::SetBackbufferFrameOffset(const FIntPoint & InBackbufferFrameOffset)
```

Выполняет присваивание BackbufferFrameOffset из InBackbufferFrameOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в BackbufferFrameOffset значение InBackbufferFrameOffset
```

<a id="sym-801953"></a>

## FDisplayClusterViewportTextureResource::InitializeViewportResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 43 · function

```
void FDisplayClusterViewportTextureResource::InitializeViewportResource_RenderThread(FRHICommandListBase & RHICmdList)
```

Передаёт управление InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает InitResource(RHICmdList)
```

<a id="sym-801954"></a>

## FDisplayClusterViewportTextureResource::ReleaseViewportResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 49 · function

```
void FDisplayClusterViewportTextureResource::ReleaseViewportResource_RenderThread(FRHICommandListBase & RHICmdList)
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
52 Вызывает ReleaseResource()
```

<a id="sym-801955"></a>

## FDisplayClusterViewportTextureResource::GetSizeX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 57 · function

```
uint32 FDisplayClusterViewportTextureResource::GetSizeX() const
```

AST · строки 57–60

```
59 Возвращает GetResourceSettings().GetSizeXY().X
```

<a id="sym-801956"></a>

## FDisplayClusterViewportTextureResource::GetSizeY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 62 · function

```
uint32 FDisplayClusterViewportTextureResource::GetSizeY() const
```

AST · строки 62–65

```
64 Возвращает GetResourceSettings().GetSizeXY().Y
```

<a id="sym-801957"></a>

## FDisplayClusterViewportTextureResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 67 · prototype

```
void FDisplayClusterViewportTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0802.md#sym-801946)

<a id="sym-801958"></a>

## FDisplayClusterViewportTextureResource::GetFriendlyName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 69 · function

```
FString FDisplayClusterViewportTextureResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "DisplayClusterViewportTextureResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TEXT("DisplayClusterViewportTextureResource")
```

<a id="sym-801959"></a>

## FDisplayClusterViewportRenderTargetResource::FDisplayClusterViewportRenderTargetResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 88 · function

```
FDisplayClusterViewportRenderTargetResource::FDisplayClusterViewportRenderTargetResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

AST · строки 88–90

```
89 Инициализирует — : FDisplayClusterViewportTextureResource(InResourceSettings)
90 Пустое тело функции.
```

<a id="sym-801960"></a>

## FDisplayClusterViewportRenderTargetResource::~FDisplayClusterViewportRenderTargetResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 92 · function

```
FDisplayClusterViewportRenderTargetResource::~FDisplayClusterViewportRenderTargetResource()
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-801961"></a>

## FDisplayClusterViewportRenderTargetResource::GetViewportResourceRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 97 · function

```
FRenderTarget * FDisplayClusterViewportRenderTargetResource::GetViewportResourceRenderTarget()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 97–100

```
99 Возвращает this
```

<a id="sym-801962"></a>

## FDisplayClusterViewportRenderTargetResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 104 · prototype

```
void FDisplayClusterViewportRenderTargetResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0802.md#sym-801947)

Комментарий исходника

```
~ Begin FRenderTarget
```

<a id="sym-801963"></a>

## FDisplayClusterViewportRenderTargetResource::GetSizeXY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 106 · function

```
FIntPoint FDisplayClusterViewportRenderTargetResource::GetSizeXY() const
```

AST · строки 106–109

```
108 Возвращает GetResourceSettings().GetSizeXY()
```

<a id="sym-801964"></a>

## FDisplayClusterViewportRenderTargetResource::GetDisplayGamma

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 111 · function

```
float FDisplayClusterViewportRenderTargetResource::GetDisplayGamma() const
```

AST · строки 111–114

```
113 Возвращает GetResourceSettings().GetDisplayGamma()
```

<a id="sym-801965"></a>

## FDisplayClusterViewportRenderTargetResource::GetFriendlyName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResource.h, строка 116 · function

```
FString FDisplayClusterViewportRenderTargetResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "DisplayClusterViewportRenderTargetResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TEXT("DisplayClusterViewportRenderTargetResource")
```

<a id="sym-801966"></a>

## FDisplayClusterRenderTargetResourcesPool::~FDisplayClusterRenderTargetResourcesPool

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 19 · function

```
FDisplayClusterRenderTargetResourcesPool::~FDisplayClusterRenderTargetResourcesPool()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Release()
```

<a id="sym-801967"></a>

## FDisplayClusterRenderTargetResourcesPool::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 24 · function

```
void FDisplayClusterRenderTargetResourcesPool::Release()
```

Передаёт управление ImplUpdateResources с аргументами ViewportResources, EResourceUpdateMode::Release. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ImplUpdateResources(ViewportResources, EResourceUpdateMode::Release)
```

<a id="sym-801968"></a>

## FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 30 · function

```
void FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources(TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & InOutViewportResources,const EResourceUpdateMode InUpdateMode)
```

AST · строки 30–80

```
32 Если (InOutViewportResources.IsEmpty())
34   Завершает вызов без значения
38 Перебор — for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt : InOutViewportResources)
40   Если (ResourceIt.IsValid())
42     Выбор ветви — switch (InUpdateMode)
44       Ветка EResourceUpdateMode::Release
45         Вызывает ResourceIt->ReleaseViewportResource()
46         Выходит из ближайшего цикла или switch — break;
48       Ветка default
49       Ветка EResourceUpdateMode::Initialize
50         Вызывает ResourceIt->InitializeViewportResource()
51         Выходит из ближайшего цикла или switch — break;
57 Вызывает ENQUEUE_RENDER_COMMAND(DisplayCluster_UpdateViewportResources) ([ViewportResources = InOutViewportResources, InUpdateMode](FRHICommandListImmediate& RHICmdList) { for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt : ViewportResources) { if (ResourceIt.IsValid()) { switch (InUpdateMode) { case EResourceUpdateMode::Release: ResourceIt->ReleaseViewportResource_RenderThread(RHICmdList); break; default: case EResourceUpdateMode::Initialize: ResourceIt->InitializeViewportResource_RenderThread(RHICmdList); break; } } } })
79 Вызывает InOutViewportResources.Empty()
```

<a id="sym-801969"></a>

## FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources::__anon3221ac460102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 59 · function

```
FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources::__anon3221ac460102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 59–77

```
58 Захват лямбды — [ViewportResources = InOutViewportResources, InUpdateMode]
60 Перебор — for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt : ViewportResources)
62   Если (ResourceIt.IsValid())
64     Выбор ветви — switch (InUpdateMode)
66       Ветка EResourceUpdateMode::Release
67         Вызывает ResourceIt->ReleaseViewportResource_RenderThread(RHICmdList)
68         Выходит из ближайшего цикла или switch — break;
70       Ветка default
71       Ветка EResourceUpdateMode::Initialize
72         Вызывает ResourceIt->InitializeViewportResource_RenderThread(RHICmdList)
73         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801970"></a>

## FDisplayClusterRenderTargetResourcesPool::BeginReallocateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 82 · function

```
bool FDisplayClusterRenderTargetResourcesPool::BeginReallocateResources(FViewport * InViewport,const FDisplayClusterRenderFrameSettings & InRenderFrameSettings)
```

AST · строки 82–107

```
84 Вызывает check(ResourceSettings == nullptr)
87 Записывает в ResourceSettings значение new FDisplayClusterViewportResourceSettings(InRenderFrameSettings, InViewport)
91 Перебор — for (TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ViewportResourceIt : ViewportResources)
93   Если (ViewportResourceIt.IsValid() && EnumHasAnyFlags(ViewportResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate) == false)
95     Если (const bool bIsCurrentClusterNodeResource = ViewportResourceIt->GetResourceSettings().IsClusterNodeNameEqual(*ResourceSettings))
97       Вызывает EnumAddFlags(ViewportResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::Unused)
99     Иначе
101       Вызывает EnumAddFlags(ViewportResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate)
106 Возвращает true
```

<a id="sym-801971"></a>

## FDisplayClusterRenderTargetResourcesPool::EndReallocateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 109 · function

```
void FDisplayClusterRenderTargetResourcesPool::EndReallocateResources()
```

AST · строки 109–159

```
112 Если (ResourceSettings != nullptr)
115   Объявляет — TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>> UnusedResources;
118   Объявляет — TArray<TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>> NewResources;
120   Перебор — for (TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt : ViewportResources)
122     Если (ResourceIt.IsValid())
124       Если (EnumHasAnyFlags(ResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::Unused))
127         Вызывает UnusedResources.Add(ResourceIt)
129       Иначе
129         Если (!EnumHasAnyFlags(ResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::Initialized))
132           Вызывает NewResources.Add(ResourceIt)
136       Вызывает EnumRemoveFlags(ResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::DisableReallocate)
141   Перебор — for (const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt : UnusedResources)
143     Объявляет — int ResourceIndex = INDEX_NONE;
144     Цикл с условием — while (ViewportResources.Find(ResourceIt, ResourceIndex))
146       Вызывает ViewportResources.RemoveAt(ResourceIndex)
151   Вызывает ImplUpdateResources(NewResources, EResourceUpdateMode::Initialize)
154   Вызывает ImplUpdateResources(UnusedResources, EResourceUpdateMode::Release)
157 Операция — delete ResourceSettings
158 Записывает в ResourceSettings значение nullptr
```

<a id="sym-801972"></a>

## FDisplayClusterRenderTargetResourcesPool::AllocateResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 161 · function

```
TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe> FDisplayClusterRenderTargetResourcesPool::AllocateResource(const FString InViewportId,const FIntPoint & InSize,EPixelFormat CustomPixelFormat,const EDisplayClusterViewportResourceSettingsFlags InResourceFlags,int32 InNumMips)
```

AST · строки 161–222

```
163 Вызывает check(ResourceSettings != nullptr)
165 Объявляет — FDisplayClusterViewportResourceSettings InSettings(*ResourceSettings, InViewportId, InSize, CustomPixelFormat, InResourceFlags, InNumMips);
167 Если (!FDisplayClusterViewportHelpers::IsValidTextureSize(InSettings.GetSizeXY()))
169   Возвращает nullptr
173 Объявляет — auto ExistAndUnusedResourceIndex = ViewportResources.IndexOfByPredicate([InSettings](const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt) { if (ResourceIt.IsValid() && EnumHasAnyFlags(ResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::Unused) == true) { return ResourceIt->GetResourceSettings().IsResourceSettingsEqual(InSettings); } return false; });
183 Если (ExistAndUnusedResourceIndex != INDEX_NONE)
186   Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> ExistResource = ViewportResources[ExistAndUnusedResourceIndex];
188   Если (ExistResource.IsValid())
191     Вызывает EnumRemoveFlags(ExistResource->GetResourceState(), EDisplayClusterViewportResourceState::Unused)
193     Возвращает ExistResource
198 Объявляет — TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe> NewResource;
200 Если (EnumHasAnyFlags(InSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::RenderTarget))
203   Записывает в NewResource значение MakeShared<FDisplayClusterViewportRenderTargetResource>(InSettings)
205 Иначе
205   Если (EnumHasAnyFlags(InSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::PreviewTargetableTexture))
208     Записывает в NewResource значение MakeShared<FDisplayClusterViewportPreviewResource>(InSettings)
210   Иначе
210     Если (EnumHasAnyFlags(InSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture | EDisplayClusterViewportResourceSettingsFlags::ResolveTargetableTexture))
213       Записывает в NewResource значение MakeShared<FDisplayClusterViewportTextureResource>(InSettings)
216 Если (NewResource.IsValid())
218   Вызывает ViewportResources.Add(NewResource)
221 Возвращает NewResource
```

<a id="sym-801973"></a>

## FDisplayClusterRenderTargetResourcesPool::AllocateResource::__anon3221ac460202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.cpp, строка 174 · function

```
FDisplayClusterRenderTargetResourcesPool::AllocateResource::__anon3221ac460202(const TSharedPtr<FDisplayClusterViewportResource, ESPMode::ThreadSafe>& ResourceIt)
```

Лямбда AST · строки 174–181

```
173 Захват лямбды — [InSettings]
175 Если (ResourceIt.IsValid() && EnumHasAnyFlags(ResourceIt->GetResourceState(), EDisplayClusterViewportResourceState::Unused) == true)
177   Возвращает ResourceIt->GetResourceSettings().IsResourceSettingsEqual(InSettings)
180 Возвращает false
```

<a id="sym-801974"></a>

## FDisplayClusterRenderTargetResourcesPool::~FDisplayClusterRenderTargetResourcesPool

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 14 · prototype

```
FDisplayClusterRenderTargetResourcesPool::~FDisplayClusterRenderTargetResourcesPool()
```

[Разбор связанной реализации](symbols-0802.md#sym-801966)

<a id="sym-801975"></a>

## FDisplayClusterRenderTargetResourcesPool::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 16 · prototype

```
void FDisplayClusterRenderTargetResourcesPool::Release()
```

[Разбор связанной реализации](symbols-0802.md#sym-801967)

<a id="sym-801976"></a>

## FDisplayClusterRenderTargetResourcesPool::BeginReallocateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 26 · prototype

```
bool FDisplayClusterRenderTargetResourcesPool::BeginReallocateResources(class FViewport * InViewport,const struct FDisplayClusterRenderFrameSettings & InRenderFrameSettings)
```

[Разбор связанной реализации](symbols-0802.md#sym-801970)

Комментарий исходника

```
Begin reallocate resources for the specified cluster node.

@param InRenderFrameSettings - default resource settings
@param InViewport - the window that uses these resources

@return true, if success
```

<a id="sym-801977"></a>

## FDisplayClusterRenderTargetResourcesPool::AllocateResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 38 · prototype

```
TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe> FDisplayClusterRenderTargetResourcesPool::AllocateResource(const FString InViewportId,const FIntPoint & InSize,EPixelFormat CustomPixelFormat,const EDisplayClusterViewportResourceSettingsFlags InResourceFlags,int32 NumMips=1)
```

[Разбор связанной реализации](symbols-0802.md#sym-801972)

Комментарий исходника

```
Allocate a new resource or reuse exists

@param InViewportId      - This resource belongs to this viewport only. Empty string if not used
@param InSize            - resource dimensions
@param CustomPixelFormat - resource pixel format
@param InResourceFlags   - These flags define the behavior of the resource.
@param NumMips           - number of mips in the texture

@return ref to the resource instance
```

<a id="sym-801978"></a>

## FDisplayClusterRenderTargetResourcesPool::EndReallocateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 41 · prototype

```
void FDisplayClusterRenderTargetResourcesPool::EndReallocateResources()
```

[Разбор связанной реализации](symbols-0802.md#sym-801971)

Комментарий исходника

```
End reallocate resources for the specified cluster node.
```

<a id="sym-801979"></a>

## FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/RenderTarget/DisplayClusterRenderTargetResourcesPool.h, строка 58 · prototype

```
void FDisplayClusterRenderTargetResourcesPool::ImplUpdateResources(TArray<TSharedPtr<FDisplayClusterViewportResource,ESPMode::ThreadSafe>> & InOutViewportResources,const EResourceUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-0802.md#sym-801968)

Комментарий исходника

```
Update resources from array

@param InOutViewportResources - resources to update
@param InUpdateMode           - initialize or release
```

<a id="sym-801980"></a>

## FDisplayClusterViewportPreviewResource::FDisplayClusterViewportPreviewResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.cpp, строка 17 · function

```
FDisplayClusterViewportPreviewResource::FDisplayClusterViewportPreviewResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

AST · строки 17–19

```
18 Инициализирует — : FDisplayClusterViewportResource(InResourceSettings)
19 Пустое тело функции.
```

<a id="sym-801981"></a>

## FDisplayClusterViewportPreviewResource::~FDisplayClusterViewportPreviewResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.cpp, строка 21 · function

```
FDisplayClusterViewportPreviewResource::~FDisplayClusterViewportPreviewResource()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-801982"></a>

## FDisplayClusterViewportPreviewResource::InitializeViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.cpp, строка 24 · function

```
void FDisplayClusterViewportPreviewResource::InitializeViewportResource()
```

AST · строки 24–46

```
26 Вызывает check(IsInGameThread())
28 Если (EnumHasAnyFlags(GetResourceState(), EDisplayClusterViewportResourceState::Initialized))
31   Завершает вызов без значения
34 Записывает в RenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage())
35 Если (RenderTargetTexture)
37   Вызывает RenderTargetTexture->AddToRoot()
39   Записывает в RenderTargetTexture->ClearColor значение FLinearColor::Black
40   Записывает в RenderTargetTexture->TargetGamma значение ResourceSettings.GetDisplayGamma()
41   Записывает в RenderTargetTexture->SRGB значение EnumHasAnyFlags(ResourceSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB)
42   Вызывает RenderTargetTexture->InitCustomFormat(ResourceSettings.GetSizeX(), ResourceSettings.GetSizeY(), ResourceSettings.GetFormat(), false)
44   Вызывает EnumAddFlags(GetResourceState(), EDisplayClusterViewportResourceState::Initialized)
```

<a id="sym-801983"></a>

## FDisplayClusterViewportPreviewResource::ReleaseViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.cpp, строка 48 · function

```
void FDisplayClusterViewportPreviewResource::ReleaseViewportResource()
```

AST · строки 48–59

```
50 Вызывает check(IsInGameThread())
52 Если (RenderTargetTexture)
54   Вызывает RenderTargetTexture->RemoveFromRoot()
55   Записывает в RenderTargetTexture значение nullptr
58 Вызывает EnumRemoveFlags(GetResourceState(), EDisplayClusterViewportResourceState::Initialized)
```

<a id="sym-801984"></a>

## FDisplayClusterViewportPreviewResource::GetViewportResourceRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.cpp, строка 61 · function

```
FRHITexture * FDisplayClusterViewportPreviewResource::GetViewportResourceRHI_RenderThread() const
```

AST · строки 61–74

```
63 Вызывает check(IsInRenderingThread())
65 Если (RenderTargetTexture)
67   Если (FTextureRenderTargetResource* RenderTargetResource = RenderTargetTexture->GetRenderTargetResource())
69     Возвращает RenderTargetResource->TextureRHI
73 Возвращает nullptr
```

<a id="sym-801985"></a>

## FDisplayClusterViewportPreviewResource::FDisplayClusterViewportPreviewResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 18 · prototype

```
FDisplayClusterViewportPreviewResource::FDisplayClusterViewportPreviewResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

[Разбор связанной реализации](symbols-0802.md#sym-801980)

<a id="sym-801986"></a>

## FDisplayClusterViewportPreviewResource::~FDisplayClusterViewportPreviewResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 19 · prototype

```
FDisplayClusterViewportPreviewResource::~FDisplayClusterViewportPreviewResource()
```

[Разбор связанной реализации](symbols-0802.md#sym-801981)

<a id="sym-801987"></a>

## FDisplayClusterViewportPreviewResource::InitializeViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 23 · prototype

```
void FDisplayClusterViewportPreviewResource::InitializeViewportResource()
```

[Разбор связанной реализации](symbols-0802.md#sym-801982)

Комментарий исходника

```
~ Begin FDisplayClusterViewportResource
```

<a id="sym-801988"></a>

## FDisplayClusterViewportPreviewResource::ReleaseViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 24 · prototype

```
void FDisplayClusterViewportPreviewResource::ReleaseViewportResource()
```

[Разбор связанной реализации](symbols-0802.md#sym-801983)

<a id="sym-801989"></a>

## FDisplayClusterViewportPreviewResource::GetTextureRenderTarget2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 26 · function

```
UTextureRenderTarget2D * FDisplayClusterViewportPreviewResource::GetTextureRenderTarget2D() const
```

AST · строки 26–29

```
28 Возвращает RenderTargetTexture
```

<a id="sym-801990"></a>

## FDisplayClusterViewportPreviewResource::GetViewportResourceRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportPreviewResource.h, строка 31 · prototype

```
FRHITexture * FDisplayClusterViewportPreviewResource::GetViewportResourceRHI_RenderThread() const
```

[Разбор связанной реализации](symbols-0802.md#sym-801984)

<a id="sym-801991"></a>

## FDisplayClusterViewportResource::~FDisplayClusterViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.cpp, строка 12 · function

```
FDisplayClusterViewportResource::~FDisplayClusterViewportResource()
```

AST · строки 12–16

```
15 Вызывает check(!EnumHasAnyFlags(ResourceState, EDisplayClusterViewportResourceState::Initialized))
```

<a id="sym-801992"></a>

## FDisplayClusterViewportResource::ImplInitDynamicRHI_RenderTargetResource2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.cpp, строка 18 · function

```
void FDisplayClusterViewportResource::ImplInitDynamicRHI_RenderTargetResource2D(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutRenderTargetTextureRHI,FTextureRHIRef & OutTextureRHI)
```

AST · строки 18–47

```
21 Объявляет — ETextureCreateFlags CreateFlags = TexCreate_MultiGPUGraphIgnore;
24 Если (EnumHasAnyFlags(ResourceSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB))
26   Обновляет CreateFlags операцией |= с TexCreate_SRGB
29 Объявляет — uint32 NumMips = 1;
30 Если (ResourceSettings.GetNumMips() > 1)
33   Обновляет CreateFlags операцией |= с TexCreate_UAV
34   Записывает в NumMips значение ResourceSettings.GetNumMips()
37 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DisplayClusterViewportRenderTargetResource")) .SetExtent(ResourceSettings.GetSizeXY().X, ResourceSettings.GetSizeXY().Y) .SetFormat(ResourceSettings.GetFormat()) .SetNumMips(NumMips) .SetFlags(CreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding::Black);
46 Записывает в OutRenderTargetTextureRHI значение OutTextureRHI = RHICmdList.CreateTexture(Desc)
```

<a id="sym-801993"></a>

## FDisplayClusterViewportResource::ImplInitDynamicRHI_TextureResource2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.cpp, строка 49 · function

```
void FDisplayClusterViewportResource::ImplInitDynamicRHI_TextureResource2D(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

AST · строки 49–76

```
51 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DisplayClusterViewportTextureResource"), ResourceSettings.GetSizeXY().X, ResourceSettings.GetSizeXY().Y, ResourceSettings.GetFormat()) .SetClearValue(FClearValueBinding::Black) .SetFlags(ETextureCreateFlags::ShaderResource) // -- we will be manually copying this cross GPU, tell render graph not to .AddFlags(ETextureCreateFlags::MultiGPUGraphIgnore) .SetInitialState(ERHIAccess::SRVMask);
60 Если (EnumHasAnyFlags(ResourceSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB))
62   Вызывает Desc.AddFlags(ETextureCreateFlags::SRGB)
66 Если (EnumHasAnyFlags(ResourceSettings.GetResourceFlags(), EDisplayClusterViewportResourceSettingsFlags::RenderTargetableTexture))
68   Вызывает Desc.AddFlags(ETextureCreateFlags::RenderTargetable)
70 Иначе
72   Вызывает Desc.AddFlags(ETextureCreateFlags::ResolveTargetable)
75 Записывает в OutTextureRHI значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-801994"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportResourceState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-801995"></a>

## FDisplayClusterViewportResource::FDisplayClusterViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 44 · function

```
FDisplayClusterViewportResource::FDisplayClusterViewportResource(const FDisplayClusterViewportResourceSettings & InResourceSettings)
```

AST · строки 44–46

```
45 Инициализирует — : ResourceSettings(InResourceSettings)
46 Пустое тело функции.
```

<a id="sym-801996"></a>

## FDisplayClusterViewportResource::~FDisplayClusterViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 48 · prototype

```
FDisplayClusterViewportResource::~FDisplayClusterViewportResource()
```

[Разбор связанной реализации](symbols-0802.md#sym-801991)

<a id="sym-801997"></a>

## FDisplayClusterViewportResource::GetResourceState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 52 · function

```
EDisplayClusterViewportResourceState & FDisplayClusterViewportResource::GetResourceState()
```

Границы Ctags · строки 52–55

```
54 Возвращает ResourceState
```

<a id="sym-801998"></a>

## FDisplayClusterViewportResource::GetResourceState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 58 · function

```
const EDisplayClusterViewportResourceState & FDisplayClusterViewportResource::GetResourceState() const
```

Границы Ctags · строки 58–61

```
60 Возвращает ResourceState
```

<a id="sym-801999"></a>

## FDisplayClusterViewportResource::GetResourceSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 64 · function

```
const FDisplayClusterViewportResourceSettings & FDisplayClusterViewportResource::GetResourceSettings() const
```

Границы Ctags · строки 64–67

```
66 Возвращает ResourceSettings
```

<a id="sym-802000"></a>

## FDisplayClusterViewportResource::SetExternalViewportResourceRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 71 · function

```
void FDisplayClusterViewportResource::SetExternalViewportResourceRHI(FTextureRHIRef & InExternalViewportResourceRHI)
```

AST · строки 71–72

```
72 Пустое тело функции.
```


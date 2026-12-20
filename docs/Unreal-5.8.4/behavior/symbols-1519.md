# Записи 1518001–1519000

[По модулям](README.md) · [Предыдущий том](symbols-1518.md) · [Следующий том](symbols-1520.md)

<a id="sym-1518001"></a>

## FValidationRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 669 · function

```
void FValidationRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

Передаёт управление RHI->RHIBeginRenderQuery_TopOfPipe с аргументами RHICmdList, RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает RHI->RHIBeginRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1518002"></a>

## FValidationRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 674 · function

```
void FValidationRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

Передаёт управление RHI->RHIEndRenderQuery_TopOfPipe с аргументами RHICmdList, RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает RHI->RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1518003"></a>

## FValidationRHI::RHIGetViewportNextPresentGPUIndex

Source/Runtime/RHI/Public/RHIValidation.h, строка 680 · function

```
uint32 FValidationRHI::RHIGetViewportNextPresentGPUIndex(FRHIViewport * Viewport)
```

Возвращает результат RHI->RHIGetViewportNextPresentGPUIndex с аргументами Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает RHI->RHIGetViewportNextPresentGPUIndex(Viewport)
```

<a id="sym-1518004"></a>

## FValidationRHI::RHIGetViewportBackBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 687 · function

```
FTextureRHIRef FValidationRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

AST · строки 687–697

```
689 Объявляет — FTextureRHIRef Texture = RHI->RHIGetViewportBackBuffer(Viewport);
690 Если (!Texture->GetTrackerResource()->IsBarrierTrackingInitialized())
693   Объявляет — ERHIAccess ResourceState = ERHIAccess::Present;
694   Вызывает Texture->InitBarrierTracking(Texture->GetNumMips(), Texture->GetSizeXYZ().Z, Texture->GetFormat(), Texture->GetFlags(), ResourceState, TEXT("ViewportTexture"))
696 Возвращает Texture
```

<a id="sym-1518005"></a>

## FValidationRHI::RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/RHIValidation.h, строка 699 · function

```
uint32 FValidationRHI::RHIGetHTilePlatformConfig(uint32 DepthWidth,uint32 DepthHeight) const
```

Возвращает результат RHI->RHIGetHTilePlatformConfig с аргументами DepthWidth, DepthHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает RHI->RHIGetHTilePlatformConfig(DepthWidth, DepthHeight)
```

<a id="sym-1518006"></a>

## FValidationRHI::RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/RHIValidation.h, строка 704 · function

```
uint32 FValidationRHI::RHIGetHTilePlatformConfig(const FRHITextureDesc & DepthDesc) const
```

Возвращает результат RHI->RHIGetHTilePlatformConfig с аргументами DepthDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает RHI->RHIGetHTilePlatformConfig(DepthDesc)
```

<a id="sym-1518007"></a>

## FValidationRHI::RHIAliasTextureResources

Source/Runtime/RHI/Public/RHIValidation.h, строка 709 · function

```
void FValidationRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SourceTexture)
```

AST · строки 709–716

```
712 Вызывает check(DestTexture && SourceTexture)
714 Вызывает check(SourceTexture->GetNativeResource() != nullptr)
715 Вызывает RHI->RHIAliasTextureResources(DestTexture, SourceTexture)
```

<a id="sym-1518008"></a>

## FValidationRHI::RHICreateAliasedTexture

Source/Runtime/RHI/Public/RHIValidation.h, строка 718 · function

```
FTextureRHIRef FValidationRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

AST · строки 718–722

```
720 Вызывает check(SourceTexture)
721 Возвращает RHI->RHICreateAliasedTexture(SourceTexture)
```

<a id="sym-1518009"></a>

## FValidationRHI::RHIGetDisplaysInformation

Source/Runtime/RHI/Public/RHIValidation.h, строка 724 · function

```
void FValidationRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

Передаёт управление RHI->RHIGetDisplaysInformation с аргументами OutDisplayInformation. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает RHI->RHIGetDisplaysInformation(OutDisplayInformation)
```

<a id="sym-1518010"></a>

## FValidationRHI::RHIAcquireThreadOwnership

Source/Runtime/RHI/Public/RHIValidation.h, строка 729 · function

```
void FValidationRHI::RHIAcquireThreadOwnership()
```

Передаёт управление RHI->RHIAcquireThreadOwnership без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 729–732

```
731 Вызывает RHI->RHIAcquireThreadOwnership()
```

<a id="sym-1518011"></a>

## FValidationRHI::RHIReleaseThreadOwnership

Source/Runtime/RHI/Public/RHIValidation.h, строка 734 · function

```
void FValidationRHI::RHIReleaseThreadOwnership()
```

Передаёт управление RHI->RHIReleaseThreadOwnership без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает RHI->RHIReleaseThreadOwnership()
```

<a id="sym-1518012"></a>

## FValidationRHI::RHICreateViewport

Source/Runtime/RHI/Public/RHIValidation.h, строка 739 · function

```
FViewportRHIRef FValidationRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 739–743

```
741 Вызывает check(PixelFormat != PF_Unknown)
742 Возвращает RHI->RHICreateViewport(WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1518013"></a>

## FValidationRHI::RHIResizeViewport

Source/Runtime/RHI/Public/RHIValidation.h, строка 745 · function

```
void FValidationRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 745–749

```
747 Вызывает check(PixelFormat != PF_Unknown)
748 Вызывает RHI->RHIResizeViewport(Viewport, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1518014"></a>

## FValidationRHI::RHIEndDrawingViewport

Source/Runtime/RHI/Public/RHIValidation.h, строка 751 · function

```
void FValidationRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

Передаёт управление RHI->RHIEndDrawingViewport с аргументами RHICmdList, Viewport, PresentArgs. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает RHI->RHIEndDrawingViewport(RHICmdList, Viewport, PresentArgs)
```

<a id="sym-1518015"></a>

## FValidationRHI::RHIHandleDisplayChange

Source/Runtime/RHI/Public/RHIValidation.h, строка 756 · function

```
void FValidationRHI::RHIHandleDisplayChange()
```

Передаёт управление RHI->RHIHandleDisplayChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает RHI->RHIHandleDisplayChange()
```

<a id="sym-1518016"></a>

## FValidationRHI::RHITick

Source/Runtime/RHI/Public/RHIValidation.h, строка 763 · function

```
void FValidationRHI::RHITick(float DeltaTime)
```

Передаёт управление RHI->RHITick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 763–766

```
765 Вызывает RHI->RHITick(DeltaTime)
```

<a id="sym-1518017"></a>

## FValidationRHI::RHIBlockUntilGPUIdle

Source/Runtime/RHI/Public/RHIValidation.h, строка 770 · function

```
void FValidationRHI::RHIBlockUntilGPUIdle()
```

Передаёт управление RHI->RHIBlockUntilGPUIdle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 770–773

```
772 Вызывает RHI->RHIBlockUntilGPUIdle()
```

<a id="sym-1518018"></a>

## FValidationRHI::RHIBeginSuspendRendering

Source/Runtime/RHI/Public/RHIValidation.h, строка 776 · function

```
void FValidationRHI::RHIBeginSuspendRendering()
```

Передаёт управление RHI->RHIBeginSuspendRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает RHI->RHIBeginSuspendRendering()
```

<a id="sym-1518019"></a>

## FValidationRHI::RHISuspendRendering

Source/Runtime/RHI/Public/RHIValidation.h, строка 783 · function

```
void FValidationRHI::RHISuspendRendering()
```

Передаёт управление RHI->RHISuspendRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 783–786

```
785 Вызывает RHI->RHISuspendRendering()
```

<a id="sym-1518020"></a>

## FValidationRHI::RHIResumeRendering

Source/Runtime/RHI/Public/RHIValidation.h, строка 789 · function

```
void FValidationRHI::RHIResumeRendering()
```

Передаёт управление RHI->RHIResumeRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает RHI->RHIResumeRendering()
```

<a id="sym-1518021"></a>

## FValidationRHI::RHIIsRenderingSuspended

Source/Runtime/RHI/Public/RHIValidation.h, строка 795 · function

```
bool FValidationRHI::RHIIsRenderingSuspended()
```

Возвращает результат RHI->RHIIsRenderingSuspended без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает RHI->RHIIsRenderingSuspended()
```

<a id="sym-1518022"></a>

## FValidationRHI::RHIGetAvailableResolutions

Source/Runtime/RHI/Public/RHIValidation.h, строка 809 · function

```
bool FValidationRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Возвращает результат RHI->RHIGetAvailableResolutions с аргументами Resolutions, bIgnoreRefreshRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает RHI->RHIGetAvailableResolutions(Resolutions, bIgnoreRefreshRate)
```

<a id="sym-1518023"></a>

## FValidationRHI::RHIGetSupportedResolution

Source/Runtime/RHI/Public/RHIValidation.h, строка 820 · function

```
void FValidationRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

Передаёт управление RHI->RHIGetSupportedResolution с аргументами Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает RHI->RHIGetSupportedResolution(Width, Height)
```

<a id="sym-1518024"></a>

## FValidationRHI::RHIVirtualTextureSetFirstMipInMemory

Source/Runtime/RHI/Public/RHIValidation.h, строка 832 · function

```
void FValidationRHI::RHIVirtualTextureSetFirstMipInMemory(FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 FirstMip)
```

Передаёт управление RHI->RHIVirtualTextureSetFirstMipInMemory с аргументами RHICmdList, Texture, FirstMip. Сам вызов записан как отдельная инструкция.

AST · строки 832–835

```
834 Вызывает RHI->RHIVirtualTextureSetFirstMipInMemory(RHICmdList, Texture, FirstMip)
```

<a id="sym-1518025"></a>

## FValidationRHI::RHIVirtualTextureSetFirstMipVisible

Source/Runtime/RHI/Public/RHIValidation.h, строка 843 · function

```
void FValidationRHI::RHIVirtualTextureSetFirstMipVisible(FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 FirstMip)
```

Передаёт управление RHI->RHIVirtualTextureSetFirstMipVisible с аргументами RHICmdList, Texture, FirstMip. Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает RHI->RHIVirtualTextureSetFirstMipVisible(RHICmdList, Texture, FirstMip)
```

<a id="sym-1518026"></a>

## FValidationRHI::RHIGetNativeDevice

Source/Runtime/RHI/Public/RHIValidation.h, строка 852 · function

```
void * FValidationRHI::RHIGetNativeDevice()
```

Возвращает результат RHI->RHIGetNativeDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает RHI->RHIGetNativeDevice()
```

<a id="sym-1518027"></a>

## FValidationRHI::RHIGetNativePhysicalDevice

Source/Runtime/RHI/Public/RHIValidation.h, строка 861 · function

```
void * FValidationRHI::RHIGetNativePhysicalDevice()
```

Возвращает результат RHI->RHIGetNativePhysicalDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–864

```
863 Возвращает RHI->RHIGetNativePhysicalDevice()
```

<a id="sym-1518028"></a>

## FValidationRHI::RHIGetNativeGraphicsQueue

Source/Runtime/RHI/Public/RHIValidation.h, строка 870 · function

```
void * FValidationRHI::RHIGetNativeGraphicsQueue()
```

Возвращает результат RHI->RHIGetNativeGraphicsQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает RHI->RHIGetNativeGraphicsQueue()
```

<a id="sym-1518029"></a>

## FValidationRHI::RHIGetNativeComputeQueue

Source/Runtime/RHI/Public/RHIValidation.h, строка 879 · function

```
void * FValidationRHI::RHIGetNativeComputeQueue()
```

Возвращает результат RHI->RHIGetNativeComputeQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает RHI->RHIGetNativeComputeQueue()
```

<a id="sym-1518030"></a>

## FValidationRHI::RHIGetDefaultContext

Source/Runtime/RHI/Public/RHIValidation.h, строка 884 · prototype

```
IRHICommandContext * FValidationRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514399)

<a id="sym-1518031"></a>

## FValidationRHI::RHIGetCommandContext

Source/Runtime/RHI/Public/RHIValidation.h, строка 885 · prototype

```
IRHIComputeContext * FValidationRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514403)

<a id="sym-1518032"></a>

## FValidationRHI::RHIGetUploadContext

Source/Runtime/RHI/Public/RHIValidation.h, строка 886 · function

```
IRHIUploadContext * FValidationRHI::RHIGetUploadContext()
```

Возвращает результат RHI->RHIGetUploadContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает RHI->RHIGetUploadContext()
```

<a id="sym-1518033"></a>

## FValidationRHI::RHIFinalizeContexts

Source/Runtime/RHI/Public/RHIValidation.h, строка 891 · prototype

```
FRHIFinalizeContextsResult FValidationRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514405)

<a id="sym-1518034"></a>

## FValidationRHI::RHICloseTranslateChain

Source/Runtime/RHI/Public/RHIValidation.h, строка 892 · prototype

```
FRHICloseTranslateChainResult FValidationRHI::RHICloseTranslateChain(FRHICloseTranslateChainArgs && Args)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514406)

<a id="sym-1518035"></a>

## FValidationRHI::RHISubmitCommandLists

Source/Runtime/RHI/Public/RHIValidation.h, строка 894 · prototype

```
void FValidationRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514407)

<a id="sym-1518036"></a>

## FValidationRHI::RHIGetParallelCommandContext

Source/Runtime/RHI/Public/RHIValidation.h, строка 896 · prototype

```
IRHICommandContext * FValidationRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514404)

<a id="sym-1518037"></a>

## FValidationRHI::RHIProcessDeleteQueue

Source/Runtime/RHI/Public/RHIValidation.h, строка 898 · function

```
void FValidationRHI::RHIProcessDeleteQueue()
```

Передаёт управление RHI->RHIProcessDeleteQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 898–901

```
900 Вызывает RHI->RHIProcessDeleteQueue()
```

<a id="sym-1518038"></a>

## FValidationRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/RHI/Public/RHIValidation.h, строка 903 · function

```
uint64 FValidationRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

Возвращает результат RHI->RHIGetMinimumAlignmentForBufferBackedSRV с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает RHI->RHIGetMinimumAlignmentForBufferBackedSRV(Format)
```

<a id="sym-1518039"></a>

## FValidationRHI::LockBuffer_BottomOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 908 · function

```
void * FValidationRHI::LockBuffer_BottomOfPipe(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 908–912

```
910 Вызывает RHI_VALIDATION_CHECK(LockMode != RLM_WriteOnly_NoOverwrite || GRHISupportsMapWriteNoOverwrite, TEXT("Using RLM_WriteOnly_NoOverwrite when the RHI doesn't support it."))
911 Возвращает RHI->LockBuffer_BottomOfPipe(RHICmdList, Buffer, Offset, SizeRHI, LockMode)
```

<a id="sym-1518040"></a>

## FValidationRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 914 · function

```
void FValidationRHI::UnlockBuffer_BottomOfPipe(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

Передаёт управление RHI->UnlockBuffer_BottomOfPipe с аргументами RHICmdList, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает RHI->UnlockBuffer_BottomOfPipe(RHICmdList, Buffer)
```

<a id="sym-1518041"></a>

## FValidationRHI::RHIBeginUpdateTexture3D

Source/Runtime/RHI/Public/RHIValidation.h, строка 919 · function

```
FUpdateTexture3DData FValidationRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

Возвращает результат RHI->RHIBeginUpdateTexture3D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает RHI->RHIBeginUpdateTexture3D(RHICmdList, Texture, MipIndex, UpdateRegion)
```

<a id="sym-1518042"></a>

## FValidationRHI::RHIEndUpdateTexture3D

Source/Runtime/RHI/Public/RHIValidation.h, строка 924 · function

```
void FValidationRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

Передаёт управление RHI->RHIEndUpdateTexture3D с аргументами RHICmdList, UpdateData. Сам вызов записан как отдельная инструкция.

AST · строки 924–927

```
926 Вызывает RHI->RHIEndUpdateTexture3D(RHICmdList, UpdateData)
```

<a id="sym-1518043"></a>

## FValidationRHI::RHIEndMultiUpdateTexture3D

Source/Runtime/RHI/Public/RHIValidation.h, строка 929 · function

```
void FValidationRHI::RHIEndMultiUpdateTexture3D(FRHICommandListBase & RHICmdList,TArray<FUpdateTexture3DData> & UpdateDataArray)
```

Передаёт управление RHI->RHIEndMultiUpdateTexture3D с аргументами RHICmdList, UpdateDataArray. Сам вызов записан как отдельная инструкция.

AST · строки 929–932

```
931 Вызывает RHI->RHIEndMultiUpdateTexture3D(RHICmdList, UpdateDataArray)
```

<a id="sym-1518044"></a>

## FValidationRHI::RHIReadSurfaceFloatData_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 934 · function

```
void FValidationRHI::RHIReadSurfaceFloatData_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

Передаёт управление RHI->RHIReadSurfaceFloatData_RenderThread с аргументами RHICmdList, Texture, Rect, OutData, CubeFace, ArrayIndex, MipIndex. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает RHI->RHIReadSurfaceFloatData_RenderThread(RHICmdList, Texture, Rect, OutData, CubeFace, ArrayIndex, MipIndex)
```

<a id="sym-1518045"></a>

## FValidationRHI::RHIWaitForFlip

Source/Runtime/RHI/Public/RHIValidation.h, строка 939 · function

```
FRHIFlipDetails FValidationRHI::RHIWaitForFlip(double TimeoutInSeconds)
```

Возвращает результат RHI->RHIWaitForFlip с аргументами TimeoutInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает RHI->RHIWaitForFlip(TimeoutInSeconds)
```

<a id="sym-1518046"></a>

## FValidationRHI::RHISignalFlipEvent

Source/Runtime/RHI/Public/RHIValidation.h, строка 944 · function

```
void FValidationRHI::RHISignalFlipEvent()
```

Передаёт управление RHI->RHISignalFlipEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает RHI->RHISignalFlipEvent()
```

<a id="sym-1518047"></a>

## FValidationRHI::RHIGetPlatformTextureMaxSampleCount

Source/Runtime/RHI/Public/RHIValidation.h, строка 949 · function

```
uint16 FValidationRHI::RHIGetPlatformTextureMaxSampleCount()
```

Возвращает результат RHI->RHIGetPlatformTextureMaxSampleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает RHI->RHIGetPlatformTextureMaxSampleCount()
```

<a id="sym-1518048"></a>

## FValidationRHI::RHICreateRayTracingGeometry

Source/Runtime/RHI/Public/RHIValidation.h, строка 956 · function

```
FRayTracingGeometryRHIRef FValidationRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 956–961

```
958 Объявляет — FRayTracingGeometryRHIRef Result = RHI->RHICreateRayTracingGeometry(RHICmdList, Initializer);
959 Вызывает Result->InitBarrierTracking(ERHIAccess::BVHWrite, *Initializer.DebugName.ToString())
960 Возвращает Result
```

<a id="sym-1518049"></a>

## FValidationRHI::RHICreateRayTracingScene

Source/Runtime/RHI/Public/RHIValidation.h, строка 963 · function

```
FRayTracingSceneRHIRef FValidationRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 963–968

```
965 Объявляет — FRayTracingSceneRHIRef Result = RHI->RHICreateRayTracingScene(MoveTemp(Initializer));
966 Вызывает Result->InitBarrierTracking(ERHIAccess::BVHWrite, *Initializer.DebugName.ToString())
967 Возвращает Result
```

<a id="sym-1518050"></a>

## FValidationRHI::RHICreateRayTracingShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 970 · function

```
FRayTracingShaderRHIRef FValidationRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

Возвращает результат RHI->RHICreateRayTracingShader с аргументами CreateShaderDesc, ShaderFrequency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–973

```
972 Возвращает RHI->RHICreateRayTracingShader(CreateShaderDesc, ShaderFrequency)
```

<a id="sym-1518051"></a>

## FValidationRHI::RHICreateRayTracingPipelineState

Source/Runtime/RHI/Public/RHIValidation.h, строка 975 · function

```
FRayTracingPipelineStateRHIRef FValidationRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

Возвращает результат RHI->RHICreateRayTracingPipelineState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает RHI->RHICreateRayTracingPipelineState(Initializer)
```

<a id="sym-1518052"></a>

## FValidationRHI::RHICalcRayTracingSceneSize

Source/Runtime/RHI/Public/RHIValidation.h, строка 980 · function

```
FRayTracingAccelerationStructureSize FValidationRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

Возвращает результат RHI->RHICalcRayTracingSceneSize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает RHI->RHICalcRayTracingSceneSize(Initializer)
```

<a id="sym-1518053"></a>

## FValidationRHI::RHICalcRayTracingGeometrySize

Source/Runtime/RHI/Public/RHIValidation.h, строка 985 · function

```
FRayTracingAccelerationStructureSize FValidationRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

Возвращает результат RHI->RHICalcRayTracingGeometrySize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает RHI->RHICalcRayTracingGeometrySize(Initializer)
```

<a id="sym-1518054"></a>

## FValidationRHI::RHICalcRayTracingClusterOperationSize

Source/Runtime/RHI/Public/RHIValidation.h, строка 990 · function

```
FRayTracingClusterOperationSize FValidationRHI::RHICalcRayTracingClusterOperationSize(const FRayTracingClusterOperationInitializer & Initializer)
```

Возвращает результат RHI->RHICalcRayTracingClusterOperationSize с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает RHI->RHICalcRayTracingClusterOperationSize(Initializer)
```

<a id="sym-1518055"></a>

## FValidationRHI::RHIGetRayTracingGeometryOfflineMetadata

Source/Runtime/RHI/Public/RHIValidation.h, строка 995 · function

```
FRayTracingAccelerationStructureOfflineMetadata FValidationRHI::RHIGetRayTracingGeometryOfflineMetadata(const FRayTracingGeometryOfflineDataHeader & OfflineDataHeader)
```

Возвращает результат RHI->RHIGetRayTracingGeometryOfflineMetadata с аргументами OfflineDataHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает RHI->RHIGetRayTracingGeometryOfflineMetadata(OfflineDataHeader)
```

<a id="sym-1518056"></a>

## FValidationRHI::RHICreateShaderBindingTable

Source/Runtime/RHI/Public/RHIValidation.h, строка 1000 · function

```
FShaderBindingTableRHIRef FValidationRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

Возвращает результат RHI->RHICreateShaderBindingTable с аргументами RHICmdList, Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает RHI->RHICreateShaderBindingTable(RHICmdList, Initializer)
```

<a id="sym-1518057"></a>

## FValidationRHI::RHISerializeAccelerationStructure

Source/Runtime/RHI/Public/RHIValidation.h, строка 1006 · function

```
void FValidationRHI::RHISerializeAccelerationStructure(FRHICommandListImmediate & RHICmdList,FRHIRayTracingScene * Scene,const TCHAR * Path)
```

Возвращает результат RHI->RHISerializeAccelerationStructure с аргументами RHICmdList, Scene, Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1009

```
1008 Возвращает RHI->RHISerializeAccelerationStructure(RHICmdList, Scene, Path)
```

<a id="sym-1518058"></a>

## FValidationRHI::RHICreateShaderBundle

Source/Runtime/RHI/Public/RHIValidation.h, строка 1013 · function

```
FShaderBundleRHIRef FValidationRHI::RHICreateShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

Возвращает результат RHI->RHICreateShaderBundle с аргументами CreateInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает RHI->RHICreateShaderBundle(CreateInfo)
```

<a id="sym-1518059"></a>

## FValidationRHI::RHIWriteResourceGPUAddresses

Source/Runtime/RHI/Public/RHIValidation.h, строка 1018 · function

```
void FValidationRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

Возвращает результат RHI->RHIWriteResourceGPUAddresses с аргументами RHICmdList, GPUIndex, Resources, AddressesPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает RHI->RHIWriteResourceGPUAddresses(RHICmdList, GPUIndex, Resources, AddressesPtr)
```

<a id="sym-1518060"></a>

## FValidationRHI::ValidateDescriptorRangeResources

Source/Runtime/RHI/Public/RHIValidation.h, строка 1024 · prototype

```
void FValidationRHI::ValidateDescriptorRangeResources(const FRHIDescriptorRangeDesc & RangeDesc,TConstArrayView<FRHIDescriptorResource> Resources)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514422)

<a id="sym-1518061"></a>

## FValidationRHI::RHICreateDescriptorRange

Source/Runtime/RHI/Public/RHIValidation.h, строка 1026 · function

```
FDescriptorRangeRHIRef FValidationRHI::RHICreateDescriptorRange(FRHICommandListBase & RHICmdList,const FRHIDescriptorRangeDesc & Desc,TConstArrayView<FRHIDescriptorResource> InitialResources)
```

AST · строки 1026–1030

```
1028 Вызывает ValidateDescriptorRangeResources(Desc, InitialResources)
1029 Возвращает RHI->RHICreateDescriptorRange(RHICmdList, Desc, InitialResources)
```

<a id="sym-1518062"></a>

## FValidationRHI::RHIUpdateDescriptorRange

Source/Runtime/RHI/Public/RHIValidation.h, строка 1031 · function

```
void FValidationRHI::RHIUpdateDescriptorRange(FRHICommandListBase & RHICmdList,FRHIDescriptorRange * Range,uint32 StartIndex,TConstArrayView<FRHIDescriptorResource> Resources)
```

AST · строки 1031–1038

```
1033 Вызывает RHI_VALIDATION_CHECK((uint64)StartIndex + Resources.Num() <= Range->GetDesc().Count, *FString::Printf(TEXT("UpdateDescriptorRange would write past end of range. StartIndex=%u, ResourceCount=%d, RangeCapacity=%u."), StartIndex, Resources.Num(), Range->GetDesc().Count))
1036 Вызывает ValidateDescriptorRangeResources(Range->GetDesc(), Resources)
1037 Вызывает RHI->RHIUpdateDescriptorRange(RHICmdList, Range, StartIndex, Resources)
```

<a id="sym-1518063"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Public/RHIValidation.h, строка 1042 · prototype

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,RHIValidation::FTracker * Tracker)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514432)

Комментарий исходника

```
protected:
```

<a id="sym-1518064"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Public/RHIValidation.h, строка 1043 · prototype

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FValidationComputeContext * Context)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514433)

<a id="sym-1518065"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Public/RHIValidation.h, строка 1044 · prototype

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FValidationContext * Context)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514434)

<a id="sym-1518066"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Public/RHIValidation.h, строка 1045 · prototype

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FRHICommandListBase * CmdList=nullptr)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514435)

<a id="sym-1518067"></a>

## FValidationRHI::ValidatePipeline

Source/Runtime/RHI/Public/RHIValidation.h, строка 1058 · prototype

```
void FValidationRHI::ValidatePipeline(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514408)

<a id="sym-1518068"></a>

## FValidationRHI::LockBufferValidate

Source/Runtime/RHI/Public/RHIValidation.h, строка 1061 · prototype

```
void FValidationRHI::LockBufferValidate(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514411)

Комментарий исходника

```
Shared validation logic, called from RHILockBuffer / RHILockBufferMGPU
```

<a id="sym-1518069"></a>

## RHIValidation::FStaticUniformBuffers::Reset

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 59 · prototype

```
void RHIValidation::FStaticUniformBuffers::Reset()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514449)

<a id="sym-1518070"></a>

## RHIValidation::FStaticUniformBuffers::ValidateSetShaderUniformBuffer

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 60 · prototype

```
void RHIValidation::FStaticUniformBuffers::ValidateSetShaderUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514450)

<a id="sym-1518071"></a>

## RHIValidation::FStageBoundUniformBuffers::FStageBoundUniformBuffers

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 65 · prototype

```
RHIValidation::FStageBoundUniformBuffers::FStageBoundUniformBuffers()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514451)

<a id="sym-1518072"></a>

## RHIValidation::FStageBoundUniformBuffers::Reset

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 66 · prototype

```
void RHIValidation::FStageBoundUniformBuffers::Reset()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514452)

<a id="sym-1518073"></a>

## RHIValidation::FStageBoundUniformBuffers::Bind

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 67 · prototype

```
void RHIValidation::FStageBoundUniformBuffers::Bind(uint32 Index,FRHIUniformBuffer * UniformBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514453)

<a id="sym-1518074"></a>

## RHIValidation::FBoundUniformBuffers::Reset

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 74 · prototype

```
void RHIValidation::FBoundUniformBuffers::Reset()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514454)

<a id="sym-1518075"></a>

## RHIValidation::FBoundUniformBuffers::Get

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 75 · function

```
FStageBoundUniformBuffers & RHIValidation::FBoundUniformBuffers::Get(EShaderFrequency Stage)
```

Возвращает результат индексирования StageBindings значением Stage. Проверка допустимости индекса внутри оператора [] зависит от типа StageBindings.

Границы Ctags · строки 75–75

```
75 Возвращает StageBindings[Stage]
```

<a id="sym-1518076"></a>

## RHIValidation::FSubresourceIndex::FSubresourceIndex

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 119 · function

```
RHIValidation::FSubresourceIndex::FSubresourceIndex()
```

AST · строки 119–123

```
120 Инициализирует — : MipIndex(kWholeResource) , ArraySlice(kWholeResource) , PlaneIndex(kWholeResource)
123 Пустое тело функции.
```

<a id="sym-1518077"></a>

## RHIValidation::FSubresourceIndex::FSubresourceIndex

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 125 · function

```
RHIValidation::FSubresourceIndex::FSubresourceIndex(int32 InMipIndex,int32 InArraySlice,int32 InPlaneIndex)
```

AST · строки 125–129

```
126 Инициализирует — : MipIndex(InMipIndex) , ArraySlice(InArraySlice) , PlaneIndex(InPlaneIndex)
129 Пустое тело функции.
```

<a id="sym-1518078"></a>

## RHIValidation::FSubresourceIndex::IsWholeResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 131 · function

```
bool RHIValidation::FSubresourceIndex::IsWholeResource() const
```

AST · строки 131–136

```
133 Возвращает MipIndex == kWholeResource && ArraySlice == kWholeResource && PlaneIndex == kWholeResource
```

<a id="sym-1518079"></a>

## RHIValidation::FState::FState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 144 · prototype

```
RHIValidation::FState::FState()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518080"></a>

## RHIValidation::FState::FState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 146 · function

```
RHIValidation::FState::FState(ERHIAccess InAccess,ERHIPipeline InPipelines)
```

AST · строки 146–149

```
147 Инициализирует — : Access(InAccess) , Pipelines(InPipelines)
149 Пустое тело функции.
```

<a id="sym-1518081"></a>

## RHIValidation::FState::operator ==

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 151 · function

```
bool RHIValidation::FState::operator ==(const FState & RHS) const
```

AST · строки 151–155

```
153 Возвращает Access == RHS.Access && Pipelines == RHS.Pipelines
```

<a id="sym-1518082"></a>

## RHIValidation::FState::operator !=

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 157 · function

```
bool RHIValidation::FState::operator !=(const FState & RHS) const
```

AST · строки 157–160

```
159 Возвращает !(*this == RHS)
```

<a id="sym-1518083"></a>

## RHIValidation::FState::ToString

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 162 · function

```
FString RHIValidation::FState::ToString() const
```

AST · строки 162–167

```
164 Возвращает FString::Printf(TEXT("Access: %s, Pipelines: %s"), *GetRHIAccessName(Access), *GetRHIPipelineName(Pipelines))
```

<a id="sym-1518084"></a>

## RHIValidation::FSubresourceState::FPipelineState::FPipelineState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 174 · function

```
RHIValidation::FSubresourceState::FPipelineState::FPipelineState()
```

AST · строки 174–179

```
176 Записывает в Current.Access значение ERHIAccess::Unknown
177 Записывает в Current.Pipelines значение ERHIPipeline::Graphics
178 Записывает в Previous значение Current
```

<a id="sym-1518085"></a>

## RHIValidation::FSubresourceState::BeginTransition

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 206 · prototype

```
void RHIValidation::FSubresourceState::BeginTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentStateFromRHI,const FState & TargetState,EResourceTransitionFlags NewFlags,ERHITransitionCreateFlags CreateFlags,ERHIPipeline Pipeline,const TRHIPipelineArray<uint64> & PipelineMaxAwaitedFenceValues,void * CreateTrace)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514492)

<a id="sym-1518086"></a>

## RHIValidation::FSubresourceState::EndTransition

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 207 · prototype

```
void RHIValidation::FSubresourceState::EndTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentStateFromRHI,const FState & TargetState,EResourceTransitionFlags NewFlags,ERHIPipeline Pipeline,uint64 PipelineFenceValue,void * CreateTrace)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514494)

<a id="sym-1518087"></a>

## RHIValidation::FSubresourceState::Assert

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 208 · prototype

```
void RHIValidation::FSubresourceState::Assert(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & RequiredState,bool bAllowAllUAVsOverlap)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514495)

<a id="sym-1518088"></a>

## RHIValidation::FSubresourceState::AssertTracked

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 209 · prototype

```
void RHIValidation::FSubresourceState::AssertTracked(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & RequiredState,ERHIPipeline ExecutingPipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514496)

<a id="sym-1518089"></a>

## RHIValidation::FSubresourceState::SpecificUAVOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 210 · prototype

```
void RHIValidation::FSubresourceState::SpecificUAVOverlap(FResource * Resource,FSubresourceIndex const & SubresourceIndex,ERHIPipeline Pipeline,bool bAllow)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514497)

<a id="sym-1518090"></a>

## RHIValidation::FSubresourceRange::FSubresourceRange

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 219 · prototype

```
RHIValidation::FSubresourceRange::FSubresourceRange()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518091"></a>

## RHIValidation::FSubresourceRange::FSubresourceRange

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 221 · function

```
RHIValidation::FSubresourceRange::FSubresourceRange(uint32 InMipIndex,uint32 InNumMips,uint32 InArraySlice,uint32 InNumArraySlices,uint32 InPlaneIndex,uint32 InNumPlanes)
```

AST · строки 221–228

```
222 Инициализирует — : MipIndex(InMipIndex) , NumMips(InNumMips) , ArraySlice(InArraySlice) , NumArraySlices(InNumArraySlices) , PlaneIndex(InPlaneIndex) , NumPlanes(InNumPlanes)
228 Пустое тело функции.
```

<a id="sym-1518092"></a>

## RHIValidation::FSubresourceRange::operator ==

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 230 · function

```
bool RHIValidation::FSubresourceRange::operator ==(FSubresourceRange const & RHS) const
```

AST · строки 230–238

```
232 Возвращает MipIndex == RHS.MipIndex && NumMips == RHS.NumMips && ArraySlice == RHS.ArraySlice && NumArraySlices == RHS.NumArraySlices && PlaneIndex == RHS.PlaneIndex && NumPlanes == RHS.NumPlanes
```

<a id="sym-1518093"></a>

## RHIValidation::FSubresourceRange::operator !=

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 240 · function

```
bool RHIValidation::FSubresourceRange::operator !=(FSubresourceRange const & RHS) const
```

AST · строки 240–243

```
242 Возвращает !(*this == RHS)
```

<a id="sym-1518094"></a>

## RHIValidation::FSubresourceRange::IsWholeResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 245 · prototype

```
bool RHIValidation::FSubresourceRange::IsWholeResource(FResource & Resource) const
```

[Разбор связанной реализации](symbols-1519.md#sym-1518121)

<a id="sym-1518095"></a>

## RHIValidation::GetTypeHash

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 248 · function

```
uint32 RHIValidation::GetTypeHash(const FSubresourceRange & Range)
```

AST · строки 248–256

```
250 Объявляет — uint32 Hash = HashCombineFast(Range.MipIndex, Range.NumMips);
251 Записывает в Hash значение HashCombineFast(Hash, Range.ArraySlice)
252 Записывает в Hash значение HashCombineFast(Hash, Range.NumArraySlices)
253 Записывает в Hash значение HashCombineFast(Hash, Range.PlaneIndex)
254 Записывает в Hash значение HashCombineFast(Hash, Range.NumPlanes)
255 Возвращает Hash
```

<a id="sym-1518096"></a>

## RHIValidation::FResourceIdentity::FResourceIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 263 · prototype

```
RHIValidation::FResourceIdentity::FResourceIdentity()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518097"></a>

## RHIValidation::FResourceIdentity::operator ==

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 265 · function

```
bool RHIValidation::FResourceIdentity::operator ==(FResourceIdentity const & RHS) const
```

AST · строки 265–269

```
267 Возвращает Resource == RHS.Resource && SubresourceRange == RHS.SubresourceRange
```

<a id="sym-1518098"></a>

## RHIValidation::FResourceIdentity::operator !=

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 271 · function

```
bool RHIValidation::FResourceIdentity::operator !=(FResourceIdentity const & RHS) const
```

AST · строки 271–274

```
273 Возвращает !(*this == RHS)
```

<a id="sym-1518099"></a>

## RHIValidation::GetTypeHash

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 277 · function

```
uint32 RHIValidation::GetTypeHash(const FResourceIdentity & ResourceIdentiy)
```

AST · строки 277–282

```
279 Объявляет — uint32 Hash = PointerHash(ResourceIdentiy.Resource);
280 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(ResourceIdentiy.SubresourceRange))
281 Возвращает Hash
```

<a id="sym-1518100"></a>

## RHIValidation::FViewIdentity::FViewIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 288 · prototype

```
RHIValidation::FViewIdentity::FViewIdentity(FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514379)

<a id="sym-1518101"></a>

## RHIValidation::FTransientState::FTransientState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 293 · prototype

```
RHIValidation::FTransientState::FTransientState()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518102"></a>

## RHIValidation::FTransientState::FTransientState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 302 · function

```
RHIValidation::FTransientState::FTransientState(ERHIAccess InitialAccess)
```

AST · строки 302–304

```
303 Инициализирует — : bTransient(InitialAccess == ERHIAccess::Discard)
304 Пустое тело функции.
```

<a id="sym-1518103"></a>

## RHIValidation::FTransientState::IsAcquired

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 312 · function

```
bool RHIValidation::FTransientState::IsAcquired() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EStatus::Acquired.

AST · строки 312–312

```
312 Возвращает Status == EStatus::Acquired
```

<a id="sym-1518104"></a>

## RHIValidation::FTransientState::IsDiscarded

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 313 · function

```
bool RHIValidation::FTransientState::IsDiscarded() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EStatus::Discarded.

AST · строки 313–313

```
313 Возвращает Status == EStatus::Discarded
```

<a id="sym-1518105"></a>

## RHIValidation::FTransientState::Acquire

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 315 · prototype

```
void RHIValidation::FTransientState::Acquire(FResource * Resource,void * CreateTrace,ERHIPipeline ExecutingPipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514486)

<a id="sym-1518106"></a>

## RHIValidation::FTransientState::Discard

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 316 · prototype

```
void RHIValidation::FTransientState::Discard(FResource * Resource,void * CreateTrace,ERHIPipeline DiscardPipelines,ERHIPipeline ExecutingPipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514487)

<a id="sym-1518107"></a>

## RHIValidation::FTransientState::AliasingOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 318 · prototype

```
void RHIValidation::FTransientState::AliasingOverlap(FResource * ResourceBefore,FResource * ResourceAfter,void * CreateTrace)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514488)

<a id="sym-1518108"></a>

## RHIValidation::FResource::EnumerateSubresources

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 346 · prototype

```
void RHIValidation::FResource::EnumerateSubresources(FSubresourceRange const & SubresourceRange,TFunctionRef<void (FSubresourceState &,FSubresourceIndex const &)> Callback,bool bBeginTransition=false)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514498)

<a id="sym-1518109"></a>

## RHIValidation::FResource::~FResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 349 · function

```
RHIValidation::FResource::~FResource()
```

AST · строки 349–352

```
351 Вызывает checkf(NumOpRefs.GetValue() == 0, TEXT("RHI validation resource '%s' is being deleted, but it is still queued in the replay command stream!"), *DebugName)
```

<a id="sym-1518110"></a>

## RHIValidation::FResource::SetDebugName

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 356 · prototype

```
void RHIValidation::FResource::SetDebugName(const TCHAR * Name,const TCHAR * Suffix=nullptr)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514489)

<a id="sym-1518111"></a>

## RHIValidation::FResource::GetDebugName

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 357 · function

```
const TCHAR * RHIValidation::FResource::GetDebugName() const
```

AST · строки 357–357

```
357 Возвращает DebugName.Len() ? *DebugName : nullptr
```

<a id="sym-1518112"></a>

## RHIValidation::FResource::IsBarrierTrackingInitialized

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 359 · function

```
bool RHIValidation::FResource::IsBarrierTrackingInitialized() const
```

AST · строки 359–359

```
359 Возвращает NumMips > 0 && NumArraySlices > 0
```

<a id="sym-1518113"></a>

## RHIValidation::FResource::AddOpRef

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 361 · function

```
void RHIValidation::FResource::AddOpRef() const
```

Передаёт управление NumOpRefs.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает NumOpRefs.Increment()
```

<a id="sym-1518114"></a>

## RHIValidation::FResource::ReleaseOpRef

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 366 · function

```
void RHIValidation::FResource::ReleaseOpRef() const
```

AST · строки 366–370

```
368 Объявляет — const int32 RefCount = NumOpRefs.Decrement();
369 Вызывает check(RefCount >= 0)
```

<a id="sym-1518115"></a>

## RHIValidation::FResource::GetTrackedState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 372 · function

```
FState RHIValidation::FResource::GetTrackedState() const
```

AST · строки 372–375

```
374 Возвращает TrackedState
```

<a id="sym-1518116"></a>

## RHIValidation::FResource::GetNumSubresources

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 377 · function

```
uint32 RHIValidation::FResource::GetNumSubresources() const
```

AST · строки 377–380

```
379 Возвращает NumMips * NumArraySlices * NumPlanes
```

<a id="sym-1518117"></a>

## RHIValidation::FResource::GetWholeResourceRange

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 382 · function

```
FSubresourceRange RHIValidation::FResource::GetWholeResourceRange()
```

AST · строки 382–394

```
384 Вызывает checkSlow(NumMips > 0 && NumArraySlices > 0 && NumPlanes > 0)
386 Объявляет — FSubresourceRange SubresourceRange;
387 Записывает в SubresourceRange.MipIndex значение 0
388 Записывает в SubresourceRange.ArraySlice значение 0
389 Записывает в SubresourceRange.PlaneIndex значение 0
390 Записывает в SubresourceRange.NumMips значение NumMips
391 Записывает в SubresourceRange.NumArraySlices значение NumArraySlices
392 Записывает в SubresourceRange.NumPlanes значение NumPlanes
393 Возвращает SubresourceRange
```

<a id="sym-1518118"></a>

## RHIValidation::FResource::GetWholeResourceIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 396 · function

```
FResourceIdentity RHIValidation::FResource::GetWholeResourceIdentity()
```

AST · строки 396–402

```
398 Объявляет — FResourceIdentity Identity;
399 Записывает в Identity.Resource значение this
400 Записывает в Identity.SubresourceRange значение GetWholeResourceRange()
401 Возвращает Identity
```

<a id="sym-1518119"></a>

## RHIValidation::FResource::InitTransient

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 404 · prototype

```
void RHIValidation::FResource::InitTransient(const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514490)

<a id="sym-1518120"></a>

## RHIValidation::FResource::InitBarrierTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 407 · prototype

```
void RHIValidation::FResource::InitBarrierTracking(int32 InNumMips,int32 InNumArraySlices,int32 InNumPlanes,ERHIAccess InResourceState,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514491)

<a id="sym-1518121"></a>

## RHIValidation::FSubresourceRange::IsWholeResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 410 · function

```
bool RHIValidation::FSubresourceRange::IsWholeResource(FResource & Resource) const
```

AST · строки 410–418

```
412 Возвращает MipIndex == 0 && ArraySlice == 0 && PlaneIndex == 0 && NumMips == Resource.NumMips && NumArraySlices == Resource.NumArraySlices && NumPlanes == Resource.NumPlanes
```

<a id="sym-1518122"></a>

## RHIValidation::FBufferResource::FBufferResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 423 · prototype

```
RHIValidation::FBufferResource::FBufferResource()
```

Явное объявление · строки 423–423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518123"></a>

## RHIValidation::FBufferResource::FBufferResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 424 · prototype

```
RHIValidation::FBufferResource::FBufferResource(const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514370)

<a id="sym-1518124"></a>

## RHIValidation::FBufferResource::InitBarrierTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 426 · prototype

```
void RHIValidation::FBufferResource::InitBarrierTracking(const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514371)

<a id="sym-1518125"></a>

## RHIValidation::FAccelerationStructureResource::InitBarrierTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 432 · function

```
void RHIValidation::FAccelerationStructureResource::InitBarrierTracking(ERHIAccess InResourceState,const TCHAR * InDebugName)
```

Передаёт управление FResource::InitBarrierTracking с аргументами 1, 1, 1, InResourceState, InDebugName. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает FResource::InitBarrierTracking(1, 1, 1, InResourceState, InDebugName)
```

<a id="sym-1518126"></a>

## RHIValidation::FTextureResource::GetNumPlanesFromFormat

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 445 · prototype

```
int32 RHIValidation::FTextureResource::GetNumPlanesFromFormat(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514374)

<a id="sym-1518127"></a>

## RHIValidation::FTextureResource::FTextureResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 448 · prototype

```
RHIValidation::FTextureResource::FTextureResource()
```

Явное объявление · строки 448–448

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518128"></a>

## RHIValidation::FTextureResource::FTextureResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 449 · prototype

```
RHIValidation::FTextureResource::FTextureResource(FRHITextureCreateDesc const & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514372)

<a id="sym-1518129"></a>

## RHIValidation::FTextureResource::~FTextureResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 451 · prototype

```
RHIValidation::FTextureResource::~FTextureResource()
```

Явное объявление · строки 451–451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518130"></a>

## RHIValidation::FTextureResource::GetTrackerResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 453 · function

```
FResource * RHIValidation::FTextureResource::GetTrackerResource()
```

Применяет унарный оператор & к PRIVATE_TrackerResource и возвращает результат.

AST · строки 453–453

```
453 Возвращает &PRIVATE_TrackerResource
```

<a id="sym-1518131"></a>

## RHIValidation::FTextureResource::InitBarrierTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 455 · prototype

```
void RHIValidation::FTextureResource::InitBarrierTracking(FRHITextureCreateDesc const & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514373)

<a id="sym-1518132"></a>

## RHIValidation::FTextureResource::IsBarrierTrackingInitialized

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 457 · function

```
bool RHIValidation::FTextureResource::IsBarrierTrackingInitialized() const
```

AST · строки 457–462

```
461 Возвращает const_cast<FTextureResource*>(this)->GetTrackerResource()->IsBarrierTrackingInitialized()
```

<a id="sym-1518133"></a>

## RHIValidation::FTextureResource::InitBarrierTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 464 · prototype

```
void RHIValidation::FTextureResource::InitBarrierTracking(int32 InNumMips,int32 InNumArraySlices,EPixelFormat PixelFormat,ETextureCreateFlags Flags,ERHIAccess InResourceState,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514375)

<a id="sym-1518134"></a>

## RHIValidation::FTextureResource::CheckValidationLayout

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 465 · prototype

```
void RHIValidation::FTextureResource::CheckValidationLayout(int32 InNumMips,int32 InNumArraySlices,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514376)

<a id="sym-1518135"></a>

## RHIValidation::FTextureResource::GetViewIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 467 · prototype

```
FResourceIdentity RHIValidation::FTextureResource::GetViewIdentity(uint32 InMipIndex,uint32 InNumMips,uint32 InArraySlice,uint32 InNumArraySlices,uint32 InPlaneIndex,uint32 InNumPlanes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514377)

<a id="sym-1518136"></a>

## RHIValidation::FTextureResource::GetTransitionIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 468 · prototype

```
FResourceIdentity RHIValidation::FTextureResource::GetTransitionIdentity(const FRHITransitionInfo & Info)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514378)

<a id="sym-1518137"></a>

## RHIValidation::FTextureResource::GetWholeResourceIdentity

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 470 · function

```
FResourceIdentity RHIValidation::FTextureResource::GetWholeResourceIdentity()
```

AST · строки 470–473

```
472 Возвращает GetTrackerResource()->GetWholeResourceIdentity()
```

<a id="sym-1518138"></a>

## RHIValidation::FTextureResource::GetWholeResourceIdentitySRV

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 475 · function

```
FResourceIdentity RHIValidation::FTextureResource::GetWholeResourceIdentitySRV()
```

AST · строки 475–484

```
477 Объявляет — FResourceIdentity Identity = GetWholeResourceIdentity();
481 Записывает в Identity.SubresourceRange.NumPlanes значение 1
483 Возвращает Identity
```

<a id="sym-1518139"></a>

## RHIValidation::FRayTracingPipelineState::FRayTracingPipelineState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 491 · prototype

```
RHIValidation::FRayTracingPipelineState::FRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514382)

<a id="sym-1518140"></a>

## RHIValidation::FRayTracingPipelineState::GetShader

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 492 · prototype

```
FRHIRayTracingShader * RHIValidation::FRayTracingPipelineState::GetShader(ERayTracingBindingType BindingType,uint32 Index) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514383)

<a id="sym-1518141"></a>

## RHIValidation::FUAVBinding::operator ==

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 507 · function

```
bool RHIValidation::FUAVBinding::operator ==(FUAVBinding const & RHS) const
```

AST · строки 507–511

```
509 Возвращает UAV == RHS.UAV && Slot == RHS.Slot
```

<a id="sym-1518142"></a>

## RHIValidation::FUAVBinding::operator !=

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 513 · function

```
bool RHIValidation::FUAVBinding::operator !=(FUAVBinding const & RHS) const
```

AST · строки 513–516

```
515 Возвращает !(*this == RHS)
```

<a id="sym-1518143"></a>

## RHIValidation::GetTypeHash

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 519 · function

```
uint32 RHIValidation::GetTypeHash(const FUAVBinding & UAVBinding)
```

AST · строки 519–524

```
521 Объявляет — uint32 Hash = PointerHash(UAVBinding.UAV);
522 Записывает в Hash значение HashCombineFast(Hash, UAVBinding.Slot)
523 Возвращает Hash
```

<a id="sym-1518144"></a>

## RHIValidation::FShaderBindingTable::FShaderBindingTable

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 530 · prototype

```
RHIValidation::FShaderBindingTable::FShaderBindingTable(const FRayTracingShaderBindingTableInitializer & InInitializer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514384)

<a id="sym-1518145"></a>

## RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 532 · prototype

```
void RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable(FRayTracingPipelineState * RayTracingPipelineState,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514392)

<a id="sym-1518146"></a>

## RHIValidation::FShaderBindingTable::Commit

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 533 · prototype

```
void RHIValidation::FShaderBindingTable::Commit()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514394)

<a id="sym-1518147"></a>

## RHIValidation::FShaderBindingTable::ValidateStateForDispatch

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 535 · prototype

```
void RHIValidation::FShaderBindingTable::ValidateStateForDispatch(RHIValidation::FTracker * Tracker) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514395)

<a id="sym-1518148"></a>

## RHIValidation::FShaderBindingTable::AddSRV

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 537 · function

```
void RHIValidation::FShaderBindingTable::AddSRV(const FResourceIdentity & ResourceIdentity,uint32 WorkerIndex)
```

AST · строки 537–540

```
539 Вызывает WorkerData[WorkerIndex].SRVs.Add(ResourceIdentity)
```

<a id="sym-1518149"></a>

## RHIValidation::FShaderBindingTable::AddUAV

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 542 · function

```
void RHIValidation::FShaderBindingTable::AddUAV(FRHIUnorderedAccessView * UAV,uint32 InSlot,uint32 WorkerIndex)
```

AST · строки 542–545

```
544 Вызывает WorkerData[WorkerIndex].UAVs.Add({ UAV, InSlot })
```

<a id="sym-1518150"></a>

## RHIValidation::FUniformBufferResource::InitLifetimeTracking

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 601 · prototype

```
void RHIValidation::FUniformBufferResource::InitLifetimeTracking(uint64 FrameID,const void * Contents,EUniformBufferUsage Usage)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514514)

<a id="sym-1518151"></a>

## RHIValidation::FUniformBufferResource::UpdateAllocation

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 602 · prototype

```
void RHIValidation::FUniformBufferResource::UpdateAllocation(uint64 FrameID)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514515)

<a id="sym-1518152"></a>

## RHIValidation::FUniformBufferResource::ValidateLifeTime

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 603 · prototype

```
void RHIValidation::FUniformBufferResource::ValidateLifeTime()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514516)

<a id="sym-1518153"></a>

## RHIValidation::FOperation::Replay

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 706 · prototype

```
bool RHIValidation::FOperation::Replay(FOpQueueState & Queue) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514503)

Комментарий исходника

```
Returns true if the operation is complete
```

<a id="sym-1518154"></a>

## RHIValidation::FOperation::BeginTransitionResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 708 · function

```
FOperation RHIValidation::FOperation::BeginTransitionResource(FResourceIdentity Identity,FState PreviousState,FState NextState,EResourceTransitionFlags Flags,ERHITransitionCreateFlags CreateFlags,void * CreateBacktrace)
```

AST · строки 708–724

```
710 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(PreviousState.Pipelines))
712   Вызывает Identity.Resource->AddOpRef()
715 Объявляет — FOperation Op;
716 Записывает в Op.Type значение EOpType::BeginTransition
717 Записывает в Op.Data_BeginTransition.Identity значение Identity
718 Записывает в Op.Data_BeginTransition.PreviousState значение PreviousState
719 Записывает в Op.Data_BeginTransition.NextState значение NextState
720 Записывает в Op.Data_BeginTransition.Flags значение Flags
721 Записывает в Op.Data_BeginTransition.CreateFlags значение CreateFlags
722 Записывает в Op.Data_BeginTransition.CreateBacktrace значение CreateBacktrace
723 Возвращает MoveTemp(Op)
```

<a id="sym-1518155"></a>

## RHIValidation::FOperation::EndTransitionResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 726 · function

```
FOperation RHIValidation::FOperation::EndTransitionResource(FResourceIdentity Identity,FState PreviousState,FState NextState,EResourceTransitionFlags Flags,void * CreateBacktrace)
```

AST · строки 726–741

```
728 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(NextState.Pipelines))
730   Вызывает Identity.Resource->AddOpRef()
733 Объявляет — FOperation Op;
734 Записывает в Op.Type значение EOpType::EndTransition
735 Записывает в Op.Data_EndTransition.Identity значение Identity
736 Записывает в Op.Data_EndTransition.PreviousState значение PreviousState
737 Записывает в Op.Data_EndTransition.NextState значение NextState
738 Записывает в Op.Data_EndTransition.Flags значение Flags
739 Записывает в Op.Data_EndTransition.CreateBacktrace значение CreateBacktrace
740 Возвращает MoveTemp(Op)
```

<a id="sym-1518156"></a>

## RHIValidation::FOperation::SetTrackedAccess

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 743 · function

```
FOperation RHIValidation::FOperation::SetTrackedAccess(FResource * Resource,FState State)
```

AST · строки 743–752

```
745 Вызывает Resource->AddOpRef()
747 Объявляет — FOperation Op;
748 Записывает в Op.Type значение EOpType::SetTrackedAccess
749 Записывает в Op.Data_SetTrackedAccess.Resource значение Resource
750 Записывает в Op.Data_SetTrackedAccess.State значение State
751 Возвращает MoveTemp(Op)
```

<a id="sym-1518157"></a>

## RHIValidation::FOperation::AliasingOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 754 · function

```
FOperation RHIValidation::FOperation::AliasingOverlap(FResource * ResourceBefore,FResource * ResourceAfter,void * CreateBacktrace)
```

AST · строки 754–765

```
756 Вызывает ResourceBefore->AddOpRef()
757 Вызывает ResourceAfter->AddOpRef()
759 Объявляет — FOperation Op;
760 Записывает в Op.Type значение EOpType::AliasingOverlap
761 Записывает в Op.Data_AliasingOverlap.ResourceBefore значение ResourceBefore
762 Записывает в Op.Data_AliasingOverlap.ResourceAfter значение ResourceAfter
763 Записывает в Op.Data_AliasingOverlap.CreateBacktrace значение CreateBacktrace
764 Возвращает Op
```

<a id="sym-1518158"></a>

## RHIValidation::FOperation::AcquireTransientResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 767 · function

```
FOperation RHIValidation::FOperation::AcquireTransientResource(FResource * Resource,void * CreateBacktrace)
```

AST · строки 767–776

```
769 Вызывает Resource->AddOpRef()
771 Объявляет — FOperation Op;
772 Записывает в Op.Type значение EOpType::AcquireTransient
773 Записывает в Op.Data_AcquireTransient.Resource значение Resource
774 Записывает в Op.Data_AcquireTransient.CreateBacktrace значение CreateBacktrace
775 Возвращает MoveTemp(Op)
```

<a id="sym-1518159"></a>

## RHIValidation::FOperation::InitTransient

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 778 · function

```
FOperation RHIValidation::FOperation::InitTransient(FResource * Resource,const TCHAR * DebugName)
```

AST · строки 778–788

```
780 Вызывает Resource->AddOpRef()
782 Объявляет — FOperation Op;
783 Записывает в Op.Type значение EOpType::InitTransient
784 Записывает в Op.Data_InitTransient.Resource значение Resource
785 Вызывает AllocStringCopy(Op.Data_InitTransient.DebugName, DebugName)
787 Возвращает MoveTemp(Op)
```

<a id="sym-1518160"></a>

## RHIValidation::FOperation::Assert

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 790 · function

```
FOperation RHIValidation::FOperation::Assert(FResourceIdentity Identity,FState RequiredState)
```

AST · строки 790–799

```
792 Вызывает Identity.Resource->AddOpRef()
794 Объявляет — FOperation Op;
795 Записывает в Op.Type значение EOpType::Assert
796 Записывает в Op.Data_Assert.Identity значение Identity
797 Записывает в Op.Data_Assert.RequiredState значение RequiredState
798 Возвращает MoveTemp(Op)
```

<a id="sym-1518161"></a>

## RHIValidation::FOperation::Rename

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 801 · function

```
FOperation RHIValidation::FOperation::Rename(FResource * Resource,const TCHAR * NewName,const TCHAR * Suffix=nullptr)
```

AST · строки 801–811

```
803 Вызывает Resource->AddOpRef()
805 Объявляет — FOperation Op;
806 Записывает в Op.Type значение EOpType::Rename
807 Записывает в Op.Data_Rename.Resource значение Resource
808 Вызывает AllocStringCopy(Op.Data_Rename.DebugName, NewName)
809 Записывает в Op.Data_Rename.Suffix значение Suffix
810 Возвращает MoveTemp(Op)
```

<a id="sym-1518162"></a>

## RHIValidation::FOperation::Signal

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 813 · function

```
FOperation RHIValidation::FOperation::Signal(FFence * Fence)
```

AST · строки 813–819

```
815 Объявляет — FOperation Op;
816 Записывает в Op.Type значение EOpType::Signal
817 Записывает в Op.Data_Signal.Fence значение Fence
818 Возвращает MoveTemp(Op)
```

<a id="sym-1518163"></a>

## RHIValidation::FOperation::Wait

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 821 · function

```
FOperation RHIValidation::FOperation::Wait(FFence * Fence)
```

AST · строки 821–827

```
823 Объявляет — FOperation Op;
824 Записывает в Op.Type значение EOpType::Wait
825 Записывает в Op.Data_Wait.Fence значение Fence
826 Возвращает MoveTemp(Op)
```

<a id="sym-1518164"></a>

## RHIValidation::FOperation::AllUAVsOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 829 · function

```
FOperation RHIValidation::FOperation::AllUAVsOverlap(bool bAllow)
```

AST · строки 829–835

```
831 Объявляет — FOperation Op;
832 Записывает в Op.Type значение EOpType::AllUAVsOverlap
833 Записывает в Op.Data_AllUAVsOverlap.bAllow значение bAllow
834 Возвращает MoveTemp(Op)
```

<a id="sym-1518165"></a>

## RHIValidation::FOperation::SpecificUAVOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 837 · function

```
FOperation RHIValidation::FOperation::SpecificUAVOverlap(FResourceIdentity Identity,bool bAllow)
```

AST · строки 837–846

```
839 Вызывает Identity.Resource->AddOpRef()
841 Объявляет — FOperation Op;
842 Записывает в Op.Type значение EOpType::SpecificUAVOverlap
843 Записывает в Op.Data_SpecificUAVOverlap.Identity значение Identity
844 Записывает в Op.Data_SpecificUAVOverlap.bAllow значение bAllow
845 Возвращает MoveTemp(Op)
```

<a id="sym-1518166"></a>

## RHIValidation::FOperation::BeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 849 · function

```
FOperation RHIValidation::FOperation::BeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 849–857

```
851 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
853 Объявляет — FOperation Op;
854 Записывает в Op.Type значение EOpType::BeginBreadcrumbGPU
855 Записывает в Op.Data_Breadcrumb.Breadcrumb значение Breadcrumb
856 Возвращает Op
```

<a id="sym-1518167"></a>

## RHIValidation::FOperation::EndBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 859 · function

```
FOperation RHIValidation::FOperation::EndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 859–867

```
861 Вызывает check(Breadcrumb && Breadcrumb != FRHIBreadcrumbNode::Sentinel)
863 Объявляет — FOperation Op;
864 Записывает в Op.Type значение EOpType::EndBreadcrumbGPU
865 Записывает в Op.Data_Breadcrumb.Breadcrumb значение Breadcrumb
866 Возвращает Op
```

<a id="sym-1518168"></a>

## RHIValidation::FOperation::SetBreadcrumbRange

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 869 · function

```
FOperation RHIValidation::FOperation::SetBreadcrumbRange(FRHIBreadcrumbRange const & BreadcrumbRange)
```

AST · строки 869–879

```
871 Вызывает check(BreadcrumbRange.First != FRHIBreadcrumbNode::Sentinel)
872 Вызывает check(BreadcrumbRange.Last != FRHIBreadcrumbNode::Sentinel)
874 Объявляет — FOperation Op;
875 Записывает в Op.Type значение EOpType::SetBreadcrumbRange
876 Записывает в Op.Data_BreadcrumbRange.Range значение BreadcrumbRange
878 Возвращает Op
```

<a id="sym-1518169"></a>

## RHIValidation::FOperation::AllocStringCopy

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 883 · function

```
void RHIValidation::FOperation::AllocStringCopy(TCHAR * & OutString,const TCHAR * InString)
```

AST · строки 883–889

```
885 Объявляет — int32 Len = FCString::Strlen(InString);
886 Записывает в OutString значение new TCHAR[Len + 1]
887 Вызывает FMemory::Memcpy(OutString, InString, Len * sizeof(TCHAR))
888 Записывает в OutString[Len] значение 0
```

<a id="sym-1518170"></a>

## RHIValidation::FOpQueueState::FOpsList::FOpsList

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 930 · prototype

```
RHIValidation::FOpQueueState::FOpsList::FOpsList(FOpsList &&)
```

Явное объявление · строки 930–930

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518171"></a>

## RHIValidation::FOpQueueState::FOpsList::FOpsList

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 931 · function

```
RHIValidation::FOpQueueState::FOpsList::FOpsList(TArray<FOperation> && Other)
```

AST · строки 931–933

```
932 Инициализирует — : TArray(MoveTemp(Other))
933 Пустое тело функции.
```

<a id="sym-1518172"></a>

## RHIValidation::FOpQueueState::FOpQueueState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 938 · function

```
RHIValidation::FOpQueueState::FOpQueueState(ERHIPipeline Pipeline)
```

AST · строки 938–940

```
939 Инициализирует — : Pipeline(Pipeline)
940 Пустое тело функции.
```

<a id="sym-1518173"></a>

## RHIValidation::FOpQueueState::AppendOps

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 942 · prototype

```
void RHIValidation::FOpQueueState::AppendOps(FValidationCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514511)

<a id="sym-1518174"></a>

## RHIValidation::FOpQueueState::Execute

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 945 · prototype

```
bool RHIValidation::FOpQueueState::Execute()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514512)

Комментарий исходника

```
Returns true if progress was made
```

<a id="sym-1518175"></a>

## RHIValidation::FTracker::FUAVTracker::FUAVTracker

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 956 · function

```
RHIValidation::FTracker::FUAVTracker::FUAVTracker()
```

Передаёт управление UAVs.Reserve с аргументами GRHIGlobals.MinGuaranteedSimultaneousUAVs. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает UAVs.Reserve(GRHIGlobals.MinGuaranteedSimultaneousUAVs)
```

<a id="sym-1518176"></a>

## RHIValidation::FTracker::FUAVTracker::operator []

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 961 · function

```
FRHIUnorderedAccessView * & RHIValidation::FTracker::FUAVTracker::operator [](int32 Slot)
```

Границы Ctags · строки 961–968

```
963 Если (Slot >= UAVs.Num())
965   Вызывает UAVs.SetNumZeroed(Slot + 1)
967 Возвращает UAVs[Slot]
```

<a id="sym-1518177"></a>

## RHIValidation::FTracker::FUAVTracker::Reset

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 970 · function

```
void RHIValidation::FTracker::FUAVTracker::Reset()
```

Передаёт управление UAVs.SetNum с аргументами 0, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 970–973

```
972 Вызывает UAVs.SetNum(0, EAllowShrinking::No)
```

<a id="sym-1518178"></a>

## RHIValidation::FTracker::FUAVTracker::DrawOrDispatch

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 975 · prototype

```
void RHIValidation::FTracker::FUAVTracker::DrawOrDispatch(FTracker * BarrierTracker,const FState & RequiredState)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514381)

<a id="sym-1518179"></a>

## RHIValidation::FTracker::FTracker

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 979 · function

```
RHIValidation::FTracker::FTracker(ERHIPipeline InPipeline)
```

AST · строки 979–981

```
980 Инициализирует — : Pipeline(InPipeline)
981 Пустое тело функции.
```

<a id="sym-1518180"></a>

## RHIValidation::FTracker::AddOp

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 983 · prototype

```
void RHIValidation::FTracker::AddOp(const FOperation & Op)
```

[Одноимённые определения макроса](macros.md#macro-38)

Употребления имени в той же области · [строка 989](symbols-1519.md#sym-1518181) · [строка 1001](symbols-1519.md#sym-1518183) · [строка 1006](symbols-1519.md#sym-1518184) · [строка 1012](symbols-1519.md#sym-1518185)

<a id="sym-1518181"></a>

## RHIValidation::FTracker::AddOps

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 985 · function

```
void RHIValidation::FTracker::AddOps(TArray<FOperation> const & List)
```

AST · строки 985–991

```
987 Перебор — for (const FOperation& Op : List)
989   Вызывает AddOp(Op)
```

<a id="sym-1518182"></a>

## RHIValidation::FTracker::Finalize

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 993 · function

```
TArray<FOperation> RHIValidation::FTracker::Finalize()
```

Возвращает результат MoveTemp с аргументами CurrentList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает MoveTemp(CurrentList)
```

<a id="sym-1518183"></a>

## RHIValidation::FTracker::BeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 999 · function

```
void RHIValidation::FTracker::BeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 999–1002

```
1001 Вызывает AddOp(FOperation::BeginBreadcrumbGPU(Breadcrumb))
```

<a id="sym-1518184"></a>

## RHIValidation::FTracker::EndBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1004 · function

```
void RHIValidation::FTracker::EndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1004–1007

```
1006 Вызывает AddOp(FOperation::EndBreadcrumbGPU(Breadcrumb))
```

<a id="sym-1518185"></a>

## RHIValidation::FTracker::SetTrackedAccess

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1010 · function

```
void RHIValidation::FTracker::SetTrackedAccess(FResource * Resource,ERHIAccess Access,ERHIPipeline Pipelines)
```

AST · строки 1010–1013

```
1012 Вызывает AddOp(FOperation::SetTrackedAccess(Resource, FState(Access, Pipelines)))
```

<a id="sym-1518186"></a>

## RHIValidation::FTracker::Rename

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1015 · function

```
void RHIValidation::FTracker::Rename(FResource * Resource,const TCHAR * NewName,const TCHAR * Suffix=nullptr)
```

AST · строки 1015–1018

```
1017 Вызывает AddOp(FOperation::Rename(Resource, NewName, Suffix))
```

<a id="sym-1518187"></a>

## RHIValidation::FTracker::Assert

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1020 · function

```
void RHIValidation::FTracker::Assert(FResourceIdentity Identity,ERHIAccess RequiredAccess)
```

AST · строки 1020–1023

```
1022 Вызывает AddOp(FOperation::Assert(Identity, FState(RequiredAccess, Pipeline)))
```

<a id="sym-1518188"></a>

## RHIValidation::FTracker::AssertUAV

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1025 · function

```
void RHIValidation::FTracker::AssertUAV(FRHIUnorderedAccessView * UAV,EUAVMode Mode,int32 Slot)
```

AST · строки 1025–1029

```
1027 Вызывает checkSlow(Mode == EUAVMode::Compute || Pipeline == ERHIPipeline::Graphics)
1028 Записывает в UAVTrackers[int32(Mode)][Slot] значение UAV
```

<a id="sym-1518189"></a>

## RHIValidation::FTracker::AssertUAV

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1031 · function

```
void RHIValidation::FTracker::AssertUAV(FRHIUnorderedAccessView * UAV,ERHIAccess Access,int32 Slot)
```

AST · строки 1031–1035

```
1033 Вызывает checkSlow(!(Access & ~ERHIAccess::UAVMask))
1034 Вызывает AssertUAV(UAV, Access == ERHIAccess::UAVGraphics ? EUAVMode::Graphics : EUAVMode::Compute, Slot)
```

<a id="sym-1518190"></a>

## RHIValidation::FTracker::TransitionResource

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1037 · function

```
void RHIValidation::FTracker::TransitionResource(FResourceIdentity Identity,FState PreviousState,FState NextState,EResourceTransitionFlags Flags)
```

AST · строки 1037–1043

```
1041 Вызывает AddOp(FOperation::BeginTransitionResource(Identity, PreviousState, NextState, Flags, ERHITransitionCreateFlags::None, nullptr))
1042 Вызывает AddOp(FOperation::EndTransitionResource(Identity, PreviousState, NextState, Flags, nullptr))
```

<a id="sym-1518191"></a>

## RHIValidation::FTracker::AllUAVsOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1045 · function

```
void RHIValidation::FTracker::AllUAVsOverlap(bool bAllow)
```

AST · строки 1045–1048

```
1047 Вызывает AddOp(FOperation::AllUAVsOverlap(bAllow))
```

<a id="sym-1518192"></a>

## RHIValidation::FTracker::SpecificUAVOverlap

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1050 · function

```
void RHIValidation::FTracker::SpecificUAVOverlap(FResourceIdentity Identity,bool bAllow)
```

AST · строки 1050–1053

```
1052 Вызывает AddOp(FOperation::SpecificUAVOverlap(Identity, bAllow))
```

<a id="sym-1518193"></a>

## RHIValidation::FTracker::Dispatch

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1055 · function

```
void RHIValidation::FTracker::Dispatch()
```

AST · строки 1055–1058

```
1057 Вызывает UAVTrackers[int32(EUAVMode::Compute)].DrawOrDispatch(this, FState(ERHIAccess::UAVCompute, Pipeline))
```

<a id="sym-1518194"></a>

## RHIValidation::FTracker::Draw

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1060 · function

```
void RHIValidation::FTracker::Draw()
```

AST · строки 1060–1064

```
1062 Вызывает checkSlow(Pipeline == ERHIPipeline::Graphics)
1063 Вызывает UAVTrackers[int32(EUAVMode::Graphics)].DrawOrDispatch(this, FState(ERHIAccess::UAVGraphics, Pipeline))
```

<a id="sym-1518195"></a>

## RHIValidation::FTracker::ResetUAVState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1066 · function

```
void RHIValidation::FTracker::ResetUAVState(EUAVMode Mode)
```

AST · строки 1066–1069

```
1068 Вызывает UAVTrackers[int32(Mode)].Reset()
```

<a id="sym-1518196"></a>

## RHIValidation::FTracker::ResetAllUAVState

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1071 · function

```
void RHIValidation::FTracker::ResetAllUAVState()
```

AST · строки 1071–1077

```
1073 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(UAVTrackers); ++Index)
1075   Вызывает ResetUAVState(EUAVMode(Index))
```

<a id="sym-1518197"></a>

## RHIValidation::FTracker::SetExecutingCmdList

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1079 · function

```
void RHIValidation::FTracker::SetExecutingCmdList(FRHICommandListBase * InCmdList)
```

Выполняет присваивание ExecutingCmdList из InCmdList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1079–1082

```
1081 Записывает в ExecutingCmdList значение InCmdList
```

<a id="sym-1518198"></a>

## RHIValidation::FTracker::GetExecutingCmdList

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1084 · function

```
FRHICommandListBase * RHIValidation::FTracker::GetExecutingCmdList()
```

AST · строки 1084–1087

```
1086 Возвращает ExecutingCmdList
```

<a id="sym-1518199"></a>

## RHIValidation::FTracker::GetQueue

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1089 · prototype

```
FOpQueueState & RHIValidation::FTracker::GetQueue(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514517)

<a id="sym-1518200"></a>

## RHIValidation::FTracker::SubmitValidationOps

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1091 · prototype

```
void RHIValidation::FTracker::SubmitValidationOps(ERHIPipeline Pipeline,TArray<RHIValidation::FOperation> && Ops)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514513)

<a id="sym-1518201"></a>

## RHIValidation::CaptureBacktrace

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1103 · prototype

```
void * RHIValidation::CaptureBacktrace()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514518)

<a id="sym-1518202"></a>

## RHIValidation::ValidateShaderResourceView

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1106 · prototype

```
void RHIValidation::ValidateShaderResourceView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHIShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514522)

Комментарий исходника

```
Validates that the SRV is conform to what the shader expects
```

<a id="sym-1518203"></a>

## RHIValidation::ValidateShaderResourceView

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1107 · prototype

```
void RHIValidation::ValidateShaderResourceView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514526)

<a id="sym-1518204"></a>

## RHIValidation::ValidateUnorderedAccessView

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1110 · prototype

```
void RHIValidation::ValidateUnorderedAccessView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHIUnorderedAccessView * SRV)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514528)

Комментарий исходника

```
Validates that the UAV conforms to what the shader expects
```

<a id="sym-1518205"></a>

## RHIValidation::ValidateUniformBuffer

Source/Runtime/RHI/Public/RHIValidationCommon.h, строка 1113 · prototype

```
void RHIValidation::ValidateUniformBuffer(const FRHIShader * RHIShaderBase,uint32 BindIndex,FRHIUniformBuffer * SRV)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514531)

Комментарий исходника

```
Validates that the UB conforms to what the shader expects
```

<a id="sym-1518206"></a>

## ValidateShaderParameters

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 19 · prototype

```
void ValidateShaderParameters(FRHIShader * RHIShader,RHIValidation::FTracker * Tracker,RHIValidation::FStaticUniformBuffers & StaticUniformBuffers,RHIValidation::FStageBoundUniformBuffers & BoundUniformBuffers,TConstArrayView<FRHIShaderParameterResource> InParameters,ERHIAccess InRequiredAccess,RHIValidation::EUAVMode InRequiredUAVMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514542)

<a id="sym-1518207"></a>

## FValidationComputeContext::FValidationComputeContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 30 · prototype

```
FValidationComputeContext::FValidationComputeContext(EType Type)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514437)

<a id="sym-1518208"></a>

## FValidationComputeContext::ValidateDispatch

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 32 · prototype

```
void FValidationComputeContext::ValidateDispatch()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514438)

<a id="sym-1518209"></a>

## FValidationComputeContext::~FValidationComputeContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 34 · prototype

```
FValidationComputeContext::~FValidationComputeContext()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518210"></a>

## FValidationComputeContext::GetLowestLevelContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 36 · function

```
IRHIComputeContext & FValidationComputeContext::GetLowestLevelContext()
```

Границы Ctags · строки 36–40

```
38 Вызывает checkSlow(RHIContext)
39 Возвращает *RHIContext
```

<a id="sym-1518211"></a>

## FValidationComputeContext::SetExecutingCommandList

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 42 · function

```
void FValidationComputeContext::SetExecutingCommandList(FRHICommandListBase * InCmdList)
```

AST · строки 42–48

```
44 Вызывает IRHIComputeContext::SetExecutingCommandList(InCmdList)
45 Вызывает RHIContext->SetExecutingCommandList(InCmdList)
47 Вызывает Tracker->SetExecutingCmdList(InCmdList)
```

<a id="sym-1518212"></a>

## FValidationComputeContext::RHISetComputePipelineState

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 50 · function

```
void FValidationComputeContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 50–60

```
52 Записывает в State.BoundShader значение ComputePipelineState->GetComputeShader()
55 Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Compute)
57 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение true
58 Вызывает RHIContext->RHISetComputePipelineState(ComputePipelineState)
59 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение false
```

<a id="sym-1518213"></a>

## FValidationComputeContext::RHIDispatchComputeShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 62 · function

```
void FValidationComputeContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 62–68

```
64 Вызывает ValidateDispatch()
65 Вызывает FValidationRHI::ValidateThreadGroupCount(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
66 Вызывает RHIContext->RHIDispatchComputeShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
67 Вызывает Tracker->Dispatch()
```

<a id="sym-1518214"></a>

## FValidationComputeContext::RHIDispatchIndirectComputeShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 70 · function

```
void FValidationComputeContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 70–77

```
72 Вызывает ValidateDispatch()
73 Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset)
74 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
75 Вызывает RHIContext->RHIDispatchIndirectComputeShader(ArgumentBuffer, ArgumentOffset)
76 Вызывает Tracker->Dispatch()
```

<a id="sym-1518215"></a>

## FValidationComputeContext::RHISetAsyncComputeBudget

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 79 · function

```
void FValidationComputeContext::RHISetAsyncComputeBudget(EAsyncComputeBudget Budget)
```

Передаёт управление RHIContext->RHISetAsyncComputeBudget с аргументами Budget. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает RHIContext->RHISetAsyncComputeBudget(Budget)
```

<a id="sym-1518216"></a>

## FValidationComputeContext::RHIBeginTransitions

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 84 · function

```
void FValidationComputeContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 84–102

```
86 Перебор — for (const FRHITransition* Transition : Transitions)
88   Вызывает Tracker->AddOps(Transition->PendingAliases)
91 Перебор — for (const FRHITransition* Transition : Transitions)
93   Вызывает Tracker->AddOps(Transition->PendingOperationsBegin)
96 Перебор — for (const FRHITransition* Transition : Transitions)
98   Вызывает Tracker->AddOps(Transition->PendingSignals[GetPipeline()])
101 Вызывает RHIContext->RHIBeginTransitions(Transitions)
```

<a id="sym-1518217"></a>

## FValidationComputeContext::RHIEndTransitions

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 104 · function

```
void FValidationComputeContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 104–122

```
106 Перебор — for (const FRHITransition* Transition : Transitions)
108   Вызывает Tracker->AddOps(Transition->PendingWaits[GetPipeline()])
111 Перебор — for (const FRHITransition* Transition : Transitions)
113   Вызывает Tracker->AddOps(Transition->PendingOperationsEnd)
116 Перебор — for (const FRHITransition* Transition : Transitions)
118   Вызывает Tracker->AddOps(Transition->PendingAliasingOverlaps)
121 Вызывает RHIContext->RHIEndTransitions(Transitions)
```

<a id="sym-1518218"></a>

## FValidationComputeContext::SetTrackedAccess

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 124 · function

```
void FValidationComputeContext::SetTrackedAccess(const FRHITrackedAccessInfo & Info)
```

AST · строки 124–133

```
126 Вызывает check(Info.Resource != nullptr)
127 Вызывает check(Info.Access != ERHIAccess::Unknown)
128 Вызывает check(Info.Pipelines != ERHIPipeline::None)
130 Вызывает Tracker->SetTrackedAccess(Info.Resource->GetValidationTrackerResource(), Info.Access, Info.Pipelines)
132 Вызывает RHIContext->SetTrackedAccess(Info)
```

<a id="sym-1518219"></a>

## FValidationComputeContext::RHIClearUAVFloat

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 135 · function

```
void FValidationComputeContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 135–139

```
137 Вызывает Tracker->Assert(UnorderedAccessViewRHI->GetViewIdentity(), ERHIAccess::UAVCompute)
138 Вызывает RHIContext->RHIClearUAVFloat(UnorderedAccessViewRHI, Values)
```

<a id="sym-1518220"></a>

## FValidationComputeContext::RHIClearUAVUint

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 141 · function

```
void FValidationComputeContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

Передаёт управление RHIContext->RHIClearUAVUint с аргументами UnorderedAccessViewRHI, Values. Сам вызов записан как отдельная инструкция.

AST · строки 141–146

```
145 Вызывает RHIContext->RHIClearUAVUint(UnorderedAccessViewRHI, Values)
```

<a id="sym-1518221"></a>

## FValidationComputeContext::RHISetShaderRootConstants

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 148 · function

```
void FValidationComputeContext::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

Передаёт управление RHIContext->RHISetShaderRootConstants с аргументами Constants. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает RHIContext->RHISetShaderRootConstants(Constants)
```

<a id="sym-1518222"></a>

## FValidationComputeContext::RHIRayTraceDispatch

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 153 · function

```
void FValidationComputeContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST · строки 153–159

```
157 Вызывает SBT->ValidateStateForDispatch(Tracker)
158 Вызывает RHIContext->RHIRayTraceDispatch(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, Width, Height)
```

<a id="sym-1518223"></a>

## FValidationComputeContext::RHIRayTraceDispatchIndirect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 161 · function

```
void FValidationComputeContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 161–171

```
165 Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset)
166 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
167 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
169 Вызывает SBT->ValidateStateForDispatch(Tracker)
170 Вызывает RHIContext->RHIRayTraceDispatchIndirect(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1518224"></a>

## FValidationComputeContext::RHIDispatchComputeShaderBundle

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 173 · function

```
void FValidationComputeContext::RHIDispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundleRHI,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 173–212

```
180 Если (!GRHIGlobals.ShaderBundles.RequiresSharedBindlessParameters)
182   Вызывает RHI_VALIDATION_CONTEXT_CHECK(SharedBindlessParameters.Num() == 0, this, TEXT("SharedBindlessParameters should not be set on this platform and configuration"))
185 Вызывает RHI_VALIDATION_CONTEXT_CHECK(Dispatches.Num() > 0, this, TEXT("A shader bundle must be dispatched with at least one record."))
187 Перебор — for (const FRHIShaderBundleComputeDispatch& Dispatch : Dispatches)
189   Если (!Dispatch.IsValid())
191     Переходит к следующей итерации — continue;
194   Записывает в State.BoundShader значение Dispatch.Shader
197   Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Compute)
199   Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, State.BoundUniformBuffers, Dispatch.Parameters->ResourceParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
200   Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, State.BoundUniformBuffers, Dispatch.Parameters->BindlessParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
202   Если (Method == ERHIShaderBundleMethod::Emulation)
204     Объявляет — const uint32 ArgumentOffset = (Dispatch.RecordIndex * ShaderBundleRHI->ArgStride) + ShaderBundleRHI->ArgOffset;
205     Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(RecordArgBuffer, ArgumentOffset)
209 Вызывает Tracker->Assert(RecordArgBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
211 Вызывает RHIContext->RHIDispatchComputeShaderBundle(ShaderBundleRHI, RecordArgBuffer, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1518225"></a>

## FValidationComputeContext::RHIDispatchGraphicsShaderBundle

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 214 · function

```
void FValidationComputeContext::RHIDispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundleRHI,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 214–255

```
222 Если (!GRHIGlobals.ShaderBundles.RequiresSharedBindlessParameters)
224   Вызывает RHI_VALIDATION_CONTEXT_CHECK(SharedBindlessParameters.Num() == 0, this, TEXT("SharedBindlessParameters should not be set on this platform and configuration"))
228 Ветка препроцессора — #if 0
229   Вызывает RHI_VALIDATION_CONTEXT_CHECK(Dispatches.Num() > 0, this, TEXT("A shader bundle must be dispatched with at least one record."))
231   Перебор — for (const FRHIShaderBundleGraphicsDispatch& Dispatch : Dispatches)
233     Если (!Dispatch.IsValid())
235       Переходит к следующей итерации — continue;
239     Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Graphics)
241     Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, Dispatch.Parameters.ResourceParameters, ERHIAccess::SRVGraphics, RHIValidation::EUAVMode::Graphics)
242     Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, Dispatch.Parameters.BindlessParameters, ERHIAccess::SRVGraphics, RHIValidation::EUAVMode::Graphics)
244     Если (bEmulated)
246       Объявляет — const uint32 ArgumentOffset = (Dispatch.RecordIndex * ShaderBundleRHI->ArgStride) + ShaderBundleRHI->ArgOffset;
252   Вызывает Tracker->Assert(RecordArgBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
254 Вызывает RHIContext->RHIDispatchGraphicsShaderBundle(ShaderBundleRHI, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1518226"></a>

## FValidationComputeContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 257 · function

```
void FValidationComputeContext::RHIBeginUAVOverlap()
```

AST · строки 257–261

```
259 Вызывает Tracker->AllUAVsOverlap(true)
260 Вызывает RHIContext->RHIBeginUAVOverlap()
```

<a id="sym-1518227"></a>

## FValidationComputeContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 263 · function

```
void FValidationComputeContext::RHIEndUAVOverlap()
```

AST · строки 263–267

```
265 Вызывает Tracker->AllUAVsOverlap(false)
266 Вызывает RHIContext->RHIEndUAVOverlap()
```

<a id="sym-1518228"></a>

## FValidationComputeContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 269 · function

```
void FValidationComputeContext::RHIBeginUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 269–276

```
271 Перебор — for (FRHIUnorderedAccessView* UAV : UAVs)
273   Вызывает Tracker->SpecificUAVOverlap(UAV->GetViewIdentity(), true)
275 Вызывает RHIContext->RHIBeginUAVOverlap(UAVs)
```

<a id="sym-1518229"></a>

## FValidationComputeContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 278 · function

```
void FValidationComputeContext::RHIEndUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 278–285

```
280 Перебор — for (FRHIUnorderedAccessView* UAV : UAVs)
282   Вызывает Tracker->SpecificUAVOverlap(UAV->GetViewIdentity(), false)
284 Вызывает RHIContext->RHIEndUAVOverlap(UAVs)
```

<a id="sym-1518230"></a>

## FValidationComputeContext::RHISetShaderParameters

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 287 · function

```
void FValidationComputeContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 287–305

```
289 Если (State.BoundShader == nullptr)
291   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set to set resources into a shader!"))
292   Завершает вызов без значения
295 Если (Shader != State.BoundShader)
297   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, *FString::Printf(TEXT("Invalid attempt to set parameters for compute shader '%s' while the currently bound shader is '%s'"), Shader->GetShaderName(), State.BoundShader->GetShaderName()))
298   Завершает вызов без значения
301 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, State.BoundUniformBuffers, InResourceParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
302 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, State.BoundUniformBuffers, InBindlessParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
304 Вызывает RHIContext->RHISetShaderParameters(Shader, InParametersData, InParameters, InResourceParameters, InBindlessParameters)
```

<a id="sym-1518231"></a>

## FValidationComputeContext::RHISetShaderUnbinds

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 307 · function

```
void FValidationComputeContext::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 307–316

```
309 Если (State.BoundShader == nullptr)
311   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set to set resources into a shader!"))
312   Завершает вызов без значения
315 Вызывает RHIContext->RHISetShaderUnbinds(Shader, InUnbinds)
```

<a id="sym-1518232"></a>

## FValidationComputeContext::RHISetStaticUniformBuffers

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 318 · function

```
void FValidationComputeContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 318–322

```
320 Вызывает InUniformBuffers.Bind(State.StaticUniformBuffers.Bindings)
321 Вызывает RHIContext->RHISetStaticUniformBuffers(InUniformBuffers)
```

<a id="sym-1518233"></a>

## FValidationComputeContext::RHISetStaticUniformBuffer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 324 · function

```
void FValidationComputeContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * UniformBuffer)
```

Передаёт управление RHIContext->RHISetStaticUniformBuffer с аргументами Slot, UniformBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает RHIContext->RHISetStaticUniformBuffer(Slot, UniformBuffer)
```

<a id="sym-1518234"></a>

## FValidationComputeContext::RHIBeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 330 · function

```
void FValidationComputeContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 330–334

```
332 Вызывает Tracker->BeginBreadcrumbGPU(Breadcrumb)
333 Вызывает RHIContext->RHIBeginBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1518235"></a>

## FValidationComputeContext::RHIEndBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 335 · function

```
void FValidationComputeContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 335–339

```
337 Вызывает Tracker->EndBreadcrumbGPU(Breadcrumb)
338 Вызывает RHIContext->RHIEndBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1518236"></a>

## FValidationComputeContext::RHIWriteGPUFence

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 342 · function

```
void FValidationComputeContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление RHIContext->RHIWriteGPUFence с аргументами FenceRHI. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает RHIContext->RHIWriteGPUFence(FenceRHI)
```

<a id="sym-1518237"></a>

## FValidationComputeContext::RHISetGPUMask

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 347 · function

```
void FValidationComputeContext::RHISetGPUMask(FRHIGPUMask GPUMask)
```

Передаёт управление RHIContext->RHISetGPUMask с аргументами GPUMask. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает RHIContext->RHISetGPUMask(GPUMask)
```

<a id="sym-1518238"></a>

## FValidationComputeContext::RHIGetGPUMask

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 352 · function

```
FRHIGPUMask FValidationComputeContext::RHIGetGPUMask() const
```

Возвращает результат RHIContext->RHIGetGPUMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает RHIContext->RHIGetGPUMask()
```

<a id="sym-1518239"></a>

## FValidationComputeContext::RHICopyToStagingBuffer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 357 · prototype

```
void FValidationComputeContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514445)

<a id="sym-1518240"></a>

## FValidationComputeContext::RHITransferResources

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 360 · function

```
void FValidationComputeContext::RHITransferResources(TConstArrayView<FTransferResourceParams> Params)
```

Передаёт управление RHIContext->RHITransferResources с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает RHIContext->RHITransferResources(Params)
```

<a id="sym-1518241"></a>

## FValidationComputeContext::RHITransferResourceSignal

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 365 · function

```
void FValidationComputeContext::RHITransferResourceSignal(TConstArrayView<FTransferResourceFenceData * > FenceDatas,FRHIGPUMask SrcGPUMask)
```

Передаёт управление RHIContext->RHITransferResourceSignal с аргументами FenceDatas, SrcGPUMask. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает RHIContext->RHITransferResourceSignal(FenceDatas, SrcGPUMask)
```

<a id="sym-1518242"></a>

## FValidationComputeContext::RHITransferResourceWait

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 370 · function

```
void FValidationComputeContext::RHITransferResourceWait(TConstArrayView<FTransferResourceFenceData * > FenceDatas)
```

Передаёт управление RHIContext->RHITransferResourceWait с аргументами FenceDatas. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает RHIContext->RHITransferResourceWait(FenceDatas)
```

<a id="sym-1518243"></a>

## FValidationComputeContext::RHICrossGPUTransfer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 375 · function

```
void FValidationComputeContext::RHICrossGPUTransfer(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer,TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

Передаёт управление RHIContext->RHICrossGPUTransfer с аргументами Params, PreTransfer, PostTransfer. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает RHIContext->RHICrossGPUTransfer(Params, PreTransfer, PostTransfer)
```

<a id="sym-1518244"></a>

## FValidationComputeContext::RHICrossGPUTransferSignal

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 380 · function

```
void FValidationComputeContext::RHICrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer)
```

Передаёт управление RHIContext->RHICrossGPUTransferSignal с аргументами Params, PreTransfer. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает RHIContext->RHICrossGPUTransferSignal(Params, PreTransfer)
```

<a id="sym-1518245"></a>

## FValidationComputeContext::RHICrossGPUTransferWait

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 385 · function

```
void FValidationComputeContext::RHICrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence * > SyncPoints)
```

Передаёт управление RHIContext->RHICrossGPUTransferWait с аргументами SyncPoints. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает RHIContext->RHICrossGPUTransferWait(SyncPoints)
```

<a id="sym-1518246"></a>

## FValidationComputeContext::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 391 · function

```
void FValidationComputeContext::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

Передаёт управление RHIContext->RHIExecuteMultiIndirectClusterOperation с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает RHIContext->RHIExecuteMultiIndirectClusterOperation(Params)
```

<a id="sym-1518247"></a>

## FValidationComputeContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 396 · function

```
void FValidationComputeContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 396–416

```
399 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
401   Объявляет — const FRayTracingGeometryInitializer& Initializer = P.Geometry->GetInitializer();
403   Если (Initializer.IndexBuffer)
405     Вызывает Tracker->Assert(Initializer.IndexBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
408   Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
410     Объявляет — const FBufferRHIRef& RHIVertexBuffer = Segment.VertexBuffer;
411     Вызывает Tracker->Assert(Segment.VertexBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
415 Вызывает RHIContext->RHIBuildAccelerationStructures(Params, ScratchBufferRange)
```

<a id="sym-1518248"></a>

## FValidationComputeContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 418 · function

```
void FValidationComputeContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 418–440

```
421 Перебор — for (const FRayTracingSceneBuildParams& P : Params)
423   Если (P.Scene)
425     Вызывает Tracker->Assert(P.Scene->GetWholeResourceIdentity(), ERHIAccess::BVHWrite)
428   Если (P.InstanceBuffer)
430     Вызывает Tracker->Assert(P.InstanceBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
433   Если (P.ScratchBuffer)
435     Вызывает Tracker->Assert(P.ScratchBuffer->GetWholeResourceIdentity(), ERHIAccess::UAVCompute)
439 Вызывает RHIContext->RHIBuildAccelerationStructures(Params)
```

<a id="sym-1518249"></a>

## FValidationComputeContext::RHIBindAccelerationStructureMemory

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 442 · function

```
void FValidationComputeContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

Передаёт управление RHIContext->RHIBindAccelerationStructureMemory с аргументами Scene, Buffer, BufferOffset. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает RHIContext->RHIBindAccelerationStructureMemory(Scene, Buffer, BufferOffset)
```

<a id="sym-1518250"></a>

## FValidationComputeContext::LinkToContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 447 · function

```
void FValidationComputeContext::LinkToContext(IRHIComputeContext * PlatformContext)
```

AST · строки 447–452

```
449 Записывает в RHIContext значение PlatformContext
450 Записывает в PlatformContext->WrappingContext значение this
451 Записывает в PlatformContext->Tracker значение &State.TrackerInstance
```

<a id="sym-1518251"></a>

## FValidationComputeContext::FState::Reset

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 466 · prototype

```
void FValidationComputeContext::FState::Reset()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514439)

<a id="sym-1518252"></a>

## FValidationContext::FValidationContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 481 · prototype

```
FValidationContext::FValidationContext(EType InType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514440)

<a id="sym-1518253"></a>

## FValidationContext::GetLowestLevelContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 483 · function

```
IRHIComputeContext & FValidationContext::GetLowestLevelContext()
```

Границы Ctags · строки 483–487

```
485 Вызывает checkSlow(RHIContext)
486 Возвращает *RHIContext
```

<a id="sym-1518254"></a>

## FValidationContext::SetExecutingCommandList

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 489 · function

```
void FValidationContext::SetExecutingCommandList(FRHICommandListBase * InCmdList)
```

AST · строки 489–495

```
491 Вызывает IRHICommandContext::SetExecutingCommandList(InCmdList)
492 Вызывает RHIContext->SetExecutingCommandList(InCmdList)
494 Вызывает Tracker->SetExecutingCmdList(InCmdList)
```

<a id="sym-1518255"></a>

## FValidationContext::RHISetComputePipelineState

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 497 · function

```
void FValidationContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 497–510

```
499 Записывает в State.bGfxPSOSet значение false
501 Вызывает FMemory::Memset(State.BoundShaders, 0)
502 Записывает в State.BoundShaders[SF_Compute] значение ComputePipelineState->GetComputeShader()
505 Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Compute)
507 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение true
508 Вызывает RHIContext->RHISetComputePipelineState(ComputePipelineState)
509 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение false
```

<a id="sym-1518256"></a>

## FValidationContext::RHIDispatchComputeShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 512 · function

```
void FValidationContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 512–518

```
514 Вызывает ValidateDispatch()
515 Вызывает FValidationRHI::ValidateThreadGroupCount(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
516 Вызывает RHIContext->RHIDispatchComputeShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
517 Вызывает Tracker->Dispatch()
```

<a id="sym-1518257"></a>

## FValidationContext::RHIDispatchIndirectComputeShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 520 · function

```
void FValidationContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 520–527

```
522 Вызывает ValidateDispatch()
523 Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset)
524 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
525 Вызывает RHIContext->RHIDispatchIndirectComputeShader(ArgumentBuffer, ArgumentOffset)
526 Вызывает Tracker->Dispatch()
```

<a id="sym-1518258"></a>

## FValidationContext::RHISetAsyncComputeBudget

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 529 · function

```
void FValidationContext::RHISetAsyncComputeBudget(EAsyncComputeBudget Budget)
```

Передаёт управление RHIContext->RHISetAsyncComputeBudget с аргументами Budget. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает RHIContext->RHISetAsyncComputeBudget(Budget)
```

<a id="sym-1518259"></a>

## FValidationContext::RHISetMultipleViewports

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 537 · function

```
void FValidationContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

Передаёт управление RHIContext->RHISetMultipleViewports с аргументами Count, Data. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает RHIContext->RHISetMultipleViewports(Count, Data)
```

<a id="sym-1518260"></a>

## FValidationContext::RHIClearUAVFloat

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 542 · function

```
void FValidationContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

Передаёт управление RHIContext->RHIClearUAVFloat с аргументами UnorderedAccessViewRHI, Values. Сам вызов записан как отдельная инструкция.

AST · строки 542–547

```
546 Вызывает RHIContext->RHIClearUAVFloat(UnorderedAccessViewRHI, Values)
```

<a id="sym-1518261"></a>

## FValidationContext::RHIClearUAVUint

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 549 · function

```
void FValidationContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

Передаёт управление RHIContext->RHIClearUAVUint с аргументами UnorderedAccessViewRHI, Values. Сам вызов записан как отдельная инструкция.

AST · строки 549–554

```
553 Вызывает RHIContext->RHIClearUAVUint(UnorderedAccessViewRHI, Values)
```

<a id="sym-1518262"></a>

## FValidationContext::RHISetShaderRootConstants

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 556 · function

```
void FValidationContext::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

Передаёт управление RHIContext->RHISetShaderRootConstants с аргументами Constants. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает RHIContext->RHISetShaderRootConstants(Constants)
```

<a id="sym-1518263"></a>

## FValidationContext::RHIDispatchComputeShaderBundle

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 561 · function

```
void FValidationContext::RHIDispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundleRHI,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 561–602

```
568 Если (!GRHIGlobals.ShaderBundles.RequiresSharedBindlessParameters)
570   Вызывает RHI_VALIDATION_CONTEXT_CHECK(SharedBindlessParameters.Num() == 0, this, TEXT("SharedBindlessParameters should not be set on this platform and configuration"))
573 Вызывает RHI_VALIDATION_CONTEXT_CHECK(Dispatches.Num() > 0, this, TEXT("A shader bundle must be dispatched with at least one record."))
575 Объявляет — RHIValidation::FStageBoundUniformBuffers& BoundUniformBuffers = State.BoundUniformBuffers.Get(SF_Compute);
577 Перебор — for (const FRHIShaderBundleComputeDispatch& Dispatch : Dispatches)
579   Если (!Dispatch.IsValid())
581     Переходит к следующей итерации — continue;
584   Записывает в State.BoundShaders[SF_Compute] значение Dispatch.Shader
587   Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Compute)
589   Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, Dispatch.Parameters->ResourceParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
590   Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, Dispatch.Parameters->BindlessParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
592   Если (Method == ERHIShaderBundleMethod::Emulation)
594     Объявляет — const uint32 ArgumentOffset = (Dispatch.RecordIndex * ShaderBundleRHI->ArgStride) + ShaderBundleRHI->ArgOffset;
595     Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(RecordArgBuffer, ArgumentOffset)
599 Вызывает Tracker->Assert(RecordArgBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
601 Вызывает RHIContext->RHIDispatchComputeShaderBundle(ShaderBundleRHI, RecordArgBuffer, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1518264"></a>

## FValidationContext::RHIDispatchGraphicsShaderBundle

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 604 · function

```
void FValidationContext::RHIDispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundleRHI,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 604–646

```
612 Если (!GRHIGlobals.ShaderBundles.RequiresSharedBindlessParameters)
614   Вызывает RHI_VALIDATION_CONTEXT_CHECK(SharedBindlessParameters.Num() == 0, this, TEXT("SharedBindlessParameters should not be set on this platform and configuration"))
618 Ветка препроцессора — #if 0
619   Вызывает RHI_VALIDATION_CONTEXT_CHECK(Dispatches.Num() > 0, this, TEXT("SharedBindlessParameters should not be set on this platform and configuration"))
621   Перебор — for (const FRHIShaderBundleGraphicsDispatch& Dispatch : Dispatches)
623     Если (!Dispatch.IsValid())
625       Переходит к следующей итерации — continue;
631     Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Graphics)
633     Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, Dispatch.Parameters.ResourceParameters, ERHIAccess::SRVGraphics, RHIValidation::EUAVMode::Graphics)
634     Вызывает ValidateShaderParameters(Dispatch.Shader, Tracker, State.StaticUniformBuffers, Dispatch.Parameters.BindlessParameters, ERHIAccess::SRVGraphics, RHIValidation::EUAVMode::Graphics)
636     Если (bEmulated)
638       Объявляет — const uint32 ArgumentOffset = (Dispatch.RecordIndex * ShaderBundleRHI->ArgStride) + ShaderBundleRHI->ArgOffset;
643   Вызывает Tracker->Assert(RecordArgBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
645 Вызывает RHIContext->RHIDispatchGraphicsShaderBundle(ShaderBundleRHI, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches, Method)
```

<a id="sym-1518265"></a>

## FValidationContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 648 · function

```
void FValidationContext::RHIBeginUAVOverlap()
```

AST · строки 648–652

```
650 Вызывает Tracker->AllUAVsOverlap(true)
651 Вызывает RHIContext->RHIBeginUAVOverlap()
```

<a id="sym-1518266"></a>

## FValidationContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 654 · function

```
void FValidationContext::RHIEndUAVOverlap()
```

AST · строки 654–658

```
656 Вызывает Tracker->AllUAVsOverlap(false)
657 Вызывает RHIContext->RHIEndUAVOverlap()
```

<a id="sym-1518267"></a>

## FValidationContext::RHIBeginUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 660 · function

```
void FValidationContext::RHIBeginUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 660–667

```
662 Перебор — for (FRHIUnorderedAccessView* UAV : UAVs)
664   Вызывает Tracker->SpecificUAVOverlap(UAV->GetViewIdentity(), true)
666 Вызывает RHIContext->RHIBeginUAVOverlap(UAVs)
```

<a id="sym-1518268"></a>

## FValidationContext::RHIEndUAVOverlap

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 669 · function

```
void FValidationContext::RHIEndUAVOverlap(TConstArrayView<FRHIUnorderedAccessView * > UAVs)
```

AST · строки 669–676

```
671 Перебор — for (FRHIUnorderedAccessView* UAV : UAVs)
673   Вызывает Tracker->SpecificUAVOverlap(UAV->GetViewIdentity(), false)
675 Вызывает RHIContext->RHIEndUAVOverlap(UAVs)
```

<a id="sym-1518269"></a>

## FValidationContext::RHIResummarizeHTile

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 678 · function

```
void FValidationContext::RHIResummarizeHTile(FRHITexture * DepthTexture)
```

AST · строки 678–682

```
680 Вызывает Tracker->Assert(DepthTexture->GetWholeResourceIdentity(), ERHIAccess::DSVWrite)
681 Вызывает RHIContext->RHIResummarizeHTile(DepthTexture)
```

<a id="sym-1518270"></a>

## FValidationContext::RHIGetNativeCommandBuffer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 684 · function

```
void * FValidationContext::RHIGetNativeCommandBuffer()
```

AST с фрагментами · строки 684–689

```
686 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RHIContext->RHIGetNativeCommandBuffer();
688 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1518271"></a>

## FValidationContext::RHIBeginTransitions

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 691 · function

```
void FValidationContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 691–714

```
693 Перебор — for (const FRHITransition* Transition : Transitions)
695   Если (Transition->AllowInRenderingPass() == false)
697     Вызывает ensureMsgf(!State.bInsideBeginRenderPass, TEXT("Ending a transition within a renderpass is not supported!"))
700   Вызывает Tracker->AddOps(Transition->PendingAliases)
703 Перебор — for (const FRHITransition* Transition : Transitions)
705   Вызывает Tracker->AddOps(Transition->PendingOperationsBegin)
708 Перебор — for (const FRHITransition* Transition : Transitions)
710   Вызывает Tracker->AddOps(Transition->PendingSignals[GetPipeline()])
713 Вызывает RHIContext->RHIBeginTransitions(Transitions)
```

<a id="sym-1518272"></a>

## FValidationContext::RHIEndTransitions

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 716 · function

```
void FValidationContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 716–739

```
718 Перебор — for (const FRHITransition* Transition : Transitions)
720   Если (Transition->AllowInRenderingPass() == false)
722     Вызывает ensureMsgf(!State.bInsideBeginRenderPass, TEXT("Ending a transition within a renderpass is not supported!"))
725   Вызывает Tracker->AddOps(Transition->PendingWaits[GetPipeline()])
728 Перебор — for (const FRHITransition* Transition : Transitions)
730   Вызывает Tracker->AddOps(Transition->PendingOperationsEnd)
733 Перебор — for (const FRHITransition* Transition : Transitions)
735   Вызывает Tracker->AddOps(Transition->PendingAliasingOverlaps)
738 Вызывает RHIContext->RHIEndTransitions(Transitions)
```

<a id="sym-1518273"></a>

## FValidationContext::SetTrackedAccess

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 741 · function

```
void FValidationContext::SetTrackedAccess(const FRHITrackedAccessInfo & Info)
```

AST · строки 741–749

```
743 Вызывает check(Info.Resource != nullptr)
744 Вызывает check(Info.Access != ERHIAccess::Unknown)
746 Вызывает Tracker->SetTrackedAccess(Info.Resource->GetValidationTrackerResource(), Info.Access, Info.Pipelines)
748 Вызывает RHIContext->SetTrackedAccess(Info)
```

<a id="sym-1518274"></a>

## FValidationContext::RHIBeginRenderQuery

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 751 · function

```
void FValidationContext::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

Передаёт управление RHIContext->RHIBeginRenderQuery с аргументами RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает RHIContext->RHIBeginRenderQuery(RenderQuery)
```

<a id="sym-1518275"></a>

## FValidationContext::RHIEndRenderQuery

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 756 · function

```
void FValidationContext::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

Передаёт управление RHIContext->RHIEndRenderQuery с аргументами RenderQuery. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает RHIContext->RHIEndRenderQuery(RenderQuery)
```

<a id="sym-1518276"></a>

## FValidationContext::RHISetStreamSource

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 761 · function

```
void FValidationContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

AST · строки 761–774

```
767 Если (VertexBuffer)
769   Вызывает checkf(State.bInsideBeginRenderPass, TEXT("A RenderPass has to be set to set-up the vertex streams!"))
770   Вызывает Tracker->Assert(VertexBuffer->GetWholeResourceIdentity(), ERHIAccess::VertexOrIndexBuffer)
773 Вызывает RHIContext->RHISetStreamSource(StreamIndex, VertexBuffer, Offset)
```

<a id="sym-1518277"></a>

## FValidationContext::RHISetViewport

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 780 · function

```
void FValidationContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

Передаёт управление RHIContext->RHISetViewport с аргументами MinX, MinY, MinZ, MaxX, MaxY, MaxZ. Сам вызов записан как отдельная инструкция.

AST · строки 780–783

```
782 Вызывает RHIContext->RHISetViewport(MinX, MinY, MinZ, MaxX, MaxY, MaxZ)
```

<a id="sym-1518278"></a>

## FValidationContext::RHISetStereoViewport

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 785 · function

```
void FValidationContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

Передаёт управление RHIContext->RHISetStereoViewport с аргументами LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ. Сам вызов записан как отдельная инструкция.

AST · строки 785–788

```
787 Вызывает RHIContext->RHISetStereoViewport(LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ)
```

<a id="sym-1518279"></a>

## FValidationContext::RHISetScissorRect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 794 · function

```
void FValidationContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

Передаёт управление RHIContext->RHISetScissorRect с аргументами bEnable, MinX, MinY, MaxX, MaxY. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает RHIContext->RHISetScissorRect(bEnable, MinX, MinY, MaxX, MaxY)
```

<a id="sym-1518280"></a>

## FValidationContext::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 799 · function

```
void FValidationContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 799–818

```
801 Вызывает checkf(State.bInsideBeginRenderPass, TEXT("Graphics PSOs can only be set inside a RenderPass!"))
802 Записывает в State.bGfxPSOSet значение true
804 Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < SF_NumFrequencies; ++FrequencyIndex)
806   Объявляет — EShaderFrequency Frequency = (EShaderFrequency)FrequencyIndex;
807   Записывает в State.BoundShaders[FrequencyIndex] значение IsValidGraphicsFrequency(Frequency) ? GraphicsState->GetShader(Frequency) : nullptr
810 Вызывает ValidateDepthStencilForSetGraphicsPipelineState(GraphicsState->DSMode)
813 Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Graphics)
815 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение true
816 Вызывает RHIContext->RHISetGraphicsPipelineState(GraphicsState, StencilRef, bApplyAdditionalState)
817 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение false
```

<a id="sym-1518281"></a>

## FValidationContext::RHISetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 821 · function

```
void FValidationContext::RHISetGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 821–841

```
823 Вызывает checkf(State.bInsideBeginRenderPass, TEXT("Graphics PSOs can only be set inside a RenderPass!"))
824 Записывает в State.bGfxPSOSet значение true
826 Вызывает FMemory::Memset(State.BoundShaders, 0)
827 Записывает в State.BoundShaders[SF_Vertex] значение PsoInit.BoundShaderState.GetVertexShader()
828 Записывает в State.BoundShaders[SF_Pixel] значение PsoInit.BoundShaderState.GetPixelShader()
829 Записывает в State.BoundShaders[SF_Geometry] значение PsoInit.BoundShaderState.GetGeometryShader()
830 Записывает в State.BoundShaders[SF_Amplification] значение PsoInit.BoundShaderState.GetAmplificationShader()
831 Записывает в State.BoundShaders[SF_Mesh] значение PsoInit.BoundShaderState.GetMeshShader()
833 Вызывает ValidateDepthStencilForSetGraphicsPipelineState(PsoInit.DepthStencilState->ActualDSMode)
836 Вызывает Tracker->ResetUAVState(RHIValidation::EUAVMode::Graphics)
838 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение true
839 Вызывает RHIContext->RHISetGraphicsPipelineState(PsoInit, StencilRef, bApplyAdditionalState)
840 Записывает в State.StaticUniformBuffers.bInSetPipelineStateCall значение false
```

<a id="sym-1518282"></a>

## FValidationContext::RHISetShaderParameters

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 844 · function

```
void FValidationContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 844–860

```
846 Если (!State.bGfxPSOSet)
848   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A graphics PSO has to be set to set resources into a shader!"))
849   Завершает вызов без значения
852 Объявляет — RHIValidation::FStageBoundUniformBuffers& BoundUniformBuffers = State.BoundUniformBuffers.Get(Shader->GetFrequency());
854 Объявляет — ERHIAccess RequiredAccess = Shader->GetFrequency() == SF_Pixel ? ERHIAccess::SRVGraphicsPixel : ERHIAccess::SRVGraphicsNonPixel;
856 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, InResourceParameters, RequiredAccess, RHIValidation::EUAVMode::Graphics)
857 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, InBindlessParameters, RequiredAccess, RHIValidation::EUAVMode::Graphics)
859 Вызывает RHIContext->RHISetShaderParameters(Shader, InParametersData, InParameters, InResourceParameters, InBindlessParameters)
```

<a id="sym-1518283"></a>

## FValidationContext::RHISetShaderParameters

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 862 · function

```
void FValidationContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 862–882

```
864 Если (State.BoundShaders[SF_Compute] == nullptr)
866   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set to set resources into a shader!"))
867   Завершает вызов без значения
870 Если (Shader != State.BoundShaders[SF_Compute])
872   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, *FString::Printf(TEXT("Invalid attempt to set parameters for compute shader '%s' while the currently bound shader is '%s'"), Shader->GetShaderName(), State.BoundShaders[SF_Compute]->GetShaderName()))
873   Завершает вызов без значения
876 Объявляет — RHIValidation::FStageBoundUniformBuffers& BoundUniformBuffers = State.BoundUniformBuffers.Get(SF_Compute);
878 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, InResourceParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
879 Вызывает ValidateShaderParameters(Shader, Tracker, State.StaticUniformBuffers, BoundUniformBuffers, InBindlessParameters, ERHIAccess::SRVCompute, RHIValidation::EUAVMode::Compute)
881 Вызывает RHIContext->RHISetShaderParameters(Shader, InParametersData, InParameters, InResourceParameters, InBindlessParameters)
```

<a id="sym-1518284"></a>

## FValidationContext::RHISetShaderUnbinds

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 884 · function

```
void FValidationContext::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 884–893

```
886 Если (!State.bGfxPSOSet)
888   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A graphics PSO has to be set to set resources into a shader!"))
889   Завершает вызов без значения
892 Вызывает RHIContext->RHISetShaderUnbinds(Shader, InUnbinds)
```

<a id="sym-1518285"></a>

## FValidationContext::RHISetShaderUnbinds

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 895 · function

```
void FValidationContext::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 895–904

```
897 Если (State.BoundShaders[SF_Compute] == nullptr)
899   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set to set resources into a shader!"))
900   Завершает вызов без значения
903 Вызывает RHIContext->RHISetShaderUnbinds(Shader, InUnbinds)
```

<a id="sym-1518286"></a>

## FValidationContext::RHISetStaticUniformBuffers

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 906 · function

```
void FValidationContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 906–910

```
908 Вызывает InUniformBuffers.Bind(State.StaticUniformBuffers.Bindings)
909 Вызывает RHIContext->RHISetStaticUniformBuffers(InUniformBuffers)
```

<a id="sym-1518287"></a>

## FValidationContext::RHISetStaticUniformBuffer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 912 · function

```
void FValidationContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * UniformBuffer)
```

Передаёт управление RHIContext->RHISetStaticUniformBuffer с аргументами Slot, UniformBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 912–915

```
914 Вызывает RHIContext->RHISetStaticUniformBuffer(Slot, UniformBuffer)
```

<a id="sym-1518288"></a>

## FValidationContext::RHISetUniformBufferDynamicOffset

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 917 · function

```
void FValidationContext::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot Slot,uint32 Offset)
```

Передаёт управление RHIContext->RHISetUniformBufferDynamicOffset с аргументами Slot, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает RHIContext->RHISetUniformBufferDynamicOffset(Slot, Offset)
```

<a id="sym-1518289"></a>

## FValidationContext::RHISetStencilRef

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 922 · function

```
void FValidationContext::RHISetStencilRef(uint32 StencilRef)
```

Передаёт управление RHIContext->RHISetStencilRef с аргументами StencilRef. Сам вызов записан как отдельная инструкция.

AST · строки 922–926

```
925 Вызывает RHIContext->RHISetStencilRef(StencilRef)
```

<a id="sym-1518290"></a>

## FValidationContext::RHISetBlendFactor

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 928 · function

```
void FValidationContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

Передаёт управление RHIContext->RHISetBlendFactor с аргументами BlendFactor. Сам вызов записан как отдельная инструкция.

AST · строки 928–932

```
931 Вызывает RHIContext->RHISetBlendFactor(BlendFactor)
```

<a id="sym-1518291"></a>

## FValidationContext::RHIDrawPrimitive

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 934 · function

```
void FValidationContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 934–939

```
936 Вызывает ValidateDrawing()
937 Вызывает RHIContext->RHIDrawPrimitive(BaseVertexIndex, NumPrimitives, NumInstances)
938 Вызывает Tracker->Draw()
```

<a id="sym-1518292"></a>

## FValidationContext::RHIDrawPrimitiveIndirect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 941 · function

```
void FValidationContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 941–948

```
943 Вызывает ValidateDrawing()
944 Вызывает FValidationRHI::ValidateIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset, sizeof(FRHIDrawIndirectParameters), 0)
945 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
946 Вызывает RHIContext->RHIDrawPrimitiveIndirect(ArgumentBuffer, ArgumentOffset)
947 Вызывает Tracker->Draw()
```

<a id="sym-1518293"></a>

## FValidationContext::RHIDrawIndexedPrimitive

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 951 · function

```
void FValidationContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 951–958

```
953 Вызывает ValidateDrawing()
954 Вызывает checkf(EnumHasAnyFlags(IndexBuffer->GetUsage(), EBufferUsageFlags::IndexBuffer), TEXT("The buffer '%s' is used as an index buffer, but was not created with the IndexBuffer flag."), *IndexBuffer->GetName().ToString())
955 Вызывает Tracker->Assert(IndexBuffer->GetWholeResourceIdentity(), ERHIAccess::VertexOrIndexBuffer)
956 Вызывает RHIContext->RHIDrawIndexedPrimitive(IndexBuffer, BaseVertexIndex, FirstInstance, NumVertices, StartIndex, NumPrimitives, NumInstances)
957 Вызывает Tracker->Draw()
```

<a id="sym-1518294"></a>

## FValidationContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 960 · function

```
void FValidationContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 960–969

```
962 Вызывает ValidateDrawing()
963 Вызывает checkf(EnumHasAnyFlags(IndexBuffer->GetUsage(), EBufferUsageFlags::IndexBuffer), TEXT("The buffer '%s' is used as an index buffer, but was not created with the IndexBuffer flag."), *IndexBuffer->GetName().ToString())
964 Вызывает FValidationRHI::ValidateIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset, sizeof(FRHIDrawIndexedIndirectParameters), 0)
965 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
966 Вызывает Tracker->Assert(IndexBuffer->GetWholeResourceIdentity(), ERHIAccess::VertexOrIndexBuffer)
967 Вызывает RHIContext->RHIDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentBuffer, ArgumentOffset)
968 Вызывает Tracker->Draw()
```

<a id="sym-1518295"></a>

## FValidationContext::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 971 · function

```
void FValidationContext::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

AST · строки 971–984

```
973 Вызывает ValidateDrawing()
974 Вызывает checkf(EnumHasAnyFlags(IndexBuffer->GetUsage(), EBufferUsageFlags::IndexBuffer), TEXT("The buffer '%s' is used as an index buffer, but was not created with the IndexBuffer flag."), *IndexBuffer->GetName().ToString())
975 Вызывает FValidationRHI::ValidateIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset, sizeof(FRHIDrawIndexedIndirectParameters), 0)
976 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
977 Если (CountBuffer)
979   Вызывает Tracker->Assert(CountBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
981 Вызывает Tracker->Assert(IndexBuffer->GetWholeResourceIdentity(), ERHIAccess::VertexOrIndexBuffer)
982 Вызывает RHIContext->RHIMultiDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentBuffer, ArgumentOffset, CountBuffer, CountBufferOffset, MaxDrawArguments)
983 Вызывает Tracker->Draw()
```

<a id="sym-1518296"></a>

## FValidationContext::RHIDispatchMeshShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 986 · function

```
void FValidationContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 986–992

```
988 Вызывает ValidateDrawing()
989 Вызывает FValidationRHI::ValidateThreadGroupCount(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
990 Вызывает RHIContext->RHIDispatchMeshShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
991 Вызывает Tracker->Draw()
```

<a id="sym-1518297"></a>

## FValidationContext::RHIDispatchIndirectMeshShader

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 994 · function

```
void FValidationContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 994–1001

```
996 Вызывает ValidateDrawing()
997 Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset)
998 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
999 Вызывает RHIContext->RHIDispatchIndirectMeshShader(ArgumentBuffer, ArgumentOffset)
1000 Вызывает Tracker->Draw()
```

<a id="sym-1518298"></a>

## FValidationContext::RHISetDepthBounds

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1009 · function

```
void FValidationContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 1009–1014

```
1011 Вызывает checkf(MinDepth >= 0.f && MinDepth <= 1.f, TEXT("Depth bounds min of %f is outside allowed range of [0, 1]"), MinDepth)
1012 Вызывает checkf(MaxDepth >= 0.f && MaxDepth <= 1.f, TEXT("Depth bounds max of %f is outside allowed range of [0, 1]"), MaxDepth)
1013 Вызывает RHIContext->RHISetDepthBounds(MinDepth, MaxDepth)
```

<a id="sym-1518299"></a>

## FValidationContext::RHISetShadingRate

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1016 · function

```
void FValidationContext::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

Передаёт управление RHIContext->RHISetShadingRate с аргументами ShadingRate, Combiner. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1019

```
1018 Вызывает RHIContext->RHISetShadingRate(ShadingRate, Combiner)
```

<a id="sym-1518300"></a>

## FValidationContext::RHIBeginBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1022 · function

```
void FValidationContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1022–1026

```
1024 Вызывает Tracker->BeginBreadcrumbGPU(Breadcrumb)
1025 Вызывает RHIContext->RHIBeginBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1518301"></a>

## FValidationContext::RHIEndBreadcrumbGPU

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1027 · function

```
void FValidationContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1027–1031

```
1029 Вызывает Tracker->EndBreadcrumbGPU(Breadcrumb)
1030 Вызывает RHIContext->RHIEndBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1518302"></a>

## FValidationContext::ValidateBeginRenderPass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1034 · function

```
void FValidationContext::ValidateBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 1034–1148

```
1036 Вызывает checkf(!State.bInsideBeginRenderPass, TEXT("Trying to begin RenderPass '%s', but already inside '%s'!"), *State.RenderPassName, InName)
1037 Вызывает checkf(InName != nullptr, TEXT("RenderPass should have a name!"))
1039 Записывает в State.bInsideBeginRenderPass значение true
1040 Записывает в State.RenderPassInfo значение InInfo
1041 Записывает в State.RenderPassName значение InName
1043 Объявляет — FIntVector ViewDimensions = FIntVector(0);
1046 Цикл — for (int32 RTVIndex = 0; RTVIndex < MaxSimultaneousRenderTargets; ++RTVIndex)
1048   Объявляет — FRHIRenderPassInfo::FColorEntry& RTV = State.RenderPassInfo.ColorRenderTargets[RTVIndex];
1049   Если (RTV.RenderTarget == nullptr)
1051     Вызывает checkf(RTV.ResolveTarget == nullptr, TEXT("Render target is null, but resolve target is not."))
1052     Переходит к следующей итерации — continue;
1056   Объявляет — FIntVector MipDimensions = RTV.RenderTarget->GetMipDimensions(RTV.MipIndex);
1057   Вызывает checkf(ViewDimensions.IsZero() || ViewDimensions == MipDimensions, TEXT("Render target size mismatch (RT%d: %dx%d vs. Expected: %dx%d). All render and depth target views must have the same effective dimensions."), RTVIndex, MipDimensions.X, MipDimensions.Y, ViewDimensions.X, ViewDimensions.Y)
1058   Записывает в ViewDimensions значение MipDimensions
1060   Объявляет — uint32 ArraySlice = RTV.ArraySlice;
1061   Объявляет — uint32 NumArraySlices = 1;
1062   Если (RTV.ArraySlice < 0)
1064     Записывает в ArraySlice значение 0
1065     Записывает в NumArraySlices значение 0
1068   Вызывает Tracker->Assert(RTV.RenderTarget->GetViewIdentity(RTV.MipIndex, 1, ArraySlice, NumArraySlices, 0, 0), ERHIAccess::RTV)
1070   Если (RTV.ResolveTarget)
1072     Объявляет — const FRHITextureDesc& RenderTargetDesc = RTV.RenderTarget->GetDesc();
1073     Объявляет — const FRHITextureDesc& ResolveTargetDesc = RTV.ResolveTarget->GetDesc();
1075     Вызывает checkf(RenderTargetDesc.Extent == ResolveTargetDesc.Extent, TEXT("Render target extent must match resolve target extent."))
1076     Вызывает checkf(RenderTargetDesc.Format == ResolveTargetDesc.Format, TEXT("Render target format must match resolve target format."))
1078     Вызывает Tracker->Assert(RTV.ResolveTarget->GetViewIdentity(RTV.MipIndex, 1, ArraySlice, NumArraySlices, 0, 0), ERHIAccess::ResolveDst)
1082 Объявляет — FRHIRenderPassInfo::FDepthStencilEntry& DSV = State.RenderPassInfo.DepthStencilRenderTarget;
1084 Если (DSV.DepthStencilTarget)
1087   Объявляет — FIntVector MipDimensions = DSV.DepthStencilTarget->GetMipDimensions(0);
1088   Вызывает checkf(ViewDimensions.IsZero() || ViewDimensions == MipDimensions, TEXT("Depth target size mismatch (Depth: %dx%d vs. Expected: %dx%d). All render and depth target views must have the same effective dimensions."), MipDimensions.X, MipDimensions.Y, ViewDimensions.X, ViewDimensions.Y)
1089   Записывает в ViewDimensions значение MipDimensions
1091   Если (DSV.ResolveTarget)
1093     Объявляет — const FRHITextureDesc& DepthStencilTargetDesc = DSV.DepthStencilTarget->GetDesc();
1094     Объявляет — const FRHITextureDesc& ResolveTargetDesc = DSV.ResolveTarget->GetDesc();
1096     Вызывает checkf(DepthStencilTargetDesc.Extent == ResolveTargetDesc.Extent, TEXT("Depth stencil target extent must match resolve target extent."))
1097     Вызывает checkf(DepthStencilTargetDesc.IsTexture2D() && ResolveTargetDesc.IsTexture2D(), TEXT("Only 2D depth stencil resolves are supported."))
1104 Если (DSV.ExclusiveDepthStencil.IsUsingDepth())
1106   Объявляет — ERHIAccess DepthAccess = DSV.ExclusiveDepthStencil.IsDepthWrite() ? ERHIAccess::DSVWrite : ERHIAccess::DSVRead;
1110   Вызывает checkf(DSV.DepthStencilTarget, TEXT("Depth read/write is enabled but no depth stencil texture is bound."))
1111   Вызывает Tracker->Assert(DSV.DepthStencilTarget->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Common), 1), DepthAccess)
1113   Если (DSV.ResolveTarget)
1115     Вызывает Tracker->Assert(DSV.ResolveTarget->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Common), 1), ERHIAccess::ResolveDst)
1120 Если (DSV.ExclusiveDepthStencil.IsUsingStencil())
1122   Объявляет — ERHIAccess StencilAccess = DSV.ExclusiveDepthStencil.IsStencilWrite() ? ERHIAccess::DSVWrite : ERHIAccess::DSVRead;
1126   Вызывает checkf(DSV.DepthStencilTarget, TEXT("Stencil read/write is enabled but no depth stencil texture is bound."))
1128   Объявляет — bool bIsStencilFormat = IsStencilFormat(DSV.DepthStencilTarget->GetFormat());
1129   Вызывает checkf(bIsStencilFormat, TEXT("Stencil read/write is enabled but depth stencil texture doesn't have a stencil plane."))
1130   Если (bIsStencilFormat)
1132     Вызывает Tracker->Assert(DSV.DepthStencilTarget->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Stencil), 1), StencilAccess)
1134     Если (DSV.ResolveTarget)
1136       Вызывает Tracker->Assert(DSV.ResolveTarget->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Stencil), 1), ERHIAccess::ResolveDst)
1142 Если (State.RenderPassInfo.ShadingRateTexture.IsValid())
1144   Объявляет — FTextureRHIRef ShadingRateTexture = State.RenderPassInfo.ShadingRateTexture;
1145   Вызывает checkf(ShadingRateTexture->GetFormat() == GRHIVariableRateShadingImageFormat, TEXT("Shading rate texture is bound, but is not the correct format for this RHI."))
1146   Вызывает Tracker->Assert(ShadingRateTexture->GetViewIdentity(0, 0, 0, 0, 0, 0), ERHIAccess::ShadingRateSource)
```

<a id="sym-1518303"></a>

## FValidationContext::RHIBeginRenderPass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1150 · function

```
void FValidationContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 1150–1154

```
1152 Вызывает ValidateBeginRenderPass(InInfo, InName)
1153 Вызывает RHIContext->RHIBeginRenderPass(InInfo, InName)
```

<a id="sym-1518304"></a>

## FValidationContext::RHIEndRenderPass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1156 · function

```
void FValidationContext::RHIEndRenderPass()
```

AST · строки 1156–1162

```
1158 Вызывает checkf(State.bInsideBeginRenderPass, TEXT("Trying to end a RenderPass but not inside one!"))
1159 Вызывает RHIContext->RHIEndRenderPass()
1160 Записывает в State.bInsideBeginRenderPass значение false
1161 Записывает в State.PreviousRenderPassName значение State.RenderPassName
```

<a id="sym-1518305"></a>

## FValidationContext::RHINextSubpass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1164 · function

```
void FValidationContext::RHINextSubpass()
```

Передаёт управление RHIContext->RHINextSubpass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1164–1167

```
1166 Вызывает RHIContext->RHINextSubpass()
```

<a id="sym-1518306"></a>

## FValidationContext::RHIBeginParallelRenderPass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1169 · function

```
void FValidationContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

Передаёт управление RHIContext->RHIBeginParallelRenderPass с аргументами InInfo, InName. Сам вызов записан как отдельная инструкция.

AST · строки 1169–1172

```
1171 Вызывает RHIContext->RHIBeginParallelRenderPass(InInfo, InName)
```

<a id="sym-1518307"></a>

## FValidationContext::RHIEndParallelRenderPass

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1174 · function

```
void FValidationContext::RHIEndParallelRenderPass()
```

Передаёт управление RHIContext->RHIEndParallelRenderPass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1174–1177

```
1176 Вызывает RHIContext->RHIEndParallelRenderPass()
```

<a id="sym-1518308"></a>

## FValidationContext::RHIWriteGPUFence

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1179 · function

```
void FValidationContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление RHIContext->RHIWriteGPUFence с аргументами FenceRHI. Сам вызов записан как отдельная инструкция.

AST · строки 1179–1182

```
1181 Вызывает RHIContext->RHIWriteGPUFence(FenceRHI)
```

<a id="sym-1518309"></a>

## FValidationContext::RHISetGPUMask

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1184 · function

```
void FValidationContext::RHISetGPUMask(FRHIGPUMask GPUMask)
```

Передаёт управление RHIContext->RHISetGPUMask с аргументами GPUMask. Сам вызов записан как отдельная инструкция.

AST · строки 1184–1187

```
1186 Вызывает RHIContext->RHISetGPUMask(GPUMask)
```

<a id="sym-1518310"></a>

## FValidationContext::RHIGetGPUMask

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1189 · function

```
FRHIGPUMask FValidationContext::RHIGetGPUMask() const
```

Возвращает результат RHIContext->RHIGetGPUMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1189–1192

```
1191 Возвращает RHIContext->RHIGetGPUMask()
```

<a id="sym-1518311"></a>

## FValidationContext::RHICopyToStagingBuffer

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1194 · prototype

```
void FValidationContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514444)

<a id="sym-1518312"></a>

## FValidationContext::RHICopyTexture

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1196 · function

```
void FValidationContext::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 1196–1207

```
1198 Вызывает ensureMsgf(!State.bInsideBeginRenderPass, TEXT("Copying inside a RenderPass is not efficient!"))
1202 Вызывает Tracker->Assert(SourceTexture->GetWholeResourceIdentity(), ERHIAccess::CopySrc)
1203 Вызывает Tracker->Assert(DestTexture->GetWholeResourceIdentity(), ERHIAccess::CopyDest)
1205 Вызывает FValidationRHIUtils::ValidateCopyTexture(SourceTexture, DestTexture, CopyInfo)
1206 Вызывает RHIContext->RHICopyTexture(SourceTexture, DestTexture, CopyInfo)
```

<a id="sym-1518313"></a>

## FValidationContext::RHICopyBufferRegion

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1209 · function

```
void FValidationContext::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 1209–1214

```
1211 Вызывает Tracker->Assert(SourceBuffer->GetWholeResourceIdentity(), ERHIAccess::CopySrc)
1212 Вызывает Tracker->Assert(DestBuffer->GetWholeResourceIdentity(), ERHIAccess::CopyDest)
1213 Вызывает RHIContext->RHICopyBufferRegion(DestBuffer, DstOffset, SourceBuffer, SrcOffset, NumBytes)
```

<a id="sym-1518314"></a>

## FValidationContext::RHICommitShaderBindingTable

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1216 · function

```
void FValidationContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 1216–1224

```
1218 Вызывает SBT->Commit()
1219 Если (InlineBindingDataBuffer)
1221   Вызывает Tracker->Assert(InlineBindingDataBuffer->GetWholeResourceIdentity(), ERHIAccess::CopyDest)
1223 Вызывает RHIContext->RHICommitShaderBindingTable(SBT, InlineBindingDataBuffer)
```

<a id="sym-1518315"></a>

## FValidationContext::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1226 · function

```
void FValidationContext::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

Передаёт управление RHIContext->RHIExecuteMultiIndirectClusterOperation с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 1226–1229

```
1228 Вызывает RHIContext->RHIExecuteMultiIndirectClusterOperation(Params)
```

<a id="sym-1518316"></a>

## FValidationContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1231 · function

```
void FValidationContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 1231–1249

```
1233 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
1235   Объявляет — const FRayTracingGeometryInitializer& Initializer = P.Geometry->GetInitializer();
1237   Если (Initializer.IndexBuffer)
1239     Вызывает Tracker->Assert(Initializer.IndexBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
1242   Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
1244     Вызывает Tracker->Assert(Segment.VertexBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
1248 Вызывает RHIContext->RHIBuildAccelerationStructures(Params, ScratchBufferRange)
```

<a id="sym-1518317"></a>

## FValidationContext::RHIBuildAccelerationStructures

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1251 · function

```
void FValidationContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 1251–1272

```
1253 Перебор — for (const FRayTracingSceneBuildParams& P : Params)
1255   Если (P.Scene)
1257     Вызывает Tracker->Assert(P.Scene->GetWholeResourceIdentity(), ERHIAccess::BVHWrite)
1260   Если (P.InstanceBuffer)
1262     Вызывает Tracker->Assert(P.InstanceBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
1265   Если (P.ScratchBuffer)
1267     Вызывает Tracker->Assert(P.ScratchBuffer->GetWholeResourceIdentity(), ERHIAccess::UAVCompute)
1271 Вызывает RHIContext->RHIBuildAccelerationStructures(Params)
```

<a id="sym-1518318"></a>

## FValidationContext::RHIBindAccelerationStructureMemory

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1274 · function

```
void FValidationContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

Передаёт управление RHIContext->RHIBindAccelerationStructureMemory с аргументами Scene, Buffer, BufferOffset. Сам вызов записан как отдельная инструкция.

AST · строки 1274–1277

```
1276 Вызывает RHIContext->RHIBindAccelerationStructureMemory(Scene, Buffer, BufferOffset)
```

<a id="sym-1518319"></a>

## FValidationContext::RHIRayTraceDispatch

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1279 · function

```
void FValidationContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST · строки 1279–1285

```
1283 Вызывает SBT->ValidateStateForDispatch(Tracker)
1284 Вызывает RHIContext->RHIRayTraceDispatch(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, Width, Height)
```

<a id="sym-1518320"></a>

## FValidationContext::RHIRayTraceDispatchIndirect

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1287 · function

```
void FValidationContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 1287–1297

```
1291 Вызывает FValidationRHI::ValidateDispatchIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset)
1292 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::IndirectArgs)
1293 Вызывает Tracker->Assert(ArgumentBuffer->GetWholeResourceIdentity(), ERHIAccess::SRVCompute)
1295 Вызывает SBT->ValidateStateForDispatch(Tracker)
1296 Вызывает RHIContext->RHIRayTraceDispatchIndirect(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1518321"></a>

## FValidationContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1299 · function

```
void FValidationContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 1299–1303

```
1301 Вызывает SBT->SetBindingsOnShaderBindingTable(Pipeline, NumBindings, Bindings, BindingType)
1302 Вызывает RHIContext->RHISetBindingsOnShaderBindingTable(SBT, Pipeline, NumBindings, Bindings, BindingType)
```

<a id="sym-1518322"></a>

## FValidationContext::ValidateDispatch

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1305 · prototype

```
void FValidationContext::ValidateDispatch()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514446)

<a id="sym-1518323"></a>

## FValidationContext::ValidateDrawing

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1306 · prototype

```
void FValidationContext::ValidateDrawing()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514447)

<a id="sym-1518324"></a>

## FValidationContext::LinkToContext

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1310 · function

```
void FValidationContext::LinkToContext(IRHICommandContext * PlatformContext)
```

AST · строки 1310–1315

```
1312 Записывает в RHIContext значение PlatformContext
1313 Записывает в PlatformContext->WrappingContext значение this
1314 Записывает в PlatformContext->Tracker значение &State.TrackerInstance
```

<a id="sym-1518325"></a>

## FValidationContext::FState::Reset

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1334 · prototype

```
void FValidationContext::FState::Reset()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514448)

<a id="sym-1518326"></a>

## FValidationContext::ValidateDepthStencilForSetGraphicsPipelineState

Source/Runtime/RHI/Public/RHIValidationContext.h, строка 1340 · function

```
void FValidationContext::ValidateDepthStencilForSetGraphicsPipelineState(const FExclusiveDepthStencil & DSMode)
```

AST · строки 1340–1357

```
1342 Объявляет — FRHIRenderPassInfo::FDepthStencilEntry& DSV = State.RenderPassInfo.DepthStencilRenderTarget;
1345 Если (DSMode.IsUsingDepth())
1347   Вызывает checkf(DSV.ExclusiveDepthStencil.IsUsingDepth(), TEXT("Graphics PSO is using depth but it's not enabled on the RenderPass."))
1348   Вызывает checkf(DSMode.IsDepthRead() || DSV.ExclusiveDepthStencil.IsDepthWrite(), TEXT("Graphics PSO is writing to depth but RenderPass depth is ReadOnly."))
1352 Если (DSMode.IsUsingStencil())
1354   Вызывает checkf(DSV.ExclusiveDepthStencil.IsUsingStencil(), TEXT("Graphics PSO is using stencil but it's not enabled on the RenderPass."))
1355   Вызывает checkf(DSMode.IsStencilRead() || DSV.ExclusiveDepthStencil.IsStencilWrite(), TEXT("Graphics PSO is writing to stencil but RenderPass stencil is ReadOnly."))
```

<a id="sym-1518327"></a>

## FValidationTransientResourceAllocator::FValidationTransientResourceAllocator

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 12 · function

```
FValidationTransientResourceAllocator::FValidationTransientResourceAllocator(IRHITransientResourceAllocator * InRHIAllocator)
```

AST · строки 12–14

```
13 Инициализирует — : RHIAllocator(InRHIAllocator)
14 Пустое тело функции.
```

<a id="sym-1518328"></a>

## FValidationTransientResourceAllocator::~FValidationTransientResourceAllocator

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 16 · prototype

```
FValidationTransientResourceAllocator::~FValidationTransientResourceAllocator()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514533)

<a id="sym-1518329"></a>

## FValidationTransientResourceAllocator::SetCreateMode

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 19 · prototype

```
void FValidationTransientResourceAllocator::SetCreateMode(ERHITransientResourceCreateMode InCreateMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514534)

Комментарий исходника

```
Implementation of FRHITransientResourceAllocator interface
```

<a id="sym-1518330"></a>

## FValidationTransientResourceAllocator::SupportsResourceType

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 20 · function

```
bool FValidationTransientResourceAllocator::SupportsResourceType(ERHITransientResourceType InType) const
```

Возвращает результат RHIAllocator->SupportsResourceType с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает RHIAllocator->SupportsResourceType(InType)
```

<a id="sym-1518331"></a>

## FValidationTransientResourceAllocator::CreateTexture

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 21 · prototype

```
FRHITransientTexture * FValidationTransientResourceAllocator::CreateTexture(const FRHITextureCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514535)

<a id="sym-1518332"></a>

## FValidationTransientResourceAllocator::CreateBuffer

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 22 · prototype

```
FRHITransientBuffer * FValidationTransientResourceAllocator::CreateBuffer(const FRHIBufferCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514536)

<a id="sym-1518333"></a>

## FValidationTransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 23 · prototype

```
void FValidationTransientResourceAllocator::DeallocateMemory(FRHITransientTexture * InTexture,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514537)

<a id="sym-1518334"></a>

## FValidationTransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 24 · prototype

```
void FValidationTransientResourceAllocator::DeallocateMemory(FRHITransientBuffer * InBuffer,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514538)

<a id="sym-1518335"></a>

## FValidationTransientResourceAllocator::Flush

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 25 · prototype

```
void FValidationTransientResourceAllocator::Flush(FRHICommandListImmediate &,FRHITransientAllocationStats *)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514539)

<a id="sym-1518336"></a>

## FValidationTransientResourceAllocator::Release

Source/Runtime/RHI/Public/RHIValidationTransientResourceAllocator.h, строка 26 · prototype

```
void FValidationTransientResourceAllocator::Release(FRHICommandListImmediate &)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514541)

<a id="sym-1518337"></a>

## FValidationRHIUtils::ValidateCopyTexture

Source/Runtime/RHI/Public/RHIValidationUtils.h, строка 15 · function

```
void FValidationRHIUtils::ValidateCopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 15–51

```
17 Вызывает check(SourceTexture)
18 Вызывает check(DestTexture)
20 Объявляет — const EPixelFormat SrcFormat = SourceTexture->GetFormat();
21 Объявляет — const EPixelFormat DstFormat = DestTexture->GetFormat();
22 Объявляет — const bool bIsSrcBlockCompressed = GPixelFormats[SrcFormat].BlockSizeX > 1;
23 Объявляет — const bool bIsDstBlockCompressed = GPixelFormats[DstFormat].BlockSizeX > 1;
24 Объявляет — const int32 SrcBlockBytes = GPixelFormats[SrcFormat].BlockBytes;
25 Объявляет — const int32 DstBlockBytes = GPixelFormats[DstFormat].BlockBytes;
26 Объявляет — const bool bValidCopyFormats = (SrcFormat == DstFormat) || (!bIsSrcBlockCompressed && bIsDstBlockCompressed && SrcBlockBytes == DstBlockBytes);
28 Вызывает checkf(bValidCopyFormats, TEXT("Some RHIs do not support this format conversion by the GPU for transfer operations!"))
30 Объявляет — FIntVector SrcSize = SourceTexture->GetMipDimensions(CopyInfo.SourceMipIndex);
31 Объявляет — FIntVector DestSize = DestTexture->GetMipDimensions(CopyInfo.DestMipIndex);
32 Объявляет — FIntVector CopySize = CopyInfo.Size;
33 Если (CopySize == FIntVector::ZeroValue)
35   Записывает в CopySize значение SrcSize
38 Вызывает checkf(CopySize.X <= DestSize.X && CopySize.Y <= DestSize.Y, TEXT("Some RHIs can't perform scaling operations [%dx%d to %dx%d] during copies!"), SrcSize.X, SrcSize.Y, DestSize.X, DestSize.Y)
40 Вызывает check(CopyInfo.SourcePosition.X >= 0 && CopyInfo.SourcePosition.Y >= 0 && CopyInfo.SourcePosition.Z >= 0)
41 Вызывает check(CopyInfo.SourcePosition.X + CopySize.X <= SrcSize.X && CopyInfo.SourcePosition.Y + CopySize.Y <= SrcSize.Y)
43 Вызывает check(CopyInfo.DestPosition.X >= 0 && CopyInfo.DestPosition.Y >= 0 && CopyInfo.DestPosition.Z >= 0)
44 Вызывает check(CopyInfo.DestPosition.X + CopySize.X <= DestSize.X && CopyInfo.DestPosition.Y + CopySize.Y <= DestSize.Y)
46 Если (SourceTexture->GetTexture3D() && DestTexture->GetTexture3D())
48   Вызывает check(CopyInfo.SourcePosition.Z + CopySize.Z <= SrcSize.Z)
49   Вызывает check(CopyInfo.DestPosition.Z + CopySize.Z <= DestSize.Z)
```

<a id="sym-1518338"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RenderTracing.h, строка 42 · prototype

```
ENUM_CLASS_FLAGS(ERenderTracingChannels)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1518339"></a>

## RenderTracing::Initialize

Source/Runtime/RHI/Public/RenderTracing.h, строка 48 · prototype

```
void RenderTracing::Initialize()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514545)

<a id="sym-1518340"></a>

## RenderTracing::IsEnabled

Source/Runtime/RHI/Public/RenderTracing.h, строка 50 · prototype

```
bool RenderTracing::IsEnabled(ERenderTracingChannels ChannelMask)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514546)

<a id="sym-1518341"></a>

## IRHITestModule::RunAllTests

Source/Runtime/RHI/Public/Tests/RHIUnitTests.h, строка 10 · prototype

```
void IRHITestModule::RunAllTests()
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518342"></a>

## IDXGISwapchainProvider::GetModularFeatureName

Source/Runtime/RHI/Public/Windows/IDXGISwapchainProvider.h, строка 19 · function

```
FName IDXGISwapchainProvider::GetModularFeatureName()
```

AST · строки 19–23

```
21 Объявляет — static FName FeatureName("DXGISwapchainProvider");
22 Возвращает FeatureName
```

<a id="sym-1518343"></a>

## IDXGISwapchainProvider::SupportsRHI

Source/Runtime/RHI/Public/Windows/IDXGISwapchainProvider.h, строка 25 · prototype

```
bool IDXGISwapchainProvider::SupportsRHI(ERHIInterfaceType RHIType) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518344"></a>

## IDXGISwapchainProvider::GetProviderName

Source/Runtime/RHI/Public/Windows/IDXGISwapchainProvider.h, строка 27 · prototype

```
const TCHAR * IDXGISwapchainProvider::GetProviderName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518345"></a>

## IDXGISwapchainProvider::CreateSwapChainForHwnd

Source/Runtime/RHI/Public/Windows/IDXGISwapchainProvider.h, строка 29 · prototype

```
HRESULT IDXGISwapchainProvider::CreateSwapChainForHwnd(IDXGIFactory2 * pFactory,IUnknown * pDevice,HWND hWnd,const DXGI_SWAP_CHAIN_DESC1 * pDesc,const DXGI_SWAP_CHAIN_FULLSCREEN_DESC * pFulScreenDesc,IDXGIOutput * pRestrictToOutput,IDXGISwapChain1 ** ppSwapChain)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518346"></a>

## IDXGISwapchainProvider::CreateSwapChain

Source/Runtime/RHI/Public/Windows/IDXGISwapchainProvider.h, строка 30 · prototype

```
HRESULT IDXGISwapchainProvider::CreateSwapChain(IDXGIFactory * pFactory,IUnknown * pDevice,DXGI_SWAP_CHAIN_DESC * pDesc,IDXGISwapChain ** ppSwapChain)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518347"></a>

## UE::DXGIUtilities::GetFormatString

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 30 · prototype

```
const TCHAR * UE::DXGIUtilities::GetFormatString(DXGI_FORMAT Format)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518442)

<a id="sym-1518348"></a>

## UE::DXGIUtilities::GetD3DMemoryStats

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 31 · prototype

```
HRESULT UE::DXGIUtilities::GetD3DMemoryStats(IDXGIAdapter * Adapter,FRHIMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518443)

<a id="sym-1518349"></a>

## UE::DXGIUtilities::FindSharedResourceFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 33 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindSharedResourceFormat(DXGI_FORMAT InFormat,bool bSRGB)
```

AST · строки 33–83

```
35 Если (bSRGB)
37   Выбор ветви — switch (InFormat)
39     Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
39       Возвращает DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
40     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
40       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
41     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
41       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
42     Ветка DXGI_FORMAT_BC1_TYPELESS
42       Возвращает DXGI_FORMAT_BC1_UNORM_SRGB
43     Ветка DXGI_FORMAT_BC2_TYPELESS
43       Возвращает DXGI_FORMAT_BC2_UNORM_SRGB
44     Ветка DXGI_FORMAT_BC3_TYPELESS
44       Возвращает DXGI_FORMAT_BC3_UNORM_SRGB
45     Ветка DXGI_FORMAT_BC7_TYPELESS
45       Возвращает DXGI_FORMAT_BC7_UNORM_SRGB
46   Операция — ;
48 Иначе
50   Выбор ветви — switch (InFormat)
52     Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
52       Возвращает DXGI_FORMAT_B8G8R8X8_UNORM
53     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
53       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
54     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
54       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
55     Ветка DXGI_FORMAT_BC1_TYPELESS
55       Возвращает DXGI_FORMAT_BC1_UNORM
56     Ветка DXGI_FORMAT_BC2_TYPELESS
56       Возвращает DXGI_FORMAT_BC2_UNORM
57     Ветка DXGI_FORMAT_BC3_TYPELESS
57       Возвращает DXGI_FORMAT_BC3_UNORM
58     Ветка DXGI_FORMAT_BC7_TYPELESS
58       Возвращает DXGI_FORMAT_BC7_UNORM
59   Операция — ;
62 Выбор ветви — switch (InFormat)
64   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
64     Возвращает DXGI_FORMAT_R32G32B32A32_UINT
65   Ветка DXGI_FORMAT_R32G32B32_TYPELESS
65     Возвращает DXGI_FORMAT_R32G32B32_UINT
66   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
66     Возвращает DXGI_FORMAT_R16G16B16A16_UNORM
67   Ветка DXGI_FORMAT_R32G32_TYPELESS
67     Возвращает DXGI_FORMAT_R32G32_UINT
68   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
68     Возвращает DXGI_FORMAT_R10G10B10A2_UNORM
69   Ветка DXGI_FORMAT_R16G16_TYPELESS
69     Возвращает DXGI_FORMAT_R16G16_UNORM
70   Ветка DXGI_FORMAT_R8G8_TYPELESS
70     Возвращает DXGI_FORMAT_R8G8_UNORM
71   Ветка DXGI_FORMAT_R8_TYPELESS
71     Возвращает DXGI_FORMAT_R8_UNORM
73   Ветка DXGI_FORMAT_BC4_TYPELESS
73     Возвращает DXGI_FORMAT_BC4_UNORM
74   Ветка DXGI_FORMAT_BC5_TYPELESS
74     Возвращает DXGI_FORMAT_BC5_UNORM
75   Ветка DXGI_FORMAT_R24G8_TYPELESS
75     Возвращает DXGI_FORMAT_R24_UNORM_X8_TYPELESS
76   Ветка DXGI_FORMAT_R32_TYPELESS
76     Возвращает DXGI_FORMAT_R32_FLOAT
77   Ветка DXGI_FORMAT_R16_TYPELESS
77     Возвращает DXGI_FORMAT_R16_UNORM
79   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
79     Возвращает DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
82 Возвращает InFormat
```

<a id="sym-1518350"></a>

## UE::DXGIUtilities::FindShaderResourceFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 86 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindShaderResourceFormat(DXGI_FORMAT InFormat,bool bSRGB)
```

AST · строки 86–120

```
88 Если (bSRGB)
90   Выбор ветви — switch (InFormat)
92     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
92       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
93     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
93       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
94     Ветка DXGI_FORMAT_BC1_TYPELESS
94       Возвращает DXGI_FORMAT_BC1_UNORM_SRGB
95     Ветка DXGI_FORMAT_BC2_TYPELESS
95       Возвращает DXGI_FORMAT_BC2_UNORM_SRGB
96     Ветка DXGI_FORMAT_BC3_TYPELESS
96       Возвращает DXGI_FORMAT_BC3_UNORM_SRGB
97     Ветка DXGI_FORMAT_BC7_TYPELESS
97       Возвращает DXGI_FORMAT_BC7_UNORM_SRGB
98   Операция — ;
100 Иначе
102   Выбор ветви — switch (InFormat)
104     Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
104       Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
105     Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
105       Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
106     Ветка DXGI_FORMAT_BC1_TYPELESS
106       Возвращает DXGI_FORMAT_BC1_UNORM
107     Ветка DXGI_FORMAT_BC2_TYPELESS
107       Возвращает DXGI_FORMAT_BC2_UNORM
108     Ветка DXGI_FORMAT_BC3_TYPELESS
108       Возвращает DXGI_FORMAT_BC3_UNORM
109     Ветка DXGI_FORMAT_BC7_TYPELESS
109       Возвращает DXGI_FORMAT_BC7_UNORM
110   Операция — ;
112 Выбор ветви — switch (InFormat)
114   Ветка DXGI_FORMAT_R24G8_TYPELESS
114     Возвращает DXGI_FORMAT_R24_UNORM_X8_TYPELESS
115   Ветка DXGI_FORMAT_R32_TYPELESS
115     Возвращает DXGI_FORMAT_R32_FLOAT
116   Ветка DXGI_FORMAT_R16_TYPELESS
116     Возвращает DXGI_FORMAT_R16_UNORM
117   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
117     Возвращает DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
119 Возвращает InFormat
```

<a id="sym-1518351"></a>

## UE::DXGIUtilities::FindDepthStencilResourceFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 122 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindDepthStencilResourceFormat(DXGI_FORMAT InFormat)
```

AST · строки 122–131

```
124 Выбор ветви — switch (InFormat)
126   Ветка DXGI_FORMAT_R32_FLOAT
126     Возвращает DXGI_FORMAT_R32_TYPELESS
127   Ветка DXGI_FORMAT_R16_FLOAT
127     Возвращает DXGI_FORMAT_R16_TYPELESS
130 Возвращает InFormat
```

<a id="sym-1518352"></a>

## UE::DXGIUtilities::GetPlatformTextureResourceFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 133 · function

```
DXGI_FORMAT UE::DXGIUtilities::GetPlatformTextureResourceFormat(DXGI_FORMAT InFormat,ETextureCreateFlags InFlags)
```

AST · строки 133–146

```
136 Если (EnumHasAnyFlags(InFlags, ETextureCreateFlags::Shared))
138   Возвращает FindSharedResourceFormat(InFormat, EnumHasAnyFlags(InFlags, ETextureCreateFlags::SRGB))
140 Если (EnumHasAnyFlags(InFlags, ETextureCreateFlags::DepthStencilTargetable))
142   Возвращает FindDepthStencilResourceFormat(InFormat)
145 Возвращает InFormat
```

<a id="sym-1518353"></a>

## UE::DXGIUtilities::GetPlatformTextureResourceFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 148 · function

```
DXGI_FORMAT UE::DXGIUtilities::GetPlatformTextureResourceFormat(EPixelFormat InPixelFormat,ETextureCreateFlags InFlags)
```

AST · строки 148–151

```
150 Возвращает GetPlatformTextureResourceFormat((DXGI_FORMAT)GPixelFormats[InPixelFormat].PlatformFormat, InFlags)
```

<a id="sym-1518354"></a>

## UE::DXGIUtilities::FindUnorderedAccessFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 154 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindUnorderedAccessFormat(DXGI_FORMAT InFormat)
```

AST · строки 154–163

```
156 Выбор ветви — switch (InFormat)
158   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
158     Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
159   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
159     Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
160   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
160     Возвращает DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
162 Возвращает InFormat
```

<a id="sym-1518355"></a>

## UE::DXGIUtilities::FindDepthStencilFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 166 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindDepthStencilFormat(DXGI_FORMAT InFormat)
```

AST · строки 166–176

```
168 Выбор ветви — switch (InFormat)
170   Ветка DXGI_FORMAT_R24G8_TYPELESS
170     Возвращает DXGI_FORMAT_D24_UNORM_S8_UINT
171   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
171     Возвращает DXGI_FORMAT_D32_FLOAT_S8X24_UINT
172   Ветка DXGI_FORMAT_R32_TYPELESS
172     Возвращает DXGI_FORMAT_D32_FLOAT
173   Ветка DXGI_FORMAT_R16_TYPELESS
173     Возвращает DXGI_FORMAT_D16_UNORM
174 Операция — ;
175 Возвращает InFormat
```

<a id="sym-1518356"></a>

## UE::DXGIUtilities::FindDepthStencilParentDXGIFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 179 · function

```
DXGI_FORMAT UE::DXGIUtilities::FindDepthStencilParentDXGIFormat(DXGI_FORMAT InFormat)
```

AST · строки 179–193

```
181 Выбор ветви — switch (InFormat)
183   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
183     Возвращает DXGI_FORMAT_R24G8_TYPELESS
184   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
184     Возвращает DXGI_FORMAT_R24G8_TYPELESS
186   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
186     Возвращает DXGI_FORMAT_R32G8X24_TYPELESS
187   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
187     Возвращает DXGI_FORMAT_R32G8X24_TYPELESS
189   Ветка DXGI_FORMAT_D32_FLOAT
189     Возвращает DXGI_FORMAT_R32_TYPELESS
190   Ветка DXGI_FORMAT_D16_UNORM
190     Возвращает DXGI_FORMAT_R16_TYPELESS
191 Операция — ;
192 Возвращает InFormat
```

<a id="sym-1518357"></a>

## UE::DXGIUtilities::HasStencilBits

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 199 · function

```
bool UE::DXGIUtilities::HasStencilBits(DXGI_FORMAT InFormat)
```

AST · строки 199–208

```
201 Выбор ветви — switch (InFormat)
203   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
204   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
205     Возвращает true
206 Операция — ;
207 Возвращает false
```

<a id="sym-1518358"></a>

## UE::DXGIUtilities::IsBlockCompressedFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 210 · function

```
bool UE::DXGIUtilities::IsBlockCompressedFormat(DXGI_FORMAT Format)
```

AST · строки 210–215

```
213 Возвращает (Format >= DXGI_FORMAT_BC1_TYPELESS && Format <= DXGI_FORMAT_BC5_SNORM) || (Format >= DXGI_FORMAT_BC6H_TYPELESS && Format <= DXGI_FORMAT_BC7_UNORM_SRGB)
```

<a id="sym-1518359"></a>

## UE::DXGIUtilities::GetPlaneSliceFromViewFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 217 · function

```
uint8 UE::DXGIUtilities::GetPlaneSliceFromViewFormat(DXGI_FORMAT ResourceFormat,DXGI_FORMAT ViewFormat)
```

AST · строки 217–256

```
220 Выбор ветви — switch (FindDepthStencilParentDXGIFormat(ResourceFormat))
222   Ветка DXGI_FORMAT_R24G8_TYPELESS
223     Выбор ветви — switch (ViewFormat)
225       Ветка DXGI_FORMAT_R24_UNORM_X8_TYPELESS
225         Возвращает 0
226       Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
226         Возвращает 1
228     Выходит из ближайшего цикла или switch — break;
230   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
231     Выбор ветви — switch (ViewFormat)
233       Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
233         Возвращает 0
234       Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
234         Возвращает 1
236     Выходит из ближайшего цикла или switch — break;
238   Ветка DXGI_FORMAT_NV12
239     Выбор ветви — switch (ViewFormat)
241       Ветка DXGI_FORMAT_R8_UNORM
241         Возвращает 0
242       Ветка DXGI_FORMAT_R8G8_UNORM
242         Возвращает 1
244     Выходит из ближайшего цикла или switch — break;
246   Ветка DXGI_FORMAT_P010
247     Выбор ветви — switch (ViewFormat)
249       Ветка DXGI_FORMAT_R16_UNORM
249         Возвращает 0
250       Ветка DXGI_FORMAT_R16G16_UNORM
250         Возвращает 1
252     Выходит из ближайшего цикла или switch — break;
255 Возвращает 0
```

<a id="sym-1518360"></a>

## UE::DXGIUtilities::GetPlaneCount

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 258 · function

```
uint8 UE::DXGIUtilities::GetPlaneCount(DXGI_FORMAT Format)
```

AST · строки 258–269

```
261 Выбор ветви — switch (FindDepthStencilParentDXGIFormat(Format))
263   Ветка DXGI_FORMAT_R24G8_TYPELESS
264   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
265     Возвращает 2
266   Ветка default
267     Возвращает 1
```

<a id="sym-1518361"></a>

## UE::DXGIUtilities::GetWidthAlignment

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 271 · function

```
uint32 UE::DXGIUtilities::GetWidthAlignment(DXGI_FORMAT Format)
```

AST · строки 271–309

```
273 Выбор ветви — switch (Format)
275   Ветка DXGI_FORMAT_R8G8_B8G8_UNORM
275     Возвращает 2
276   Ветка DXGI_FORMAT_G8R8_G8B8_UNORM
276     Возвращает 2
277   Ветка DXGI_FORMAT_NV12
277     Возвращает 2
278   Ветка DXGI_FORMAT_P010
278     Возвращает 2
279   Ветка DXGI_FORMAT_P016
279     Возвращает 2
280   Ветка DXGI_FORMAT_420_OPAQUE
280     Возвращает 2
281   Ветка DXGI_FORMAT_YUY2
281     Возвращает 2
282   Ветка DXGI_FORMAT_Y210
282     Возвращает 2
283   Ветка DXGI_FORMAT_Y216
283     Возвращает 2
284   Ветка DXGI_FORMAT_BC1_TYPELESS
284     Возвращает 4
285   Ветка DXGI_FORMAT_BC1_UNORM
285     Возвращает 4
286   Ветка DXGI_FORMAT_BC1_UNORM_SRGB
286     Возвращает 4
287   Ветка DXGI_FORMAT_BC2_TYPELESS
287     Возвращает 4
288   Ветка DXGI_FORMAT_BC2_UNORM
288     Возвращает 4
289   Ветка DXGI_FORMAT_BC2_UNORM_SRGB
289     Возвращает 4
290   Ветка DXGI_FORMAT_BC3_TYPELESS
290     Возвращает 4
291   Ветка DXGI_FORMAT_BC3_UNORM
291     Возвращает 4
292   Ветка DXGI_FORMAT_BC3_UNORM_SRGB
292     Возвращает 4
293   Ветка DXGI_FORMAT_BC4_TYPELESS
293     Возвращает 4
294   Ветка DXGI_FORMAT_BC4_UNORM
294     Возвращает 4
295   Ветка DXGI_FORMAT_BC4_SNORM
295     Возвращает 4
296   Ветка DXGI_FORMAT_BC5_TYPELESS
296     Возвращает 4
297   Ветка DXGI_FORMAT_BC5_UNORM
297     Возвращает 4
298   Ветка DXGI_FORMAT_BC5_SNORM
298     Возвращает 4
299   Ветка DXGI_FORMAT_BC6H_TYPELESS
299     Возвращает 4
300   Ветка DXGI_FORMAT_BC6H_UF16
300     Возвращает 4
301   Ветка DXGI_FORMAT_BC6H_SF16
301     Возвращает 4
302   Ветка DXGI_FORMAT_BC7_TYPELESS
302     Возвращает 4
303   Ветка DXGI_FORMAT_BC7_UNORM
303     Возвращает 4
304   Ветка DXGI_FORMAT_BC7_UNORM_SRGB
304     Возвращает 4
305   Ветка DXGI_FORMAT_NV11
305     Возвращает 4
306   Ветка DXGI_FORMAT_R1_UNORM
306     Возвращает 8
307   Ветка default
307     Возвращает 1
```

<a id="sym-1518362"></a>

## UE::DXGIUtilities::GetHeightAlignment

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 311 · function

```
uint32 UE::DXGIUtilities::GetHeightAlignment(DXGI_FORMAT Format)
```

AST · строки 311–342

```
313 Выбор ветви — switch (Format)
315   Ветка DXGI_FORMAT_NV12
315     Возвращает 2
316   Ветка DXGI_FORMAT_P010
316     Возвращает 2
317   Ветка DXGI_FORMAT_P016
317     Возвращает 2
318   Ветка DXGI_FORMAT_420_OPAQUE
318     Возвращает 2
319   Ветка DXGI_FORMAT_BC1_TYPELESS
319     Возвращает 4
320   Ветка DXGI_FORMAT_BC1_UNORM
320     Возвращает 4
321   Ветка DXGI_FORMAT_BC1_UNORM_SRGB
321     Возвращает 4
322   Ветка DXGI_FORMAT_BC2_TYPELESS
322     Возвращает 4
323   Ветка DXGI_FORMAT_BC2_UNORM
323     Возвращает 4
324   Ветка DXGI_FORMAT_BC2_UNORM_SRGB
324     Возвращает 4
325   Ветка DXGI_FORMAT_BC3_TYPELESS
325     Возвращает 4
326   Ветка DXGI_FORMAT_BC3_UNORM
326     Возвращает 4
327   Ветка DXGI_FORMAT_BC3_UNORM_SRGB
327     Возвращает 4
328   Ветка DXGI_FORMAT_BC4_TYPELESS
328     Возвращает 4
329   Ветка DXGI_FORMAT_BC4_UNORM
329     Возвращает 4
330   Ветка DXGI_FORMAT_BC4_SNORM
330     Возвращает 4
331   Ветка DXGI_FORMAT_BC5_TYPELESS
331     Возвращает 4
332   Ветка DXGI_FORMAT_BC5_UNORM
332     Возвращает 4
333   Ветка DXGI_FORMAT_BC5_SNORM
333     Возвращает 4
334   Ветка DXGI_FORMAT_BC6H_TYPELESS
334     Возвращает 4
335   Ветка DXGI_FORMAT_BC6H_UF16
335     Возвращает 4
336   Ветка DXGI_FORMAT_BC6H_SF16
336     Возвращает 4
337   Ветка DXGI_FORMAT_BC7_TYPELESS
337     Возвращает 4
338   Ветка DXGI_FORMAT_BC7_UNORM
338     Возвращает 4
339   Ветка DXGI_FORMAT_BC7_UNORM_SRGB
339     Возвращает 4
340   Ветка default
340     Возвращает 1
```

<a id="sym-1518363"></a>

## UE::DXGIUtilities::GetFormatSizeInBits

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 344 · function

```
uint32 UE::DXGIUtilities::GetFormatSizeInBits(DXGI_FORMAT Format)
```

AST · строки 344–476

```
346 Выбор ветви — switch (Format)
348   Ветка default
348     Вызывает checkNoEntry()
348     Операция — [[fallthrough]];
349   Ветка DXGI_FORMAT_UNKNOWN
350     Возвращает 0
352   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
353   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
354   Ветка DXGI_FORMAT_R32G32B32A32_UINT
355   Ветка DXGI_FORMAT_R32G32B32A32_SINT
356   Ветка DXGI_FORMAT_BC2_TYPELESS
357   Ветка DXGI_FORMAT_BC2_UNORM
358   Ветка DXGI_FORMAT_BC2_UNORM_SRGB
359   Ветка DXGI_FORMAT_BC3_TYPELESS
360   Ветка DXGI_FORMAT_BC3_UNORM
361   Ветка DXGI_FORMAT_BC3_UNORM_SRGB
362   Ветка DXGI_FORMAT_BC5_TYPELESS
363   Ветка DXGI_FORMAT_BC5_UNORM
364   Ветка DXGI_FORMAT_BC5_SNORM
365   Ветка DXGI_FORMAT_BC6H_TYPELESS
366   Ветка DXGI_FORMAT_BC6H_UF16
367   Ветка DXGI_FORMAT_BC6H_SF16
368   Ветка DXGI_FORMAT_BC7_TYPELESS
369   Ветка DXGI_FORMAT_BC7_UNORM
370   Ветка DXGI_FORMAT_BC7_UNORM_SRGB
371     Возвращает 128
373   Ветка DXGI_FORMAT_R32G32B32_TYPELESS
374   Ветка DXGI_FORMAT_R32G32B32_FLOAT
375   Ветка DXGI_FORMAT_R32G32B32_UINT
376   Ветка DXGI_FORMAT_R32G32B32_SINT
377     Возвращает 96
379   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
380   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
381   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
382   Ветка DXGI_FORMAT_R16G16B16A16_UINT
383   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
384   Ветка DXGI_FORMAT_R16G16B16A16_SINT
385   Ветка DXGI_FORMAT_R32G32_TYPELESS
386   Ветка DXGI_FORMAT_R32G32_FLOAT
387   Ветка DXGI_FORMAT_R32G32_UINT
388   Ветка DXGI_FORMAT_R32G32_SINT
389   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
390   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
391   Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
392   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
393   Ветка DXGI_FORMAT_BC1_TYPELESS
394   Ветка DXGI_FORMAT_BC1_UNORM
395   Ветка DXGI_FORMAT_BC1_UNORM_SRGB
396   Ветка DXGI_FORMAT_BC4_TYPELESS
397   Ветка DXGI_FORMAT_BC4_UNORM
398   Ветка DXGI_FORMAT_BC4_SNORM
399   Ветка DXGI_FORMAT_Y416
400   Ветка DXGI_FORMAT_Y210
401   Ветка DXGI_FORMAT_Y216
402     Возвращает 64
404   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
405   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
406   Ветка DXGI_FORMAT_R10G10B10A2_UINT
407   Ветка DXGI_FORMAT_R11G11B10_FLOAT
408   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
409   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
410   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
411   Ветка DXGI_FORMAT_R8G8B8A8_UINT
412   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
413   Ветка DXGI_FORMAT_R8G8B8A8_SINT
414   Ветка DXGI_FORMAT_R16G16_TYPELESS
415   Ветка DXGI_FORMAT_R16G16_FLOAT
416   Ветка DXGI_FORMAT_R16G16_UNORM
417   Ветка DXGI_FORMAT_R16G16_UINT
418   Ветка DXGI_FORMAT_R16G16_SNORM
419   Ветка DXGI_FORMAT_R16G16_SINT
420   Ветка DXGI_FORMAT_R32_TYPELESS
421   Ветка DXGI_FORMAT_D32_FLOAT
422   Ветка DXGI_FORMAT_R32_FLOAT
423   Ветка DXGI_FORMAT_R32_UINT
424   Ветка DXGI_FORMAT_R32_SINT
425   Ветка DXGI_FORMAT_R24G8_TYPELESS
426   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
427   Ветка DXGI_FORMAT_R24_UNORM_X8_TYPELESS
428   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
429   Ветка DXGI_FORMAT_R9G9B9E5_SHAREDEXP
430   Ветка DXGI_FORMAT_R8G8_B8G8_UNORM
431   Ветка DXGI_FORMAT_G8R8_G8B8_UNORM
432   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
433   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
434   Ветка DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM
435   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
436   Ветка DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
437   Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
438   Ветка DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
439   Ветка DXGI_FORMAT_AYUV
440   Ветка DXGI_FORMAT_Y410
441   Ветка DXGI_FORMAT_P010
442   Ветка DXGI_FORMAT_P016
443   Ветка DXGI_FORMAT_YUY2
444     Возвращает 32
446   Ветка DXGI_FORMAT_R8G8_TYPELESS
447   Ветка DXGI_FORMAT_R8G8_UNORM
448   Ветка DXGI_FORMAT_R8G8_UINT
449   Ветка DXGI_FORMAT_R8G8_SNORM
450   Ветка DXGI_FORMAT_R8G8_SINT
451   Ветка DXGI_FORMAT_R16_TYPELESS
452   Ветка DXGI_FORMAT_R16_FLOAT
453   Ветка DXGI_FORMAT_D16_UNORM
454   Ветка DXGI_FORMAT_R16_UNORM
455   Ветка DXGI_FORMAT_R16_UINT
456   Ветка DXGI_FORMAT_R16_SNORM
457   Ветка DXGI_FORMAT_R16_SINT
458   Ветка DXGI_FORMAT_B5G6R5_UNORM
459   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
460   Ветка DXGI_FORMAT_B4G4R4A4_UNORM
461   Ветка DXGI_FORMAT_NV12
462   Ветка DXGI_FORMAT_NV11
463     Возвращает 16
465   Ветка DXGI_FORMAT_R8_TYPELESS
466   Ветка DXGI_FORMAT_R8_UNORM
467   Ветка DXGI_FORMAT_R8_UINT
468   Ветка DXGI_FORMAT_R8_SNORM
469   Ветка DXGI_FORMAT_R8_SINT
470   Ветка DXGI_FORMAT_A8_UNORM
471     Возвращает 8
473   Ветка DXGI_FORMAT_R1_UNORM
474     Возвращает 1
```

<a id="sym-1518364"></a>

## UE::DXGIUtilities::GetFormatSizeInBytes

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 478 · function

```
uint32 UE::DXGIUtilities::GetFormatSizeInBytes(DXGI_FORMAT Format)
```

AST · строки 478–481

```
480 Возвращает GetFormatSizeInBits(Format) / 8
```

<a id="sym-1518365"></a>

## UE::DXGIUtilities::GetSwapChainFormat

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 483 · function

```
DXGI_FORMAT UE::DXGIUtilities::GetSwapChainFormat(EPixelFormat PixelFormat)
```

AST · строки 483–496

```
485 Объявляет — DXGI_FORMAT DXFormat = static_cast<DXGI_FORMAT>(GPixelFormats[PixelFormat].PlatformFormat);
486 Выбор ветви — switch (DXFormat)
488   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
488     Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
489   Ветка DXGI_FORMAT_BC1_TYPELESS
489     Возвращает DXGI_FORMAT_BC1_UNORM
490   Ветка DXGI_FORMAT_BC2_TYPELESS
490     Возвращает DXGI_FORMAT_BC2_UNORM
491   Ветка DXGI_FORMAT_BC3_TYPELESS
491     Возвращает DXGI_FORMAT_BC3_UNORM
492   Ветка DXGI_FORMAT_R16_TYPELESS
492     Возвращает DXGI_FORMAT_R16_UNORM
493   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
493     Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
494   Ветка default
494     Возвращает DXFormat
```

<a id="sym-1518366"></a>

## FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 508 · prototype

```
FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable(const FRHIFrameFlipStatTrackingRunnable &)
```

Явное объявление · строки 508–508

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518367"></a>

## FRHIFrameFlipStatTrackingRunnable::operator =

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 509 · prototype

```
FRHIFrameFlipStatTrackingRunnable & FRHIFrameFlipStatTrackingRunnable::operator =(const FRHIFrameFlipStatTrackingRunnable &)
```

Явное объявление · строки 509–509

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1518368"></a>

## FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 510 · prototype

```
FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable(FRHIFrameFlipStatTrackingRunnable &&)
```

Явное объявление · строки 510–510

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518369"></a>

## FRHIFrameFlipStatTrackingRunnable::operator =

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 511 · prototype

```
FRHIFrameFlipStatTrackingRunnable & FRHIFrameFlipStatTrackingRunnable::operator =(FRHIFrameFlipStatTrackingRunnable &&)
```

Явное объявление · строки 511–511

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1518370"></a>

## FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 513 · prototype

```
FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable(TRefCountPtr<IDXGISwapChain1> InSwapChain1)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518446)

<a id="sym-1518371"></a>

## FRHIFrameFlipStatTrackingRunnable::~FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 514 · prototype

```
FRHIFrameFlipStatTrackingRunnable::~FRHIFrameFlipStatTrackingRunnable()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518447)

<a id="sym-1518372"></a>

## FRHIFrameFlipStatTrackingRunnable::Run

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 516 · prototype

```
uint32 FRHIFrameFlipStatTrackingRunnable::Run()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518450)

<a id="sym-1518373"></a>

## FRHIFrameFlipStatTrackingRunnable::Stop

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 517 · prototype

```
void FRHIFrameFlipStatTrackingRunnable::Stop()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518451)

<a id="sym-1518374"></a>

## FRHIFrameFlipStatTrackingRunnable::StartThread

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 519 · prototype

```
void FRHIFrameFlipStatTrackingRunnable::StartThread()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518448)

<a id="sym-1518375"></a>

## FRHIFrameFlipStatTrackingRunnable::StopThread

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 520 · prototype

```
void FRHIFrameFlipStatTrackingRunnable::StopThread()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518449)

<a id="sym-1518376"></a>

## FRHIFrameFlipStatTrackingRunnable::Create

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 525 · prototype

```
void FRHIFrameFlipStatTrackingRunnable::Create(TRefCountPtr<IDXGISwapChain1> InSwapChain1)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518444)

Комментарий исходника

```
Refcounted process-wide singleton. First Create spins up the tracker thread; the matching final Release tears it down.
One tracker is sufficient because RHIFrameInfoSetVsyncDetails is a global sink, and WaitForVBlank fires per monitor vblank regardless of swap chain count.
```

<a id="sym-1518377"></a>

## FRHIFrameFlipStatTrackingRunnable::Release

Source/Runtime/RHICore/Internal/DXGIUtilities.h, строка 526 · prototype

```
void FRHIFrameFlipStatTrackingRunnable::Release()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518445)

<a id="sym-1518378"></a>

## UE::RHICore::FDefaultBufferInitializer::__anon43bebdff0102

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 19 · function

```
UE::RHICore::FDefaultBufferInitializer::__anon43bebdff0102(FRHICommandListBase&)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [Buffer = TRefCountPtr<FRHIBuffer>(Buffer)]
20 Возвращает MoveTemp(Buffer)
```

<a id="sym-1518379"></a>

## UE::RHICore::FDefaultBufferInitializer::FDefaultBufferInitializer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 16 · function

```
UE::RHICore::FDefaultBufferInitializer::FDefaultBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,void * InWritableData,uint64 InWritableSize)
```

AST · строки 16–24

```
17 Инициализирует — : FRHIBufferInitializer(RHICmdList, Buffer, InWritableData, InWritableSize, [Buffer = TRefCountPtr<FRHIBuffer>(Buffer)](FRHICommandListBase&) mutable { return MoveTemp(Buffer); } )
23 Пустое тело функции.
```

<a id="sym-1518380"></a>

## UE::RHICore::FDefaultBufferInitializer::FDefaultBufferInitializer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 26 · function

```
UE::RHICore::FDefaultBufferInitializer::FDefaultBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 26–29

```
27 Инициализирует — : FDefaultBufferInitializer(RHICmdList, Buffer, nullptr, 0)
28 Пустое тело функции.
```

<a id="sym-1518381"></a>

## UE::RHICore::FLockBufferInitializer::__anon43bebdff0202

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 42 · function

```
UE::RHICore::FLockBufferInitializer::__anon43bebdff0202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [Buffer = TRefCountPtr<FRHIBuffer>(Buffer)]
43 Вызывает RHICmdList.UnlockBuffer(Buffer)
44 Возвращает MoveTemp(Buffer)
```

<a id="sym-1518382"></a>

## UE::RHICore::FLockBufferInitializer::FLockBufferInitializer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 35 · function

```
UE::RHICore::FLockBufferInitializer::FLockBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 35–47

```
36 Инициализирует — : FRHIBufferInitializer( RHICmdList, Buffer, RHICmdList.LockBuffer(Buffer, 0, Buffer->GetDesc().Size, RLM_WriteOnly), Buffer->GetDesc().Size, [Buffer = TRefCountPtr<FRHIBuffer>(Buffer)](FRHICommandListBase& RHICmdList) mutable { RHICmdList.UnlockBuffer(Buffer); return MoveTemp(Buffer); })
46 Пустое тело функции.
```

<a id="sym-1518383"></a>

## UE::RHICore::FCustomBufferInitializer::FCustomBufferInitializer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 53 · function

```
UE::RHICore::FCustomBufferInitializer::FCustomBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,void * InWritableData,uint64 InWritableSize,FFinalizeCallback && Func)
```

AST · строки 53–56

```
54 Инициализирует — : FRHIBufferInitializer(RHICmdList, Buffer, InWritableData, InWritableSize, Forward<FFinalizeCallback>(Func))
55 Пустое тело функции.
```

<a id="sym-1518384"></a>

## UE::RHICore::FInvalidBuffer::FInvalidBuffer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 62 · function

```
UE::RHICore::FInvalidBuffer::FInvalidBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 62–65

```
63 Инициализирует — : FRHIBuffer(CreateDesc)
64 Пустое тело функции.
```

<a id="sym-1518385"></a>

## UE::RHICore::HandleUnknownBufferInitializerInitAction

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 68 · function

```
FRHIBufferInitializer UE::RHICore::HandleUnknownBufferInitializerInitAction(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 68–74

```
70 Вызывает UE_LOGF(LogRHICore, Fatal, "Unknown or unhandled ERHIBufferInitAction: %d", static_cast<uint32>(CreateDesc.InitAction))
72 Объявляет — FInvalidBuffer* Buffer = new FInvalidBuffer(CreateDesc);
73 Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
```

<a id="sym-1518386"></a>

## UE::RHICore::CreateUnifiedMemoryBufferInitializer

Source/Runtime/RHICore/Internal/RHICoreBufferInitializer.h, строка 77 · function

```
FRHIBufferInitializer UE::RHICore::CreateUnifiedMemoryBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc,FRHIBuffer * Buffer,void * WritableData)
```

AST · строки 77–117

```
84 Если (CreateDesc.InitAction == ERHIBufferInitAction::Default)
87   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
90 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray)
93   Вызывает check(CreateDesc.InitialData)
95   Вызывает FMemory::Memcpy(WritableData, CreateDesc.InitialData->GetResourceData(), CreateDesc.InitialData->GetResourceDataSize())
98   Вызывает CreateDesc.InitialData->Discard()
100   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
103 Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
106   Вызывает FMemory::Memzero(WritableData, CreateDesc.Size)
107   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
111 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
113   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer, WritableData, CreateDesc.Size)
116 Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1518387"></a>

## UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory

Source/Runtime/RHICore/Internal/RHICoreInitializerCommon.h, строка 13 · function

```
UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory(void * InPointer)
```

AST · строки 13–16

```
14 Инициализирует — : Pointer(InPointer)
15 Пустое тело функции.
```

<a id="sym-1518388"></a>

## UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory

Source/Runtime/RHICore/Internal/RHICoreInitializerCommon.h, строка 17 · function

```
UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory(size_t InSize,uint32 InAlignment)
```

AST · строки 17–20

```
18 Инициализирует — : FInitializerScopedMemory(FMemory::Malloc(InSize, InAlignment))
19 Пустое тело функции.
```

<a id="sym-1518389"></a>

## UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory

Source/Runtime/RHICore/Internal/RHICoreInitializerCommon.h, строка 21 · function

```
UE::RHICore::FInitializerScopedMemory::FInitializerScopedMemory(FInitializerScopedMemory && InOther)
```

AST · строки 21–25

```
22 Инициализирует — : Pointer(InOther.Pointer)
24 Записывает в InOther.Pointer значение nullptr
```

<a id="sym-1518390"></a>

## UE::RHICore::FInitializerScopedMemory::~FInitializerScopedMemory

Source/Runtime/RHICore/Internal/RHICoreInitializerCommon.h, строка 26 · function

```
UE::RHICore::FInitializerScopedMemory::~FInitializerScopedMemory()
```

AST · строки 26–32

```
28 Если (Pointer)
30   Вызывает FMemory::Free(Pointer)
```

<a id="sym-1518391"></a>

## UE::RHICore::CalculateResourceCollectionMemorySize

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 16 · function

```
size_t UE::RHICore::CalculateResourceCollectionMemorySize(TConstArrayView<TType> InValues)
```

AST · строки 16–19

```
18 Возвращает (1 + InValues.Num()) * sizeof(uint32)
```

<a id="sym-1518392"></a>

## UE::RHICore::GetHandleForResourceCollectionValue

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 21 · function

```
FRHIDescriptorHandle UE::RHICore::GetHandleForResourceCollectionValue(const FRHIResourceCollectionMember & Member)
```

AST · строки 21–34

```
23 Выбор ветви — switch (Member.Type)
25   Ветка FRHIResourceCollectionMember::EType::Texture
26     Возвращает static_cast<const FRHITexture*>(Member.Resource)->GetDefaultBindlessHandle()
27   Ветка FRHIResourceCollectionMember::EType::TextureReference
28     Возвращает static_cast<const FRHITextureReference*>(Member.Resource)->GetBindlessHandle()
29   Ветка FRHIResourceCollectionMember::EType::ShaderResourceView
30     Возвращает static_cast<const FRHIShaderResourceView*>(Member.Resource)->GetBindlessHandle()
33 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1518393"></a>

## UE::RHICore::GetHandleForResourceCollectionValue

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 36 · function

```
FRHIDescriptorHandle UE::RHICore::GetHandleForResourceCollectionValue(const FRHIDescriptorHandle & Handle)
```

AST · строки 36–39

```
38 Возвращает Handle
```

<a id="sym-1518394"></a>

## UE::RHICore::FillResourceCollectionUpdateMemory

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 41 · function

```
void UE::RHICore::FillResourceCollectionUpdateMemory(uint32 * Destination,TConstArrayView<FRHIResourceCollectionMember> InValues)
```

AST · строки 41–55

```
43 Объявляет — int32 WriteIndex = 0;
45 Перебор — for (const FRHIResourceCollectionMember& Value : InValues)
47   Объявляет — const FRHIDescriptorHandle Handle = GetHandleForResourceCollectionValue(Value);
48   Вызывает check(Handle.IsValid())
50   Объявляет — const uint32 BindlessIndex = Handle.IsValid() ? Handle.GetIndex() : 0;
52   Записывает в Destination[WriteIndex] значение BindlessIndex
53   Операция — ++WriteIndex
```

<a id="sym-1518395"></a>

## UE::RHICore::FillResourceCollectionMemory

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 57 · function

```
void UE::RHICore::FillResourceCollectionMemory(uint32 * Destination,TConstArrayView<FRHIResourceCollectionMember> InValues)
```

AST · строки 57–62

```
59 Записывает в Destination[0] значение static_cast<uint32>(InValues.Num())
61 Вызывает FillResourceCollectionUpdateMemory(Destination + 1, InValues)
```

<a id="sym-1518396"></a>

## UE::RHICore::FillResourceCollectionMemory

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 64 · function

```
void UE::RHICore::FillResourceCollectionMemory(TRHIBufferInitializer<uint32> & Destination,TConstArrayView<FRHIResourceCollectionMember> InValues)
```

AST · строки 64–67

```
66 Вызывает FillResourceCollectionMemory(Destination.GetWritableData(), InValues)
```

<a id="sym-1518397"></a>

## UE::RHICore::CreateResourceCollectionBuffer

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 69 · function

```
FRHIBuffer * UE::RHICore::CreateResourceCollectionBuffer(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 69–83

```
71 Объявляет — const size_t BufferSize = UE::RHICore::CalculateResourceCollectionMemorySize(InMembers);
73 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateByteAddress(TEXT("ResourceCollection"), BufferSize, sizeof(uint32)) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
79 Объявляет — TRHIBufferInitializer<uint32> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
80 Вызывает UE::RHICore::FillResourceCollectionMemory(Initializer, InMembers)
82 Возвращает Initializer.Finalize()
```

<a id="sym-1518398"></a>

## UE::RHICore::FGenericResourceCollection::FGenericResourceCollection

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 88 · function

```
UE::RHICore::FGenericResourceCollection::FGenericResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 88–94

```
89 Инициализирует — : FRHIResourceCollection(InMembers) , Buffer(CreateResourceCollectionBuffer(RHICmdList, InMembers))
92 Объявляет — FRHIViewDesc::FBufferSRV::FInitializer ViewDesc = FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Raw);
93 Записывает в ShaderResourceView значение RHICmdList.CreateShaderResourceView(Buffer, ViewDesc)
```

<a id="sym-1518399"></a>

## UE::RHICore::FGenericResourceCollection::~FGenericResourceCollection

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 96 · prototype

```
UE::RHICore::FGenericResourceCollection::~FGenericResourceCollection()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518400"></a>

## UE::RHICore::FGenericResourceCollection::GetBindlessHandle

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 99 · function

```
FRHIDescriptorHandle UE::RHICore::FGenericResourceCollection::GetBindlessHandle() const
```

Возвращает результат ShaderResourceView->GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает ShaderResourceView->GetBindlessHandle()
```

<a id="sym-1518401"></a>

## UE::RHICore::FGenericResourceCollection::GetShaderResourceView

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 105 · function

```
FRHIShaderResourceView * UE::RHICore::FGenericResourceCollection::GetShaderResourceView() const
```

AST · строки 105–108

```
107 Возвращает ShaderResourceView
```

<a id="sym-1518402"></a>

## UE::RHICore::CreateGenericResourceCollection

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 114 · function

```
FRHIResourceCollectionRef UE::RHICore::CreateGenericResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 114–117

```
116 Возвращает new FGenericResourceCollection(RHICmdList, InMembers)
```

<a id="sym-1518403"></a>

## UE::RHICore::GetValidResourceCollectionUpdateList

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 119 · function

```
TConstArrayView<FRHIResourceCollectionMember> UE::RHICore::GetValidResourceCollectionUpdateList(FRHIResourceCollection * ResourceCollection,uint32 StartIndex,TConstArrayView<FRHIResourceCollectionMember> InUpdates)
```

AST · строки 119–130

```
121 Объявляет — const uint32 CollectionSize = ResourceCollection->GetMembers().Num();
122 Если (StartIndex >= CollectionSize)
125   Возвращает {}
128 Объявляет — const int32 UpdateCount = FMath::Min<int32>(InUpdates.Num(), CollectionSize - StartIndex);
129 Возвращает InUpdates.Left(UpdateCount)
```

<a id="sym-1518404"></a>

## UE::RHICore::UpdateGenericResourceCollection

Source/Runtime/RHICore/Internal/RHICoreResourceCollection.h, строка 132 · function

```
void UE::RHICore::UpdateGenericResourceCollection(FRHICommandListBase & RHICmdList,FGenericResourceCollection * ResourceCollection,uint32 StartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 132–149

```
134 Объявляет — TConstArrayView<FRHIResourceCollectionMember> MemberUpdates = UE::RHICore::GetValidResourceCollectionUpdateList(ResourceCollection, StartIndex, InMemberUpdates);
135 Если (!MemberUpdates.IsEmpty())
139   Вызывает ResourceCollection->UpdateMembers(StartIndex, MemberUpdates)
140   Объявляет — TConstArrayView<FRHIResourceCollectionMember> Members = ResourceCollection->GetMembers();
142   Объявляет — const uint32 UploadSize = UE::RHICore::CalculateResourceCollectionMemorySize(Members);
143   Объявляет — uint32* UploadData = reinterpret_cast<uint32*>(RHICmdList.LockBuffer(ResourceCollection->Buffer, 0, UploadSize, RLM_WriteOnly));
145   Вызывает UE::RHICore::FillResourceCollectionMemory(UploadData, Members)
147   Вызывает RHICmdList.UnlockBuffer(ResourceCollection->Buffer)
```

<a id="sym-1518405"></a>

## UE::RHICore::UpdateGlobalTextureStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 14 · prototype

```
void UE::RHICore::UpdateGlobalTextureStats(ETextureCreateFlags TextureFlags,ETextureDimension Dimension,uint64 TextureSizeInBytes,bool bOnlyStreamableTexturesInTexturePool,bool bAllocating)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518503)

<a id="sym-1518406"></a>

## UE::RHICore::UpdateGlobalTextureStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 15 · prototype

```
void UE::RHICore::UpdateGlobalTextureStats(const FRHITextureDesc & TextureDesc,uint64 TextureSizeInBytes,bool bOnlyStreamableTexturesInTexturePool,bool bAllocating)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518504)

<a id="sym-1518407"></a>

## UE::RHICore::FillBaselineTextureMemoryStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 17 · prototype

```
void UE::RHICore::FillBaselineTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518505)

<a id="sym-1518408"></a>

## UE::RHICore::UpdateGlobalBufferStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 19 · prototype

```
void UE::RHICore::UpdateGlobalBufferStats(const FRHIBufferDesc & BufferDesc,int64 BufferSizeDelta)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518506)

<a id="sym-1518409"></a>

## UE::RHICore::UpdateGlobalBufferStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 20 · function

```
void UE::RHICore::UpdateGlobalBufferStats(const FRHIBufferDesc & BufferDesc,uint64 BufferSize,bool bAllocating)
```

AST · строки 20–24

```
22 Объявляет — const int64 BufferSizeDelta = bAllocating ? static_cast<int64>(BufferSize) : -static_cast<int64>(BufferSize);
23 Вызывает UpdateGlobalBufferStats(BufferDesc, BufferSizeDelta)
```

<a id="sym-1518410"></a>

## UE::RHICore::UpdateGlobalUniformBufferStats

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 26 · prototype

```
void UE::RHICore::UpdateGlobalUniformBufferStats(int64 BufferSize,bool bAllocating)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518507)

<a id="sym-1518411"></a>

## UE::RHICore::UpdateReservedResourceStatsOnCommit

Source/Runtime/RHICore/Internal/RHICoreStats.h, строка 28 · prototype

```
void UE::RHICore::UpdateReservedResourceStatsOnCommit(int64 CommitDelta,bool bBuffer,bool bCommitting)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518508)

<a id="sym-1518412"></a>

## UE::RHICore::GetCombinedArrayIndex

Source/Runtime/RHICore/Internal/RHICoreTexture.h, строка 10 · function

```
uint32 UE::RHICore::GetCombinedArrayIndex(const FRHITextureDesc & Desc,uint32 FaceIndex,uint32 ArrayIndex)
```

AST · строки 10–23

```
12 Если (Desc.IsTextureCube())
14   Возвращает FaceIndex + ArrayIndex * 6
17 Если (Desc.IsTextureArray())
19   Возвращает ArrayIndex
22 Возвращает 0
```

<a id="sym-1518413"></a>

## UE::RHICore::GetLockArrayIndex

Source/Runtime/RHICore/Internal/RHICoreTexture.h, строка 25 · function

```
uint32 UE::RHICore::GetLockArrayIndex(const FRHITextureDesc & Desc,const FRHILockTextureArgs & Arguments)
```

Возвращает результат GetCombinedArrayIndex с аргументами Desc, Arguments.FaceIndex, Arguments.ArrayIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetCombinedArrayIndex(Desc, Arguments.FaceIndex, Arguments.ArrayIndex)
```

<a id="sym-1518414"></a>

## UE::RHICore::FBaseTextureInitializerImplementation::FBaseTextureInitializerImplementation

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 16 · function

```
UE::RHICore::FBaseTextureInitializerImplementation::FBaseTextureInitializerImplementation(FRHICommandListBase & RHICmdList,FRHITexture * InTexture,void * InWritableData,uint64 InWritableSize,FFinalizeCallback && InFinalizeCallback,FGetSubresourceCallback && InGetSubresourceCallback)
```

AST · строки 16–19

```
17 Инициализирует — : FRHITextureInitializer(RHICmdList, InTexture, InWritableData, InWritableSize, Forward<FFinalizeCallback>(InFinalizeCallback), Forward<FGetSubresourceCallback>(InGetSubresourceCallback))
18 Пустое тело функции.
```

<a id="sym-1518415"></a>

## UE::RHICore::FBaseTextureInitializerImplementation::FBaseTextureInitializerImplementation

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 20 · function

```
UE::RHICore::FBaseTextureInitializerImplementation::FBaseTextureInitializerImplementation(FRHICommandListBase & RHICmdList,FRHITexture * Texture,FFinalizeCallback && InFinalizeCallback)
```

AST · строки 20–23

```
21 Инициализирует — : FRHITextureInitializer(RHICmdList, Texture, nullptr, 0, Forward<FFinalizeCallback>(InFinalizeCallback), nullptr)
22 Пустое тело функции.
```

<a id="sym-1518416"></a>

## UE::RHICore::FBaseTextureInitializerImplementation::GetWritableData

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 25 · function

```
void * UE::RHICore::FBaseTextureInitializerImplementation::GetWritableData() const
```

AST · строки 25–28

```
27 Возвращает WritableData
```

<a id="sym-1518417"></a>

## UE::RHICore::FBaseTextureInitializerImplementation::GetWritableSize

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 30 · function

```
uint64 UE::RHICore::FBaseTextureInitializerImplementation::GetWritableSize() const
```

AST · строки 30–33

```
32 Возвращает WritableSize
```

<a id="sym-1518418"></a>

## UE::RHICore::FDefaultTextureInitializer::__anon37cc12560102

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 42 · function

```
UE::RHICore::FDefaultTextureInitializer::__anon37cc12560102(FRHICommandListBase&)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [Texture = TRefCountPtr<FRHITexture>(Texture)]
43 Возвращает MoveTemp(Texture)
```

<a id="sym-1518419"></a>

## UE::RHICore::FDefaultTextureInitializer::FDefaultTextureInitializer

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 39 · function

```
UE::RHICore::FDefaultTextureInitializer::FDefaultTextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * Texture)
```

AST · строки 39–47

```
40 Инициализирует — : FBaseTextureInitializerImplementation(RHICmdList, Texture, [Texture = TRefCountPtr<FRHITexture>(Texture)](FRHICommandListBase&) mutable { return MoveTemp(Texture); } )
46 Пустое тело функции.
```

<a id="sym-1518420"></a>

## UE::RHICore::FDefaultLayoutTextureInitializer::__anon37cc12560202

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 55 · function

```
UE::RHICore::FDefaultLayoutTextureInitializer::__anon37cc12560202(FRHITextureInitializer::FSubresourceIndex SubresourceIndex)
```

Лямбда AST · строки 55–68

```
54 Захват лямбды — [Texture = TRefCountPtr<FRHITexture>(InTexture), WritableData = InMemory]
56 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
58 Объявляет — uint64 SubresourceStride = 0;
59 Объявляет — uint64 SubresourceSize = 0;
60 Объявляет — const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, SubresourceStride, SubresourceSize);
62 Объявляет — FRHITextureSubresourceInitializer Result{};
63 Записывает в Result.Data значение reinterpret_cast<uint8*>(WritableData) + Offset
64 Записывает в Result.Stride значение SubresourceStride
65 Записывает в Result.Size значение SubresourceSize
67 Возвращает Result
```

<a id="sym-1518421"></a>

## UE::RHICore::FDefaultLayoutTextureInitializer::FDefaultLayoutTextureInitializer

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 52 · function

```
UE::RHICore::FDefaultLayoutTextureInitializer::FDefaultLayoutTextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * InTexture,void * InMemory,uint64 InMemorySize,FFinalizeCallback && FinalizeFunc)
```

AST · строки 52–71

```
53 Инициализирует — : FBaseTextureInitializerImplementation(RHICmdList, InTexture, InMemory, InMemorySize, Forward<FFinalizeCallback>(FinalizeFunc), [Texture = TRefCountPtr<FRHITexture>(InTexture), WritableData = InMemory](FRHITextureInitializer::FSubresourceIndex SubresourceIndex) { const FRHITextureDesc& TextureDesc = Texture->GetDesc(); uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, SubresourceStride, SubresourceSize); FRHITextureSubresourceInitializer Result{}; Result.Data = reinterpret_cast<uint8*>(WritableData) + Offset; Result.Stride = SubresourceStride; Result.Size = SubresourceSize; return Result; } )
70 Пустое тело функции.
```

<a id="sym-1518422"></a>

## UE::RHICore::FLockTextureInitializer::__anon37cc12560302

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 80 · function

```
UE::RHICore::FLockTextureInitializer::__anon37cc12560302(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 80–110

```
79 Захват лямбды — [Texture = TRefCountPtr<FRHITexture>(InTexture), WritableMemory = FInitializerScopedMemory(InMemory)]
81 Объявляет — FRHICommandListImmediate& RHICmdList = InRHICmdList.GetAsImmediate();
83 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
84 Объявляет — const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1;
86 Цикл — for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++)
88   Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++)
90     Цикл — for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++)
92       Объявляет — uint64 SubresourceStride = 0;
93       Объявляет — uint64 SubresourceSize = 0;
94       Объявляет — const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize);
96       Объявляет — const FRHILockTextureArgs LockArgs = FRHILockTextureArgs::LockCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, RLM_WriteOnly, false);
98       Объявляет — FRHILockTextureResult LockResult = RHICmdList.LockTexture(LockArgs);
99       Вызывает check(LockResult.ByteCount <= SubresourceSize)
100       Вызывает check(LockResult.Stride == SubresourceStride)
102       Вызывает FMemory::Memcpy(LockResult.Data, reinterpret_cast<uint8*>(WritableMemory.Pointer) + Offset, SubresourceSize)
104       Вызывает RHICmdList.UnlockTexture(LockArgs)
109 Возвращает MoveTemp(Texture)
```

<a id="sym-1518423"></a>

## UE::RHICore::FLockTextureInitializer::FLockTextureInitializer

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 77 · function

```
UE::RHICore::FLockTextureInitializer::FLockTextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * InTexture,void * InMemory,uint64 InMemorySize)
```

AST · строки 77–112

```
78 Инициализирует — : FDefaultLayoutTextureInitializer(RHICmdList, InTexture, InMemory, InMemorySize, [Texture = TRefCountPtr<FRHITexture>(InTexture), WritableMemory = FInitializerScopedMemory(InMemory)](FRHICommandListBase& InRHICmdList) mutable { FRHICommandListImmediate& RHICmdList = InRHICmdList.GetAsImmediate(); const FRHITextureDesc& TextureDesc = Texture->GetDesc(); const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1; for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++) { for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++) { for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++) { uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize); const FRHILockTextureArgs LockArgs = FRHILockTextureArgs::LockCubeFace(Texture, FaceIndex, ArrayIndex, MipIndex, RLM_WriteOnly, false); FRHILockTextureResult LockResult = RHICmdList.LockTexture(LockArgs); check(LockResult.ByteCount <= SubresourceSize); check(LockResult.Stride == SubresourceStride); FMemory::Memcpy(LockResult.Data, reinterpret_cast<uint8*>(WritableMemory.Pointer) + Offset, SubresourceSize); RHICmdList.UnlockTexture(LockArgs); } } } return MoveTemp(Texture); })
111 Пустое тело функции.
```

<a id="sym-1518424"></a>

## UE::RHICore::CreateLockTextureInitializer

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 115 · function

```
FLockTextureInitializer UE::RHICore::CreateLockTextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 115–121

```
117 Объявляет — const uint64 WritableMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
118 Объявляет — void* WritableMemory = FMemory::Malloc(WritableMemorySize, 16);
120 Возвращает FLockTextureInitializer(RHICmdList, Texture, WritableMemory, WritableMemorySize)
```

<a id="sym-1518425"></a>

## UE::RHICore::HandleUnknownTextureInitializerInitAction

Source/Runtime/RHICore/Internal/RHICoreTextureInitializer.h, строка 123 · function

```
FRHITextureInitializer UE::RHICore::HandleUnknownTextureInitializerInitAction(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 123–129

```
125 Вызывает UE_LOGF(LogRHICore, Fatal, "Unknown or unhandled ERHITextureInitAction: %d", static_cast<uint32>(CreateDesc.InitAction))
127 Объявляет — FRHITexture* Texture = nullptr;
128 Возвращает UE::RHICore::FDefaultTextureInitializer(RHICmdList, Texture)
```

<a id="sym-1518426"></a>

## UE::RHICore::FResourceState::FResourceState

Source/Runtime/RHICore/Internal/RHICoreTransitions.h, строка 13 · function

```
UE::RHICore::FResourceState::FResourceState(IRHIComputeContext & Context,ERHIPipeline InSrcPipelines,ERHIPipeline InDstPipelines,const FRHITransitionInfo & Info)
```

AST · строки 13–35

```
14 Инициализирует — : AccessBefore(Info.AccessBefore) , AccessAfter(Info.AccessAfter) , SrcPipelines(InSrcPipelines) , DstPipelines(InDstPipelines)
19 Если (FRHIViewableResource* ViewableResource = GetViewableResource(Info))
21   Если (NeedToReplaceBeforeInfo())
23     Записывает в SrcPipelines значение Context.GetTrackedPipelines(ViewableResource)
24     Записывает в AccessBefore значение Context.GetTrackedAccess(ViewableResource)
27   Если (AccessAfter == ERHIAccess::Unknown)
29     Записывает в AccessAfter значение Context.GetTrackedAccess(ViewableResource)
32   Вызывает check(AccessBefore != ERHIAccess::Unknown)
33   Вызывает check(AccessAfter != ERHIAccess::Unknown)
```

<a id="sym-1518427"></a>

## UE::RHICore::FResourceState::NeedToReplaceBeforeInfo

Source/Runtime/RHICore/Internal/RHICoreTransitions.h, строка 45 · function

```
bool UE::RHICore::FResourceState::NeedToReplaceBeforeInfo() const
```

AST · строки 45–57

```
47 Если (AccessBefore == ERHIAccess::Unknown)
49   Возвращает true
51 Если (AccessBefore == ERHIAccess::Discard && GRHIGlobals.NeedsTransientDiscardStateTracking)
54   Возвращает true
56 Возвращает false
```

<a id="sym-1518428"></a>

## UE::RHICore::GetBindlessParameterHandle

Source/Runtime/RHICore/Internal/RHIShaderParametersShared.h, строка 9 · function

```
FRHIDescriptorHandle UE::RHICore::GetBindlessParameterHandle(const FRHIShaderParameterResource & Parameter)
```

AST · строки 9–30

```
11 Если (FRHIResource* Resource = Parameter.Resource)
13   Выбор ветви — switch (Parameter.Type)
15     Ветка FRHIShaderParameterResource::EType::Texture
15       Возвращает static_cast<FRHITexture*>(Resource)->GetDefaultBindlessHandle()
16     Ветка FRHIShaderParameterResource::EType::ResourceView
16       Возвращает static_cast<FRHIShaderResourceView*>(Resource)->GetBindlessHandle()
17     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
17       Возвращает static_cast<FRHIUnorderedAccessView*>(Resource)->GetBindlessHandle()
18     Ветка FRHIShaderParameterResource::EType::Sampler
18       Возвращает static_cast<FRHISamplerState*>(Resource)->GetBindlessHandle()
19     Ветка FRHIShaderParameterResource::EType::ResourceCollection
19       Возвращает static_cast<FRHIResourceCollection*>(Resource)->GetBindlessHandle()
20     Ветка FRHIShaderParameterResource::EType::DescriptorRange
21       Вызывает checkf(false, TEXT("DescriptorRange types do not have a bindless handle, they need to be bound in a specific manner."))
22       Выходит из ближайшего цикла или switch — break;
23     Ветка default
24       Вызывает checkf(false, TEXT("Unhandled resource type?"))
25       Выходит из ближайшего цикла или switch — break;
29 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1518429"></a>

## UE::RHICore::FUniformDataReader::FUniformDataReader

Source/Runtime/RHICore/Internal/RHIUniformBufferDataShared.h, строка 11 · prototype

```
UE::RHICore::FUniformDataReader::FUniformDataReader()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518430"></a>

## UE::RHICore::FUniformDataReader::FUniformDataReader

Source/Runtime/RHICore/Internal/RHIUniformBufferDataShared.h, строка 12 · function

```
UE::RHICore::FUniformDataReader::FUniformDataReader(const void * InData)
```

AST · строки 12–12

```
12 Инициализирует — : Data(reinterpret_cast<const uint8*>(InData))
12 Пустое тело функции.
```

<a id="sym-1518431"></a>

## UE::RHICore::FUniformDataReader::Read

Source/Runtime/RHICore/Internal/RHIUniformBufferDataShared.h, строка 15 · function

```
const TResourceOut & UE::RHICore::FUniformDataReader::Read(const FRHIUniformBufferResource & InResource) const
```

Границы Ctags · строки 15–18

```
17 Возвращает *reinterpret_cast<const TResourceOut*>(Data + InResource.MemberOffset)
```

<a id="sym-1518432"></a>

## UE::RHICore::GetBindlessResourceHandle

Source/Runtime/RHICore/Internal/RHIUniformBufferDataShared.h, строка 23 · function

```
FRHIDescriptorHandle UE::RHICore::GetBindlessResourceHandle(FUniformDataReader Reader,const FRHIUniformBufferResource & Resource)
```

AST · строки 23–90

```
25 Выбор ветви — switch (Resource.MemberType)
27   Ветка UBMT_TEXTURE
29     Объявляет — FRHITexture* Texture = Reader.Read<FRHITexture*>(Resource);
30     Возвращает Texture ? Texture->GetDefaultBindlessHandle() : FRHIDescriptorHandle()
32     Выходит из ближайшего цикла или switch — break;
33   Ветка UBMT_SRV
35     Объявляет — FRHIShaderResourceView* ShaderResourceView = Reader.Read<FRHIShaderResourceView*>(Resource);
36     Возвращает ShaderResourceView ? ShaderResourceView->GetBindlessHandle() : FRHIDescriptorHandle()
38     Выходит из ближайшего цикла или switch — break;
39   Ветка UBMT_SAMPLER
41     Объявляет — FRHISamplerState* SamplerState = Reader.Read<FRHISamplerState*>(Resource);
42     Возвращает SamplerState ? SamplerState->GetBindlessHandle() : FRHIDescriptorHandle()
44     Выходит из ближайшего цикла или switch — break;
45   Ветка UBMT_RESOURCE_COLLECTION
47     Объявляет — FRHIResourceCollection* ResourceCollection = Reader.Read<FRHIResourceCollection*>(Resource);
48     Возвращает ResourceCollection ? ResourceCollection->GetBindlessHandle() : FRHIDescriptorHandle()
50     Выходит из ближайшего цикла или switch — break;
51   Ветка UBMT_RDG_TEXTURE
53     Объявляет — FRDGTexture* RDGTexture = Reader.Read<FRDGTexture*>(Resource);
54     Объявляет — FRHITexture* Texture = RDGTexture ? RDGTexture->GetRHI() : nullptr;
55     Возвращает Texture ? Texture->GetDefaultBindlessHandle() : FRHIDescriptorHandle()
57     Выходит из ближайшего цикла или switch — break;
58   Ветка UBMT_RDG_TEXTURE_SRV
59   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
60   Ветка UBMT_RDG_BUFFER_SRV
62     Объявляет — FRDGShaderResourceView* RDGShaderResourceView = Reader.Read<FRDGShaderResourceView*>(Resource);
63     Если (RDGShaderResourceView)
64       Вызывает RDGShaderResourceView->MarkResourceAsUsed()
66     Объявляет — FRHIShaderResourceView* ShaderResourceView = RDGShaderResourceView ? RDGShaderResourceView->GetRHI() : nullptr;
67     Возвращает ShaderResourceView ? ShaderResourceView->GetBindlessHandle() : FRHIDescriptorHandle()
69     Выходит из ближайшего цикла или switch — break;
70   Ветка UBMT_UAV
72     Объявляет — FRHIUnorderedAccessView* UnorderedAccessView = Reader.Read<FRHIUnorderedAccessView*>(Resource);
73     Возвращает UnorderedAccessView ? UnorderedAccessView->GetBindlessHandle() : FRHIDescriptorHandle()
75     Выходит из ближайшего цикла или switch — break;
76   Ветка UBMT_RDG_TEXTURE_UAV
77   Ветка UBMT_RDG_BUFFER_UAV
79     Объявляет — FRDGUnorderedAccessView* RDGUnorderedAccessView = Reader.Read<FRDGUnorderedAccessView*>(Resource);
80     Объявляет — FRHIUnorderedAccessView* UnorderedAccessView = RDGUnorderedAccessView ? RDGUnorderedAccessView->GetRHI() : nullptr;
81     Возвращает UnorderedAccessView ? UnorderedAccessView->GetBindlessHandle() : FRHIDescriptorHandle()
83     Выходит из ближайшего цикла или switch — break;
85   Ветка default
87     Выходит из ближайшего цикла или switch — break;
89 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1518433"></a>

## UE::RHICore::UpdateUniformBufferConstants

Source/Runtime/RHICore/Internal/RHIUniformBufferDataShared.h, строка 92 · function

```
void UE::RHICore::UpdateUniformBufferConstants(void * DestinationData,const void * SourceData,const FRHIUniformBufferLayout & Layout,bool bAllowBindless=true)
```

AST · строки 92–128

```
94 Вызывает check(DestinationData != nullptr)
95 Вызывает check(SourceData != nullptr)
98 Вызывает FMemory::Memcpy(DestinationData, SourceData, Layout.ConstantBufferSize)
100 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
101   Если (bAllowBindless)
103     Объявляет — FUniformDataReader Reader(SourceData);
106     Перебор — for (const FRHIUniformBufferResource& Resource : Layout.Resources)
108       Если (Resource.MemberType == UBMT_DESCRIPTOR_RANGE)
110         Если (FRHIDescriptorRange* DescriptorRange = Reader.Read<FRHIDescriptorRange*>(Resource))
112           Объявляет — FRHIDescriptorRangeShaderData ShaderData = DescriptorRange->GetShaderData();
113           Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(DestinationData) + Resource.MemberOffset, &ShaderData, sizeof(ShaderData))
116       Иначе
118         Объявляет — const FRHIDescriptorHandle Handle = GetBindlessResourceHandle(Reader, Resource);
119         Если (Handle.IsValid())
121           Объявляет — const uint32 BindlessIndex = Handle.GetIndex();
122           Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(DestinationData) + Resource.MemberOffset, &BindlessIndex, sizeof(BindlessIndex))
```

<a id="sym-1518434"></a>

## UE::ShaderBinaryUtilities::FParseContext::FParseContext

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 64 · function

```
UE::ShaderBinaryUtilities::FParseContext::FParseContext(const void * Start,const uint64 ByteSize)
```

AST · строки 64–67

```
64 Инициализирует — : Start(static_cast<const uint8*>(Start)), ByteSize(ByteSize)
65 Пустое тело функции.
```

<a id="sym-1518435"></a>

## UE::ShaderBinaryUtilities::FParseContext::Get

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 70 · function

```
T UE::ShaderBinaryUtilities::FParseContext::Get()
```

AST · строки 70–79

```
72 Если (Offset + sizeof(T) > ByteSize)
74   Вызывает checkf(false, TEXT("Parsing beyond EOS"))
75   Возвращает T{}
78 Возвращает *reinterpret_cast<const T*>(Start + Offset)
```

<a id="sym-1518436"></a>

## UE::ShaderBinaryUtilities::FParseContext::Consume

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 82 · function

```
T UE::ShaderBinaryUtilities::FParseContext::Consume()
```

AST · строки 82–93

```
84 Если (Offset + sizeof(T) > ByteSize)
86   Вызывает checkf(false, TEXT("Parsing beyond EOS"))
87   Возвращает T{}
90 Объявляет — const T* Value = reinterpret_cast<const T*>(Start + Offset);
91 Обновляет Offset операцией += с sizeof(T)
92 Возвращает *Value
```

<a id="sym-1518437"></a>

## UE::ShaderBinaryUtilities::FParseContext::Split

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 95 · function

```
FParseContext UE::ShaderBinaryUtilities::FParseContext::Split(uint64 InOffset) const
```

AST · строки 95–100

```
97 Объявляет — FParseContext ctx = *this;
98 Записывает в ctx.Offset значение InOffset
99 Возвращает ctx
```

<a id="sym-1518438"></a>

## UE::ShaderBinaryUtilities::FParseContext::Skip

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 102 · function

```
void UE::ShaderBinaryUtilities::FParseContext::Skip(uint64 InOffset)
```

AST · строки 102–105

```
104 Обновляет Offset операцией += с InOffset
```

<a id="sym-1518439"></a>

## UE::ShaderBinaryUtilities::FParseContext::PendingBytes

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 107 · function

```
uint64 UE::ShaderBinaryUtilities::FParseContext::PendingBytes() const
```

AST · строки 107–110

```
109 Возвращает ByteSize - Offset
```

<a id="sym-1518440"></a>

## UE::ShaderBinaryUtilities::FParseContext::Data

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 112 · function

```
const void * UE::ShaderBinaryUtilities::FParseContext::Data() const
```

AST · строки 112–115

```
114 Возвращает Start + Offset
```

<a id="sym-1518441"></a>

## UE::ShaderBinaryUtilities::GetShaderBinaryDebugHashDXBC

Source/Runtime/RHICore/Internal/ShaderBinaryUtilities.h, строка 122 · function

```
void UE::ShaderBinaryUtilities::GetShaderBinaryDebugHashDXBC(const void * ShaderBinary,uint32 ByteSize,FShaderDebugData & OutData)
```

AST · строки 122–209

```
124 Если (ByteSize < sizeof(DXBC::FHeader))
126   Вызывает UE_LOGF(LogRHICore, Error, "Shader byte size too small")
127   Завершает вызов без значения
130 Объявляет — FParseContext Ctx(ShaderBinary, ByteSize);
132 Объявляет — auto Header = Ctx.Consume<DXBC::FHeader>();
134 Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < Header.ChunkCount; ++ChunkIndex)
136   Объявляет — uint32 ChunkOffset = Ctx.Consume<uint32>();
138   Объявляет — FParseContext ChunkCtx = Ctx.Split(ChunkOffset);
140   Объявляет — auto ChunkHeader = ChunkCtx.Consume<DXBC::FChunkHeader>();
141   Выбор ветви — switch (ChunkHeader.Type)
143     Ветка default
145       Переходит к следующей итерации — continue;
147     Ветка 'NDLI'
149       Объявляет — auto DXILDebugInfo = ChunkCtx.Consume<DXIL::FShaderDebugNameInfo>();
151       Объявляет — const uint32 HashLength = 32 + FCString::Strlen(TEXT(".pdb"));
153       Если (DXILDebugInfo.NameLength != HashLength)
155         Вызывает UE_LOGF(LogRHICore, Display, "DXIL name length not the expected hash")
156         Переходит к следующей итерации — continue;
159       Если (ChunkCtx.PendingBytes() < HashLength)
161         Вызывает UE_LOGF(LogRHICore, Display, "ILDN block corrupt")
162         Переходит к следующей итерации — continue;
165       Записывает в OutData.PDBName значение FString::ConstructFromPtrSize(static_cast<const ANSICHAR*>(ChunkCtx.Data()), HashLength)
166       Выходит из ближайшего цикла или switch — break;
168     Ветка 'HSAH'
170       Объявляет — auto DXILDebugInfo = ChunkCtx.Consume<DXIL::FShaderHashInfo>();
171       Операция — static_assert(sizeof(FUInt128) == sizeof(DXILDebugInfo.Digest), "Unexpected digest size");
173       Объявляет — FUInt128 HashBytes;
174       Вызывает FMemory::Memcpy(&HashBytes, DXILDebugInfo.Digest, sizeof(HashBytes))
176       Записывает в OutData.Hash значение BytesToHex(reinterpret_cast<const uint8*>(&HashBytes), sizeof(FUInt128))
177       Выходит из ближайшего цикла или switch — break;
179     Ветка '0VSP'
181       Объявляет — uint32 RevisionByteSize = ChunkCtx.Consume<uint32>();
183       Если (RevisionByteSize >= sizeof(DXIL::FPSVRevision3Info))
185         Объявляет — DXIL::FPSVRevision3Info PSVInfo = ChunkCtx.Get<DXIL::FPSVRevision3Info>();
186         Вызывает ChunkCtx.Skip(RevisionByteSize)
188         Если (uint32 ResourceCount = ChunkCtx.Consume<uint32>())
190           Объявляет — uint32 BindInfoByteCount = ChunkCtx.Consume<uint32>();
191           Вызывает ChunkCtx.Skip(BindInfoByteCount * ResourceCount)
194         Объявляет — uint32 StringTableSize = ChunkCtx.Consume<uint32>();
195         Если (StringTableSize <= PSVInfo.EntryNameOffset)
197           Вызывает UE_LOGF(LogRHICore, Error, "Pipeline state validation string table too small")
198           Переходит к следующей итерации — continue;
201         Вызывает ChunkCtx.Skip(PSVInfo.EntryNameOffset)
202         Записывает в OutData.FunctionName значение static_cast<const char*>(ChunkCtx.Data())
205       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1518442"></a>

## UE::DXGIUtilities::GetFormatString

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 11 · function

```
const TCHAR * UE::DXGIUtilities::GetFormatString(DXGI_FORMAT Format)
```

Границы Ctags с фрагментами · строки 11–54

```
13 Объявляет — const TCHAR* Result = TEXT("");
15 Операция — #define DXGI_FORMAT_CASE(x) case x: Result = TEXT(#x); break;
16 Выбор ветви — switch (Format)
18   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R8G8B8A8_UNORM)
19   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_B8G8R8A8_UNORM)
20   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_B8G8R8X8_UNORM)
21   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC1_UNORM)
22   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC2_UNORM)
23   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC3_UNORM)
24   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC4_UNORM)
25   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16B16A16_FLOAT)
26   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R32G32B32A32_FLOAT)
27   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_UNKNOWN)
28   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R8_UNORM)
29   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_D32_FLOAT_S8X24_UINT)
30   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS)
31   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R32G8X24_TYPELESS)
32   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_D24_UNORM_S8_UINT)
33   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R24_UNORM_X8_TYPELESS)
34   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R32_FLOAT)
35   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16_UINT)
36   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16_UNORM)
37   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16_SNORM)
38   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16_FLOAT)
39   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R32G32_FLOAT)
40   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R10G10B10A2_UNORM)
41   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R16G16B16A16_UINT)
42   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R8G8_SNORM)
43   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC5_UNORM)
44   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R1_UNORM)
45   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_R8G8B8A8_TYPELESS)
46   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_B8G8R8A8_TYPELESS)
47   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC7_UNORM)
48   Вызывает DXGI_FORMAT_CASE(DXGI_FORMAT_BC6H_UF16)
49   Ветка default
50     Записывает в Result значение TEXT("")
52 Операция — #undef DXGI_FORMAT_CASE
53 Возвращает Result
```

<a id="sym-1518443"></a>

## UE::DXGIUtilities::GetD3DMemoryStats

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 56 · function

```
HRESULT UE::DXGIUtilities::GetD3DMemoryStats(IDXGIAdapter * Adapter,FRHIMemoryStats & OutStats)
```

Границы Ctags · строки 56–141

```
58 Ветка препроцессора — #if PLATFORM_WINDOWS
59   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3DUpdateVideoMemoryStats)
61   Объявляет — TRefCountPtr<IDXGIAdapter3> Adapter3;
62   Объявляет — HRESULT Res = Adapter->QueryInterface(IID_PPV_ARGS(Adapter3.GetInitReference()));
63   Если (FAILED(Res))
65     Возвращает Res
68   Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO LocalMemoryInfo;
69   Записывает в Res значение Adapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &LocalMemoryInfo)
70   Если (FAILED(Res))
72     Возвращает Res
75   Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO NonLocalMemoryInfo;
76   Записывает в Res значение Adapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &NonLocalMemoryInfo)
77   Если (FAILED(Res))
79     Возвращает Res
83   Если (!GVirtualMGPU)
85     Цикл — for (uint32 Index = 1; Index < GNumExplicitGPUsForRendering; ++Index)
87       Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO TempLocalMemoryInfo;
88       Записывает в Res значение Adapter3->QueryVideoMemoryInfo(Index, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &TempLocalMemoryInfo)
89       Если (FAILED(Res))
91         Возвращает Res
94       Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO TempNonLocalMemoryInfo;
95       Записывает в Res значение Adapter3->QueryVideoMemoryInfo(Index, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &TempNonLocalMemoryInfo)
96       Если (FAILED(Res))
98         Возвращает Res
101       Если (TempLocalMemoryInfo.Budget > LocalMemoryInfo.Budget)
103         Записывает в LocalMemoryInfo значение TempLocalMemoryInfo
104         Записывает в NonLocalMemoryInfo значение TempNonLocalMemoryInfo
109   Записывает в OutStats.BudgetLocal значение LocalMemoryInfo.Budget
110   Записывает в OutStats.BudgetSystem значение NonLocalMemoryInfo.Budget
111   Записывает в OutStats.UsedLocal значение LocalMemoryInfo.CurrentUsage
112   Записывает в OutStats.UsedSystem значение NonLocalMemoryInfo.CurrentUsage
115   Если (OutStats.UsedLocal > OutStats.BudgetLocal)
117     Записывает в OutStats.AvailableLocal значение 0
118     Записывает в OutStats.DemotedLocal значение OutStats.UsedLocal - OutStats.BudgetLocal
120   Иначе
122     Записывает в OutStats.AvailableLocal значение OutStats.BudgetLocal - OutStats.UsedLocal
123     Записывает в OutStats.DemotedLocal значение 0
126   Если (OutStats.UsedSystem > OutStats.BudgetSystem)
128     Записывает в OutStats.AvailableSystem значение 0
129     Записывает в OutStats.DemotedSystem значение OutStats.UsedSystem - OutStats.BudgetSystem
131   Иначе
133     Записывает в OutStats.AvailableSystem значение OutStats.BudgetSystem - OutStats.UsedSystem
134     Записывает в OutStats.DemotedSystem значение 0
137   Возвращает S_OK
138   Ветка препроцессора — #else
139     Возвращает E_NOINTERFACE
```

<a id="sym-1518444"></a>

## FRHIFrameFlipStatTrackingRunnable::Create

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 149 · function

```
void FRHIFrameFlipStatTrackingRunnable::Create(TRefCountPtr<IDXGISwapChain1> InSwapChain1)
```

AST · строки 149–159

```
151 Объявляет — FScopeLock Lock(&GFlipStatTrackingCS);
152 Если (GFlipStatTrackingRefCount++ == 0)
154   Если (ensure(GFlipStatTrackingSingleton == nullptr))
156     Записывает в GFlipStatTrackingSingleton значение new FRHIFrameFlipStatTrackingRunnable(MoveTemp(InSwapChain1))
```

<a id="sym-1518445"></a>

## FRHIFrameFlipStatTrackingRunnable::Release

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 161 · function

```
void FRHIFrameFlipStatTrackingRunnable::Release()
```

AST · строки 161–173

```
163 Объявляет — FScopeLock Lock(&GFlipStatTrackingCS);
164 Если (!ensure(GFlipStatTrackingRefCount > 0))
166   Завершает вызов без значения
168 Если (--GFlipStatTrackingRefCount == 0)
170   Операция — delete GFlipStatTrackingSingleton
171   Записывает в GFlipStatTrackingSingleton значение nullptr
```

<a id="sym-1518446"></a>

## FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 175 · function

```
FRHIFrameFlipStatTrackingRunnable::FRHIFrameFlipStatTrackingRunnable(TRefCountPtr<IDXGISwapChain1> InSwapChain1)
```

AST · строки 175–179

```
176 Инициализирует — : SwapChain1(MoveTemp(InSwapChain1))
178 Вызывает StartThread()
```

<a id="sym-1518447"></a>

## FRHIFrameFlipStatTrackingRunnable::~FRHIFrameFlipStatTrackingRunnable

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 181 · function

```
FRHIFrameFlipStatTrackingRunnable::~FRHIFrameFlipStatTrackingRunnable()
```

Передаёт управление StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает StopThread()
```

<a id="sym-1518448"></a>

## FRHIFrameFlipStatTrackingRunnable::StartThread

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 187 · function

```
void FRHIFrameFlipStatTrackingRunnable::StartThread()
```

AST · строки 187–194

```
189 Вызывает check(Thread == nullptr)
190 Записывает в bInitialized значение true
191 Записывает в bRun значение true
193 Записывает в Thread значение FRunnableThread::Create(this, TEXT("RHIFrameFlipStatTrackingRunnable"), 0, TPri_Normal)
```

<a id="sym-1518449"></a>

## FRHIFrameFlipStatTrackingRunnable::StopThread

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 196 · function

```
void FRHIFrameFlipStatTrackingRunnable::StopThread()
```

AST · строки 196–213

```
198 Если (!bInitialized)
200   Завершает вызов без значения
203 Вызывает Stop()
205 Записывает в bInitialized значение false
207 Если (Thread)
209   Вызывает Thread->Kill(true)
210   Операция — delete Thread
211   Записывает в Thread значение nullptr
```

<a id="sym-1518450"></a>

## FRHIFrameFlipStatTrackingRunnable::Run

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 215 · function

```
uint32 FRHIFrameFlipStatTrackingRunnable::Run()
```

AST · строки 215–325

```
217 Объявляет — FRHIFlipDetails LastFlipFrame;
218 Объявляет — DXGI_FRAME_STATISTICS LastStats = { 0 };
220 Операция — struct FVsyncEntry { uint64 Cycles; float Hz; }
226 Если (!SwapChain1.IsValid())
228   Возвращает 0
231 Объявляет — TRefCountPtr<IDXGIOutput> Output;
232 Вызывает SwapChain1->GetContainingOutput(Output.GetInitReference())
234 Объявляет — uint64 LastVSync = 0;
235 Объявляет — float Hz = 0.f;
236 Объявляет — const int32 VsyncDelayFrames = 12;
237 Объявляет — static constexpr double VsyncMatchEpsilonSeconds = 0.0003;
238 Объявляет — const uint64 VsyncMatchEpsilon = (uint64)(VsyncMatchEpsilonSeconds / FPlatformTime::GetSecondsPerCycle64());
240 Объявляет — TArray<FVsyncEntry> VsyncQueue;
241 Вызывает VsyncQueue.Reserve(VsyncDelayFrames * 2)
243 Объявляет — IConsoleVariable* CVarVsyncInfo = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VsyncInformationInsights"));
245 Цикл с условием — while (bRun)
247   Если (!Output.IsValid())
250     Вызывает FPlatformProcess::Sleep(1.0f)
251     Вызывает SwapChain1->GetContainingOutput(Output.GetInitReference())
254   Если (Output.IsValid())
257     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IDXGIOutput::WaitForVBlank_NoBusyWait)
258     Объявляет — HRESULT WaitForVblankHR = Output->WaitForVBlank();
261     Если (WaitForVblankHR == S_OK)
263       Объявляет — uint64 VsyncCycles = FPlatformTime::Cycles64();
264       Объявляет — uint64 delta = VsyncCycles - LastVSync;
265       Записывает в LastVSync значение VsyncCycles
267       Записывает в Hz значение (float)(1.0 / (double(delta) * FPlatformTime::GetSecondsPerCycle64()))
269       Вызывает VsyncQueue.Add({ VsyncCycles, Hz })
273       Цикл с условием — while (VsyncQueue.Num() > VsyncDelayFrames)
275         Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
276           Если ((CVarVsyncInfo) && (CVarVsyncInfo->GetInt()))
278             Вызывает TRACE_BOOKMARK_CYCLES(VsyncQueue[0].Cycles, TEXT("Vsync (%.2f Hz) Frame: Missed"), VsyncQueue[0].Hz)
282         Вызывает VsyncQueue.RemoveAt(0, EAllowShrinking::No)
285       Объявляет — HRESULT GetStatHR;
286       Объявляет — DXGI_FRAME_STATISTICS stats = { 0 };
288       Если (SUCCEEDED(GetStatHR = SwapChain1->GetFrameStatistics(&stats)) && (stats.PresentCount > LastFlipFrame.PresentIndex))
290         Объявляет — FRHIFlipDetails NewFlipFrame;
291         Записывает в NewFlipFrame.PresentIndex значение stats.PresentCount
292         Записывает в NewFlipFrame.VBlankTimeInCycles значение stats.SyncQPCTime.QuadPart
293         Записывает в NewFlipFrame.Hz значение Hz
296         Цикл — for (int32 i = 0; i < VsyncQueue.Num(); ++i)
298           Объявляет — uint64 EntryCycles = VsyncQueue[i].Cycles;
299           Объявляет — uint64 FlipCycles = static_cast<uint64>(NewFlipFrame.VBlankTimeInCycles);
301           Объявляет — uint64 Diff = (NewFlipFrame.VBlankTimeInCycles > VsyncQueue[i].Cycles) ? NewFlipFrame.VBlankTimeInCycles - VsyncQueue[i].Cycles : VsyncQueue[i].Cycles - NewFlipFrame.VBlankTimeInCycles;
303           Если (Diff <= VsyncMatchEpsilon)
305             Вызывает VsyncQueue.RemoveAt(i, EAllowShrinking::No)
306             Выходит из ближайшего цикла или switch — break;
310         Вызывает RHIFrameInfoSetVsyncDetails(NewFlipFrame)
312         Записывает в LastFlipFrame значение NewFlipFrame
313         Записывает в LastStats значение stats
316     Иначе
319       Записывает в Output значение nullptr
324 Возвращает 0
```

<a id="sym-1518451"></a>

## FRHIFrameFlipStatTrackingRunnable::Stop

Source/Runtime/RHICore/Private/DXGIUtilities.cpp, строка 328 · function

```
void FRHIFrameFlipStatTrackingRunnable::Stop()
```

Выполняет присваивание bRun из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в bRun значение false
```

<a id="sym-1518452"></a>

## IMPLEMENT_MODULE

Source/Runtime/RHICore/Private/RHICore.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RHICore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1518453"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RHICore/Private/RHICore.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogRHICore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1518454"></a>

## UE::RHICore::ResolveRenderPassTargets

Source/Runtime/RHICore/Private/RHICore.cpp, строка 19 · function

```
void UE::RHICore::ResolveRenderPassTargets(const FRHIRenderPassInfo & RenderPassInfo,TFunction<void (FResolveTextureInfo)> ResolveFunction)
```

AST · строки 19–48

```
21 Объявляет — const auto ResolveTexture = [&](FResolveTextureInfo ResolveInfo) { if (!ResolveInfo.SourceTexture || !ResolveInfo.DestTexture || ResolveInfo.SourceTexture == ResolveInfo.DestTexture) { return; } const FRHITextureDesc& SourceDesc = ResolveInfo.SourceTexture->GetDesc(); const FRHITextureDesc& DestDesc = ResolveInfo.DestTexture->GetDesc(); check(SourceDesc.Format == DestDesc.Format); check(SourceDesc.Extent == DestDesc.Extent); check(SourceDesc.IsMultisample() && !DestDesc.IsMultisample()); check(SourceDesc.Format != PF_DepthStencil || (SourceDesc.IsTexture2D() && DestDesc.IsTexture2D())); check(!SourceDesc.IsTexture3D() && !DestDesc.IsTexture3D()); ResolveFunction(ResolveInfo); };
40 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; ++Index)
42   Объявляет — const auto& RTV = RenderPassInfo.ColorRenderTargets[Index];
43   Вызывает ResolveTexture({ RTV.RenderTarget, RTV.ResolveTarget, RTV.MipIndex, RTV.ArraySlice, RenderPassInfo.ResolveRect })
46 Объявляет — const auto& DSV = RenderPassInfo.DepthStencilRenderTarget;
47 Вызывает ResolveTexture({ DSV.DepthStencilTarget, DSV.ResolveTarget, 0, 0, RenderPassInfo.ResolveRect })
```

<a id="sym-1518455"></a>

## UE::RHICore::ResolveRenderPassTargets::__anon57919e1a0102

Source/Runtime/RHICore/Private/RHICore.cpp, строка 22 · function

```
UE::RHICore::ResolveRenderPassTargets::__anon57919e1a0102(FResolveTextureInfo ResolveInfo)
```

Лямбда AST · строки 22–38

```
21 Захват лямбды — [&]
23 Если (!ResolveInfo.SourceTexture || !ResolveInfo.DestTexture || ResolveInfo.SourceTexture == ResolveInfo.DestTexture)
25   Завершает вызов без значения
28 Объявляет — const FRHITextureDesc& SourceDesc = ResolveInfo.SourceTexture->GetDesc();
29 Объявляет — const FRHITextureDesc& DestDesc = ResolveInfo.DestTexture->GetDesc();
31 Вызывает check(SourceDesc.Format == DestDesc.Format)
32 Вызывает check(SourceDesc.Extent == DestDesc.Extent)
33 Вызывает check(SourceDesc.IsMultisample() && !DestDesc.IsMultisample())
34 Вызывает check(SourceDesc.Format != PF_DepthStencil || (SourceDesc.IsTexture2D() && DestDesc.IsTexture2D()))
35 Вызывает check(!SourceDesc.IsTexture3D() && !DestDesc.IsTexture3D())
37 Вызывает ResolveFunction(ResolveInfo)
```

<a id="sym-1518456"></a>

## UE::RHICore::AdjustViewInfoDimensionForNarrowing

Source/Runtime/RHICore/Private/RHICore.cpp, строка 50 · function

```
FRHIViewDesc::EDimension UE::RHICore::AdjustViewInfoDimensionForNarrowing(const FRHIViewDesc::FTexture::FViewInfo & ViewInfo,const FRHITextureDesc & TextureDesc)
```

AST · строки 50–62

```
52 Объявляет — FRHIViewDesc::EDimension ViewInfoDimension = ViewInfo.Dimension;
55 Если (ViewInfoDimension == FRHIViewDesc::EDimension::Texture2D && (TextureDesc.IsTextureCube() || TextureDesc.IsTextureArray()))
57   Записывает в ViewInfoDimension значение FRHIViewDesc::EDimension::Texture2DArray
58   Вызывает ensureAlwaysMsgf(ViewInfo.ArrayRange.Num == 1 || TextureDesc.ArraySize == 1, TEXT("Trying to create a 2D SRV with more than 1 element"))
61 Возвращает ViewInfoDimension
```

<a id="sym-1518457"></a>

## UE::RHICore::AllowVendorDevice

Source/Runtime/RHICore/Private/RHICore.cpp, строка 64 · function

```
bool UE::RHICore::AllowVendorDevice()
```

AST · строки 64–68

```
66 Объявляет — static const bool bAllowVendorDevice = !FParse::Param(FCommandLine::Get(), TEXT("novendordevice"));
67 Возвращает bAllowVendorDevice
```

<a id="sym-1518458"></a>

## UE::RHICore::AreRayTracingShadersEnabled

Source/Runtime/RHICore/Private/RHICore.cpp, строка 70 · function

```
bool UE::RHICore::AreRayTracingShadersEnabled()
```

AST · строки 70–93

```
72 Объявляет — struct FInit { bool bEnableRayTracingShaders = true; FInit() { FString ModeString; GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("RayTracingMode"), ModeString, GEngineIni); if (ModeString.Equals(TEXT("Inline"), ESearchCase::IgnoreCase)) { bEnableRayTracingShaders = false; } else if (ModeString.Equals(TEXT("Full"), ESearchCase::IgnoreCase)) { bEnableRayTracingShaders = true; } } } static Init;
92 Возвращает Init.bEnableRayTracingShaders
```

<a id="sym-1518459"></a>

## UE::RHICore::AreRayTracingShadersEnabled::FInit::FInit

Source/Runtime/RHICore/Private/RHICore.cpp, строка 75 · function

```
UE::RHICore::AreRayTracingShadersEnabled::FInit::FInit()
```

AST · строки 75–88

```
77 Объявляет — FString ModeString;
78 Вызывает GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("RayTracingMode"), ModeString, GEngineIni)
80 Если (ModeString.Equals(TEXT("Inline"), ESearchCase::IgnoreCase))
82   Записывает в bEnableRayTracingShaders значение false
84 Иначе
84   Если (ModeString.Equals(TEXT("Full"), ESearchCase::IgnoreCase))
86     Записывает в bEnableRayTracingShaders значение true
```

<a id="sym-1518460"></a>

## UE::RHICore::GetBindlessConfigurationOnStartup

Source/Runtime/RHICore/Private/RHICore.cpp, строка 98 · function

```
ERHIBindlessConfiguration UE::RHICore::GetBindlessConfigurationOnStartup(EShaderPlatform Platform)
```

Границы Ctags · строки 98–120

```
100 Если (!FDataDrivenShaderPlatformInfo::GetSupportsBindless(Platform))
102   Возвращает ERHIBindlessConfiguration::Disabled
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (TOptional<ERHIBindlessConfiguration> ForcedBindlessConfiguration = RHIGetForcedBindlessConfiguration())
108     Возвращает ForcedBindlessConfiguration.GetValue()
112 Объявляет — ERHIBindlessConfiguration BindlessConfiguration = ERHIBindlessConfiguration::Disabled;
114 Если (const FConfigValue* ConfigValue = UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform(GConfig, Platform, TEXTVIEW("BindlessConfiguration")))
116   Вызывает GetBindlessConfigurationFromString(ConfigValue->GetValue(), BindlessConfiguration)
119 Возвращает BindlessConfiguration
```

<a id="sym-1518461"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 30 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogIntelBreadcrumbs,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1518462"></a>

## UE::RHICore::Intel::GPUCrashDumps::IsEnabled

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 75 · function

```
bool UE::RHICore::Intel::GPUCrashDumps::IsEnabled()
```

AST · строки 75–78

```
77 Возвращает bEnabled
```

<a id="sym-1518463"></a>

## UE::RHICore::Intel::GPUCrashDumps::ResolveMarkerCb

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 80 · function

```
void UE::RHICore::Intel::GPUCrashDumps::ResolveMarkerCb(const void * pBuffer,const uint32_t bufferSize,void * pPrivateData,void ** ppResolvedBuffer,uint32_t * pResolvedBufferSize)
```

AST · строки 80–111

```
82 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
83   Объявляет — void* Ptr = nullptr;
84   Если (bufferSize != sizeof(Ptr))
86     Записывает в *ppResolvedBuffer значение const_cast<TCHAR*>(TEXT(""))
87     Записывает в *pResolvedBufferSize значение 0
88     Завершает вызов без значения
91   Вызывает FMemory::Memcpy(&Ptr, pBuffer, sizeof(Ptr))
93   Объявляет — FRHIBreadcrumbNode const* Breadcrumb = static_cast<FRHIBreadcrumbNode const*>(Ptr);
94   Если (Breadcrumb == FRHIBreadcrumbNode::Sentinel)
96     Записывает в *ppResolvedBuffer значение const_cast<TCHAR*>(RootNodeName)
97     Записывает в *pResolvedBufferSize значение sizeof(RootNodeName)
99   Иначе
102     Объявляет — FRHIBreadcrumb::FBuffer* Buffer = new FRHIBreadcrumb::FBuffer;
103     Вызывает NameStorage.Add(Buffer)
105     Объявляет — TCHAR const* NameStr = Breadcrumb->GetTCHAR(*Buffer);
107     Записывает в *ppResolvedBuffer значение const_cast<TCHAR*>(NameStr)
108     Записывает в *pResolvedBufferSize значение (FCString::Strlen(NameStr) + 1) * sizeof(TCHAR)
```

<a id="sym-1518464"></a>

## UE::RHICore::Intel::GPUCrashDumps::InitializeBeforeDeviceCreation

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 114 · function

```
void UE::RHICore::Intel::GPUCrashDumps::InitializeBeforeDeviceCreation(uint32 DeviceId)
```

AST · строки 114–154

```
116 Если (!UE::RHI::ShouldEnableGPUCrashFeature(*CVarIntelCrashDumps, TEXT("intelbreadcrumbs")))
118   Вызывает UE_LOGF(LogIntelBreadcrumbs, Log, "Intel Breadcrumbs is explicitly disabled. Intel Breadcrumbs initialization skipped...")
119   Завершает вызов без значения
122 Обновляет Flags операцией |= с ( CVarIntelCrashDumps_Markers->GetInt() > 0 ) ? INTC_GPU_CRASH_FLAG_MARKERS : 0
123 Обновляет Flags операцией |= с ( CVarIntelCrashDumps_Resources->GetInt() > 0 ) ? INTC_GPU_CRASH_FLAG_RESOURCE_TRACKING : 0
124 Обновляет Flags операцией |= с ( CVarIntelCrashDumps_Callstack->GetInt() > 0 ) ? INTC_GPU_CRASH_FLAG_CALL_STACK : 0
126 Если ( FAILED( INTC_LoadExtensionsLibrary( false, (uint32)EGpuVendorId::Intel, DeviceId ) ) )
128   Вызывает UE_LOGF( LogIntelBreadcrumbs, Log, "Failed to load Intel Extensions Library (Intel Breadcrumbs)" )
129   Завершает вызов без значения
133 Объявляет — HRESULT hr = INTC_EnableGpuCrashDumps( (INTC_GPU_CRASH_FLAGS)( Flags ), { nullptr, nullptr, &ResolveMarkerCb }, nullptr );
142 Если (hr != S_OK)
144   Вызывает UE_LOGF(LogIntelBreadcrumbs, Log, "Intel Breadcrumbs enabling failed to enable GPU Crash Dumps [hr=0x%08x].", hr)
145   Если ( hr == E_NOINTERFACE )
147     Вызывает UE_LOGF( LogIntelBreadcrumbs, Log, "Intel Breadcrumbs not implemented in the Intel Extensions library")
149   Завершает вызов без значения
152 Записывает в bEnabled значение true
153 Вызывает UE_LOGF(LogIntelBreadcrumbs, Log, "Intel Breadcrumbs Enabled!")
```

<a id="sym-1518465"></a>

## UE::RHICore::Intel::GPUCrashDumps::CollectBreadcrumbNodes

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 156 · function

```
void UE::RHICore::Intel::GPUCrashDumps::CollectBreadcrumbNodes()
```

AST · строки 156–275

```
158 Операция — using EState = FGPUBreadcrumbCrashData::EState;
159 Операция — struct FBreadcrumbNode { TOptional<EState> State{}; FString Name; TArray<FBreadcrumbNode> Children; }
167 Объявляет — FBreadcrumbNode Root;
168 Объявляет — TArray<FBreadcrumbNode*> ParentChain = { &Root };
169 Объявляет — FGPUBreadcrumbCrashData CrashData( TEXT( "Intel Breadcrumbs" ) );
172 Если (CrashDumpInfo == nullptr )
174   Завершает вызов без значения
176 Цикл — for( uint32_t section = 0; section < CrashDumpInfo->crashDumpSectionCount; section++ )
179   Если ( CrashDumpInfo->pCrashDumpSections[ section ].sectionType != INTC_CRASHDUMP_SECTION_TYPE_MARKERS )
181     Переходит к следующей итерации — continue;
184   Объявляет — INTC_CRASHDUMP_SECTION* Section = &CrashDumpInfo->pCrashDumpSections[ section ];
185   Объявляет — ERHIPipeline Pipeline = ERHIPipeline::None;
188   Если ( FCString::Strlen( Section->pSectionInfo ) > 0 )
190     Если ( FCString::Strcmp( Section->pSectionInfo, TEXT( "3D Queue" ) ) == 0 )
192       Записывает в Pipeline значение ERHIPipeline::Graphics
194     Иначе
194       Если ( FCString::Strcmp( Section->pSectionInfo, TEXT( "Compute Queue" ) ) == 0 )
196         Записывает в Pipeline значение ERHIPipeline::AsyncCompute
198       Иначе
201         Переходит к следующей итерации — continue;
204   Иначе
207     Переходит к следующей итерации — continue;
211   Цикл — for ( uint32_t i = 0; i < Section->dataEntryCount; i++ )
213     Объявляет — INTC_CRASHDUMP_BREADCRUMB_DATA Breadcrumb = reinterpret_cast<INTC_CRASHDUMP_BREADCRUMB_DATA*>( Section->pDataEntry )[ i ];
215     Если ( (Breadcrumb.eventType & INTC_EVENT_MARKER_BEGIN) && !(Breadcrumb.eventType & INTC_EVENT_MARKER_END))
218       Объявляет — FBreadcrumbNode& BreadcrumbNode = ParentChain.Last()->Children.Emplace_GetRef();
219       Записывает в BreadcrumbNode.Name значение Breadcrumb.pMarkerName ? Breadcrumb.pMarkerName : TEXT( "Unknown event" )
220       Записывает в BreadcrumbNode.State значение Breadcrumb.completed ? EState::Active : EState::NotStarted
222       Вызывает ParentChain.Push( &BreadcrumbNode )
224     Иначе
224       Если ( ( Breadcrumb.eventType & INTC_EVENT_MARKER_END ) && !( Breadcrumb.eventType & INTC_EVENT_MARKER_BEGIN ) )
226         Объявляет — FBreadcrumbNode* Parent = ParentChain.Pop();
227         Если ( !Parent->State.IsSet() )
229           Завершает вызов без значения
232         Если ( Breadcrumb.completed && Parent->State == EState::Active )
234           Записывает в Parent->State значение EState::Finished
237       Иначе
239         Объявляет — FBreadcrumbNode& BreadcrumbNode = ParentChain.Last()->Children.Emplace_GetRef();
240         Записывает в BreadcrumbNode.Name значение FString::Printf( TEXT( "[%s]" ), Breadcrumb.pMarkerName ? Breadcrumb.pMarkerName : TEXT( "Unknown event" ) )
241         Записывает в BreadcrumbNode.State значение Breadcrumb.completed ? EState::Finished : EState::NotStarted
247   Если ( !Root.Children.IsEmpty() )
249     Объявляет — FGPUBreadcrumbCrashData::FSerializer Serializer;
250     Перебор — for( FBreadcrumbNode const& ActualRoot : Root.Children )
252       Объявляет — auto Recurse = [&]( FBreadcrumbNode const& Current, auto& Recurse ) -> void { Serializer.BeginNode( Current.Name, *Current.State ); for( FBreadcrumbNode const& Child : Current.Children ) { Recurse( Child, Recurse ); } Serializer.EndNode(); };
263       Вызывает Recurse( ActualRoot, Recurse )
267     Вызывает CrashData.Queues.FindOrAdd( FString::Printf( TEXT( "%s Queue 0" ), *GetRHIPipelineName( Pipeline ) ), Serializer.GetResult() )
271 Если ( CrashData.Queues.Num() )
273   Вызывает FGenericCrashContext::SetGPUBreadcrumbs( MoveTemp( CrashData ) )
```

<a id="sym-1518466"></a>

## UE::RHICore::Intel::GPUCrashDumps::CollectBreadcrumbNodes::__anonfb02a5400102

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 253 · function

```
void UE::RHICore::Intel::GPUCrashDumps::CollectBreadcrumbNodes::__anonfb02a5400102( FBreadcrumbNode const& Current, auto& Recurse )
```

Лямбда AST · строки 253–262

```
252 Захват лямбды — [&]
254 Вызывает Serializer.BeginNode( Current.Name, *Current.State )
256 Перебор — for( FBreadcrumbNode const& Child : Current.Children )
258   Вызывает Recurse( Child, Recurse )
261 Вызывает Serializer.EndNode()
```

<a id="sym-1518467"></a>

## UE::RHICore::Intel::GPUCrashDumps::WriteCrashDump

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 277 · function

```
void UE::RHICore::Intel::GPUCrashDumps::WriteCrashDump(const INTC_CRASHDUMP_SECTION * Section)
```

AST с фрагментами · строки 277–298

```
279 Объявляет — FString OutputLog;
280 Объявляет — TOptional<FString> DumpPath = FPaths::Combine( FPaths::ProjectLogDir(), FString::Printf( TEXT( "%s.%s.intel-gpudmp" ), GDynamicRHI->GetNonValidationRHI()->GetName(), *FDateTime::Now().ToString() ) );
285 Вызывает UE_LOGF( LogIntelBreadcrumbs, Display, "Writing Intel Breadcrumbs [%ls] to %ls...", Section->pSectionInfo, *DumpPath.GetValue() )
286 Если ( FArchive* Writer = IFileManager::Get().CreateFileWriter( *DumpPath.GetValue() ) )
288   Вызывает Writer->Serialize( const_cast<void*>( Section->pDataEntry ), Section->dataEntryCount )
289   Если ( Writer->Close() )
291     Вызывает UE_LOGF( LogIntelBreadcrumbs, Display, "\tIntel Breadcrumbs GPU [%ls] file written!", Section->pSectionInfo )
293   Иначе
295     Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "\tFailed to create file: %ls", *DumpPath.GetValue() )
```

<a id="sym-1518468"></a>

## UE::RHICore::Intel::GPUCrashDumps::OnGPUCrash

Source/Runtime/RHICore/Private/RHICoreIntelBreadcrumbs.cpp, строка 300 · function

```
bool UE::RHICore::Intel::GPUCrashDumps::OnGPUCrash()
```

AST · строки 300–406

```
302 Если (!IsEnabled())
304   Возвращает false
307 Объявляет — const double StartTime = FPlatformTime::Seconds();
308 Объявляет — const double EndTime = StartTime + CVarIntelCrashDumps_DumpWaitTime->GetFloat();
309 Объявляет — uint32 NumTries = 0;
311 Объявляет — HRESULT hr;
312 Объявляет — INTC_CRASHDUMP_STATUS Status;
315 Цикл с условием — while (true)
318   Если ( FAILED( hr = INTC_GetGpuCrashDump( Status ) ) )
320     Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "Intel Breadcrumbs GPU Crash Dump error: HRESULT = 0x%08x", hr )
321     Возвращает false
325   Если ( Status == INTC_CRASHDUMP_STATUS_NOT_READY )
327     Операция — NumTries++
328     Если ( NumTries == 1 )
330       Вызывает UE_LOGF( LogIntelBreadcrumbs, Warning, "Intel Breadcrumbs GPU Crash Dump not ready..." )
334     Если ( FPlatformTime::Seconds() >= EndTime )
336       Вызывает UE_LOGF( LogIntelBreadcrumbs, Warning, "Intel Breadcrumbs GPU Crash Dump processing - timeout!" )
337       Возвращает false
339     Вызывает FPlatformProcess::Sleep( 0.01f )
340     Переходит к следующей итерации — continue;
343   Вызывает UE_LOGF(LogIntelBreadcrumbs, Warning, "Intel Breadcrumbs GPU Crash Dump processed!" )
344   Выходит из ближайшего цикла или switch — break;
348 Если ( FAILED( hr = INTC_RetrieveGpuCrashDump( CrashDumpInfo ) ) )
350   Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "Intel Breadcrumbs GPU Crash Dump retreival error: HRESULT = 0x%08x", hr )
351   Возвращает false
355 Если ( CrashDumpInfo->crashDumpSectionCount == 0 )
357   Вызывает UE_LOGF(LogIntelBreadcrumbs, Error, "Intel Breadcrumbs GPU Crash Dump has no sections!")
358   Возвращает false
362 Цикл — for( uint32 section = 0; section < CrashDumpInfo->crashDumpSectionCount; section++ )
364   Объявляет — INTC_CRASHDUMP_SECTION* Section = &CrashDumpInfo->pCrashDumpSections[section];
367   Если ( Section->sectionType == INTC_CRASHDUMP_SECTION_TYPE_BLOB )
369     Вызывает WriteCrashDump( Section )
370     Выходит из ближайшего цикла или switch — break;
375 Объявляет — TArray<TCHAR> Report;
376 Объявляет — uint32 ReportSize = 0;
379 Если ( INTC_DecodeGpuCrashDump( nullptr, ReportSize ) == S_OK )
381   Если ( ReportSize == 0 )
383     Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "Intel Breadcrumbs GPU Crash Dump is empty." )
384     Возвращает true
388   Вызывает Report.AddUninitialized( ReportSize )
389   Если ( INTC_DecodeGpuCrashDump( Report.GetData(), ReportSize ) == S_OK )
391     Вызывает UE_LOGF( LogIntelBreadcrumbs, Display, "\n%ls", Report.GetData() )
393   Иначе
395     Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "Failed to decode Intel Breadcrumbs GPU Crash Dump." )
398 Иначе
400   Вызывает UE_LOGF( LogIntelBreadcrumbs, Error, "Failed to decode Intel Breadcrumbs GPU Crash Dump." )
403 Вызывает CollectBreadcrumbNodes()
405 Возвращает true
```

<a id="sym-1518469"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 36 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogNvidiaAftermath,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1518470"></a>

## UE::RHICore::Nvidia::Aftermath::IsEnabled

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 175 · function

```
bool UE::RHICore::Nvidia::Aftermath::IsEnabled()
```

AST · строки 175–175

```
175 Возвращает bEnabled
```

<a id="sym-1518471"></a>

## UE::RHICore::Nvidia::Aftermath::IsShaderRegistrationEnabled

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 176 · function

```
bool UE::RHICore::Nvidia::Aftermath::IsShaderRegistrationEnabled()
```

AST · строки 176–176

```
176 Возвращает bEnabled && CVarAftermath_ShaderRegistration->GetInt()
```

<a id="sym-1518472"></a>

## UE::RHICore::Nvidia::Aftermath::IsResourceTrackingEnabled

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 177 · function

```
bool UE::RHICore::Nvidia::Aftermath::IsResourceTrackingEnabled()
```

AST · строки 177–177

```
177 Возвращает bEnabled && (Flags & GFSDK_Aftermath_FeatureFlags_EnableResourceTracking)
```

<a id="sym-1518473"></a>

## UE::RHICore::Nvidia::Aftermath::AreMarkersEnabled

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 178 · function

```
bool UE::RHICore::Nvidia::Aftermath::AreMarkersEnabled()
```

AST · строки 178–178

```
178 Возвращает bEnabled && (Flags & GFSDK_Aftermath_FeatureFlags_EnableMarkers)
```

<a id="sym-1518474"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDump

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 180 · prototype

```
void GFSDK_AFTERMATH_CALL UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDump(const void * GPUCrashDumpData,const uint32_t GPUCrashDumpSize,void * UserData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518481)

<a id="sym-1518475"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDumpDesc

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 181 · prototype

```
void GFSDK_AFTERMATH_CALL UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDumpDesc(PFN_GFSDK_Aftermath_AddGpuCrashDumpDescription AddValue,void * UserData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518482)

<a id="sym-1518476"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_ShaderDebugInfo

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 182 · prototype

```
void GFSDK_AFTERMATH_CALL UE::RHICore::Nvidia::Aftermath::Callback_ShaderDebugInfo(const void * ShaderDebugInfo,const uint32 ShaderDebugInfoSize,void * UserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1518477"></a>

## UE::RHICore::Nvidia::Aftermath::LoadAftermathDLL

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 185 · function

```
void UE::RHICore::Nvidia::Aftermath::LoadAftermathDLL()
```

AST · строки 185–225

```
187 Ветка препроцессора — #if AFTERMATH_DISABLE_DUE_TO_ASAN
188   Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Nvidia Aftermath is not compatible with Windows ASAN builds, so it is disabled.")
189   Ветка препроцессора — #else
190     Если (GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D11)
192       Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Nvidia Aftermath is disabled in D3D11 due to instability issues.")
193       Завершает вызов без значения
196     Если (!AllowVendorDevice())
198       Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Vendor devices disallowed. Aftermath initialization skipped.")
199       Завершает вызов без значения
202     Если (!UE::RHI::ShouldEnableGPUCrashFeature(*CVarAftermath, TEXT("nvaftermath")))
204       Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Nvidia Aftermath is explicitly disabled. Aftermath initialization skipped.")
205       Завершает вызов без значения
208     Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
209       Объявляет — const TCHAR* AftermathDLLName = TEXT("GFSDK_Aftermath_Lib.arm64.dll");
210       Ветка препроцессора — #else
211         Объявляет — const TCHAR* AftermathDLLName = TEXT("GFSDK_Aftermath_Lib.x64.dll");
214     Объявляет — const FString AftermathBinariesRoot = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/NVIDIA/NVaftermath/Win64/");
216     Вызывает FPlatformProcess::PushDllDirectory(*AftermathBinariesRoot)
217     Записывает в DllHandle значение FPlatformProcess::GetDllHandle(AftermathDLLName)
218     Вызывает FPlatformProcess::PopDllDirectory(*AftermathBinariesRoot)
220     Если (DllHandle == nullptr)
222       Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Failed to load %ls", AftermathDLLName)
```

<a id="sym-1518478"></a>

## UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 227 · function

```
void UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback(FAssociateShadersFunc ShaderAssociateFunc)
```

AST · строки 227–230

```
229 Записывает в GLateShaderAssociateFunc значение MoveTemp(ShaderAssociateFunc)
```

<a id="sym-1518479"></a>

## UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 232 · function

```
void UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation()
```

AST · строки 232–282

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation)
236 Вызывает LoadAftermathDLL()
238 Если (!DllHandle)
239   Завершает вызов без значения
241 Объявляет — static constexpr uint32 AllFlags = GFSDK_Aftermath_FeatureFlags_EnableMarkers | GFSDK_Aftermath_FeatureFlags_EnableResourceTracking | GFSDK_Aftermath_FeatureFlags_CallStackCapturing | GFSDK_Aftermath_FeatureFlags_GenerateShaderDebugInfo | GFSDK_Aftermath_FeatureFlags_EnableShaderErrorReporting ;
249 Записывает в Flags значение GFSDK_Aftermath_FeatureFlags_Minimum
250 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvaftermathmarkers" )) || (CVarAftermath_Markers ->GetInt())) ? GFSDK_Aftermath_FeatureFlags_EnableMarkers : 0
251 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvaftermathresources" )) || (CVarAftermath_Resources ->GetInt())) ? GFSDK_Aftermath_FeatureFlags_EnableResourceTracking : 0
252 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvaftermathcallstack" )) || (CVarAftermath_Callstack ->GetInt())) ? GFSDK_Aftermath_FeatureFlags_CallStackCapturing : 0
253 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvAftermathDumpShaderDebugInfo" )) || (CVarAftermath_DumpShaderDebugInfo ->GetInt())) ? GFSDK_Aftermath_FeatureFlags_GenerateShaderDebugInfo : 0
254 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvAftermathShaderErrorReporting")) || (CVarAftermath_ShaderErrorReporting->GetInt())) ? GFSDK_Aftermath_FeatureFlags_EnableShaderErrorReporting : 0
255 Обновляет Flags операцией |= с (FParse::Param(FCommandLine::Get(), TEXT("nvaftermathall" )) || (CVarAftermath_TrackAll ->GetInt())) ? AllFlags : 0
257 Объявляет — GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags WatchedAPIFlags = GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags_DX;
258 Если (GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Vulkan)
260   Записывает в WatchedAPIFlags значение GFSDK_Aftermath_GpuCrashDumpWatchedApiFlags_Vulkan
263 Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_EnableGpuCrashDumps( GFSDK_Aftermath_Version_API, WatchedAPIFlags, GFSDK_Aftermath_GpuCrashDumpFeatureFlags_DeferDebugInfoCallbacks, &Callback_GpuCrashDump, (Flags & GFSDK_Aftermath_FeatureFlags_GenerateShaderDebugInfo) ? &Callback_ShaderDebugInfo : nullptr, &Callback_GpuCrashDumpDesc, nullptr, // ResolveMarkerCb - Markers are resolved after dump creation nullptr // user data );
274 Если (Result != GFSDK_Aftermath_Result_Success)
276   Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Aftermath crash dumping failed to initialize (%x).", Result)
277   Завершает вызов без значения
280 Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Aftermath initialized")
281 Записывает в bEnabled значение true
```

<a id="sym-1518480"></a>

## UE::RHICore::Nvidia::Aftermath::InitializeDevice

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 284 · function

```
bool UE::RHICore::Nvidia::Aftermath::InitializeDevice(TFunctionRef<uint32 (uint32)> InitCallback)
```

AST с фрагментами · строки 284–332

```
286 Операция — ON_SCOPE_EXIT { FGenericCrashContext::SetEngineData(TEXT("RHI.Aftermath"), bEnabled ? TEXT("true") : TEXT("false")); }
291 Если (!bEnabled)
293   Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Aftermath is not loaded.")
294   Возвращает false
297 Если (!IsRHIDeviceNVIDIA())
299   Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Skipping aftermath initialization on non-Nvidia device.")
300   Записывает в bEnabled значение false
301   Возвращает false
304 Объявляет — GFSDK_Aftermath_Result Result = (GFSDK_Aftermath_Result)InitCallback(Flags);
305 Если (Result != GFSDK_Aftermath_Result_Success)
307   Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Aftermath enabled but failed to initialize (%x).", Result)
308   Записывает в bEnabled значение false
309   Возвращает false
312 Вызывает UE_LOGF(LogNvidiaAftermath, Log, "Aftermath enabled. Active feature flags: ")
313 Цикл — for (uint32 LowestBit, Bits = Flags; Bits; Bits ^= LowestBit)
315   Записывает в LowestBit значение Bits & (-int32(Bits))
317   Выбор ветви — switch (LowestBit)
319     Ветка GFSDK_Aftermath_FeatureFlags_EnableMarkers
319       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: EnableMarkers")
319       Выходит из ближайшего цикла или switch — break;
320     Ветка GFSDK_Aftermath_FeatureFlags_EnableResourceTracking
320       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: EnableResourceTracking")
320       Выходит из ближайшего цикла или switch — break;
321     Ветка GFSDK_Aftermath_FeatureFlags_CallStackCapturing
321       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: CallStackCapturing")
321       Выходит из ближайшего цикла или switch — break;
322     Ветка GFSDK_Aftermath_FeatureFlags_GenerateShaderDebugInfo
322       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: GenerateShaderDebugInfo")
322       Выходит из ближайшего цикла или switch — break;
323     Ветка GFSDK_Aftermath_FeatureFlags_EnableShaderErrorReporting
323       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: EnableShaderErrorReporting")
323       Выходит из ближайшего цикла или switch — break;
325     Ветка default
326       Вызывает UE_LOGF(LogNvidiaAftermath, Log, " - Feature: Unknown flag: 0x%08x", LowestBit)
327       Выходит из ближайшего цикла или switch — break;
331 Возвращает true
```

<a id="sym-1518481"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDump

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 335 · function

```
void GFSDK_AFTERMATH_CALL UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDump(const void * GPUCrashDumpData,const uint32_t GPUCrashDumpSize,void * UserData)
```

AST · строки 335–343

```
337 Объявляет — FScopeLock Lock(&CrashIntermediates.Lock);
340 Объявляет — TArray<uint8>& Data = CrashIntermediates.CrashDumps.Emplace_GetRef().Data;
341 Вызывает Data.SetNumUninitialized(GPUCrashDumpSize)
342 Вызывает FMemory::Memcpy(Data.GetData(), GPUCrashDumpData, GPUCrashDumpSize)
```

<a id="sym-1518482"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDumpDesc

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 346 · function

```
void GFSDK_AFTERMATH_CALL UE::RHICore::Nvidia::Aftermath::Callback_GpuCrashDumpDesc(PFN_GFSDK_Aftermath_AddGpuCrashDumpDescription AddValue,void * UserData)
```

AST · строки 346–355

```
348 Вызывает AddValue(GFSDK_Aftermath_GpuCrashDumpDescriptionKey_ApplicationName, TCHAR_TO_UTF8(*FPlatformCrashContext::GetCrashGameName()))
349 Вызывает AddValue(GFSDK_Aftermath_GpuCrashDumpDescriptionKey_ApplicationVersion, TCHAR_TO_UTF8(FApp::GetBuildVersion()))
351 Объявляет — FPlatformCrashContext CrashContext(ECrashContextType::GPUCrash, TEXT("Aftermath crash dump"));
352 Вызывает CrashContext.SerializeContentToBuffer()
353 Объявляет — const FString& Buffer = CrashContext.GetBuffer();
354 Вызывает AddValue(GFSDK_Aftermath_GpuCrashDumpDescriptionKey_UserDefined + 0, TCHAR_TO_UTF8(*Buffer))
```

<a id="sym-1518483"></a>

## UE::RHICore::Nvidia::Aftermath::Callback_ShaderDebugInfo

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 358 · function

```
void UE::RHICore::Nvidia::Aftermath::Callback_ShaderDebugInfo(const void * ShaderDebugInfo,const uint32 ShaderDebugInfoSize,void * UserData)
```

AST · строки 358–382

```
361 Объявляет — GFSDK_Aftermath_ShaderDebugInfoIdentifier Identifier = {};
362 Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GetShaderDebugInfoIdentifier(GFSDK_Aftermath_Version_API, ShaderDebugInfo, ShaderDebugInfoSize, &Identifier);
364 Если (Result == GFSDK_Aftermath_Result_Success)
367   Объявляет — const FString Filename = FPaths::ProjectLogDir() / *FString::Printf(TEXT("%016llX-%016llX.nvdbg"), Identifier.id[0], Identifier.id[1]);
368   Объявляет — TUniquePtr<FArchive> Writer = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filename));
369   Если (Writer)
371     Вызывает Writer->Serialize((void*)ShaderDebugInfo, ShaderDebugInfoSize)
372     Вызывает Writer->Close()
376   Вызывает FGenericCrashContext::AddFile(Filename)
379   Объявляет — FScopeLock Lock(&CrashIntermediates.Lock);
380   Вызывает CrashIntermediates.ShaderDebugLookup.Add(Identifier.id[0], TArray(static_cast<const uint8*>(ShaderDebugInfo), ShaderDebugInfoSize))
```

<a id="sym-1518484"></a>

## UE::RHICore::Nvidia::Aftermath::AppendGpuCrashShaderBinaryInfo

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 384 · function

```
void UE::RHICore::Nvidia::Aftermath::AppendGpuCrashShaderBinaryInfo(GFSDK_Aftermath_GpuCrashDump_Decoder Decoder,const GFSDK_Aftermath_GpuCrashDump_ShaderInfo & Shader,FCrashResult & CrashResult)
```

AST · строки 384–424

```
386 Объявляет — GFSDK_Aftermath_ShaderBinaryHash BinaryHash;
388 Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GetShaderHashForShaderInfo(Decoder, &Shader, &BinaryHash);
389 Если (Result != GFSDK_Aftermath_Result_Success)
391   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\t! Failed to get binary hash (%u)"), static_cast<uint32>(Result))
392   Завершает вызов без значения
396 Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tAftermath Binary Hash = %llu"), BinaryHash.hash)
398 Объявляет — FShaderDebugInfo* Candidate = ShaderRegistration.ShaderBinaryToDebugHash.Find(BinaryHash.hash);
399 Если (!Candidate)
401   Обновляет CrashResult.OutputLog операцией += с TEXT("\n\t\t\t! Failed to associate Aftermath hash")
402   Завершает вызов без значения
405 Если (!Candidate->DebugName.IsEmpty())
407   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tDebugName = '%s'"), *Candidate->DebugName)
410 Если (!Candidate->DebugData.FunctionName.IsEmpty())
412   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tFunction = %s"), *Candidate->DebugData.FunctionName)
415 Если (!Candidate->DebugData.PDBName.IsEmpty())
417   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tShader PDB = %s"), *Candidate->DebugData.PDBName)
420 Если (!Candidate->DebugData.Hash.IsEmpty())
422   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tShader Hash = %s"), *Candidate->DebugData.Hash)
```

<a id="sym-1518485"></a>

## UE::RHICore::Nvidia::Aftermath::AppendGpuCrashShaderInfo

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 426 · function

```
void UE::RHICore::Nvidia::Aftermath::AppendGpuCrashShaderInfo(GFSDK_Aftermath_GpuCrashDump_Decoder Decoder,FCrashResult & CrashResult)
```

AST · строки 426–530

```
428 Объявляет — uint32 ShaderCount = 0;
430 Объявляет — FScopeLock Lock(&ShaderRegistration.Lock);
433 Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfoCount(Decoder, &ShaderCount);
434 Если (Result != GFSDK_Aftermath_Result_Success)
436   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to get shader count (%u)."), static_cast<uint32>(Result))
437   Завершает вызов без значения
440 Если (!ShaderCount)
442   Обновляет CrashResult.OutputLog операцией += с TEXT("\n\t\tNo Shaders.")
443   Завершает вызов без значения
446 Объявляет — TArray<GFSDK_Aftermath_GpuCrashDump_ShaderInfo> Shaders;
447 Вызывает Shaders.SetNumUninitialized(ShaderCount)
450 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetActiveShadersInfo(Decoder, ShaderCount, Shaders.GetData())
451 Если (Result != GFSDK_Aftermath_Result_Success)
453   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to get shaders (%u)."), static_cast<uint32>(Result))
454   Завершает вызов без значения
457 Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t%u total."), ShaderCount)
459 Цикл — for (uint32 ShaderIndex = 0; ShaderIndex < ShaderCount; ++ShaderIndex)
461   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t[%u]:"), ShaderIndex)
463   Объявляет — const GFSDK_Aftermath_GpuCrashDump_ShaderInfo& Shader = Shaders[ShaderIndex];
465   Если (Shader.isInternal)
467     Обновляет CrashResult.OutputLog операцией += с TEXT("\n\t\t\t! Internal")
471   Объявляет — const TCHAR* ShaderType = nullptr;
472   Выбор ветви — switch (Shader.shaderType)
474     Ветка default
475     Ветка GFSDK_Aftermath_ShaderType_Unknown
476       Записывает в ShaderType значение TEXT("Unknown")
477       Выходит из ближайшего цикла или switch — break;
478     Ветка GFSDK_Aftermath_ShaderType_Vertex
479       Записывает в ShaderType значение TEXT("Vertex")
480       Выходит из ближайшего цикла или switch — break;
481     Ветка GFSDK_Aftermath_ShaderType_Tessellation_Control
482       Записывает в ShaderType значение TEXT("Tessellation Control / Hull")
483       Выходит из ближайшего цикла или switch — break;
484     Ветка GFSDK_Aftermath_ShaderType_Tessellation_Evaluation
485       Записывает в ShaderType значение TEXT("Tessellation Evaluation / Domain")
486       Выходит из ближайшего цикла или switch — break;
487     Ветка GFSDK_Aftermath_ShaderType_Geometry
488       Записывает в ShaderType значение TEXT("Geometry")
489       Выходит из ближайшего цикла или switch — break;
490     Ветка GFSDK_Aftermath_ShaderType_Fragment
491       Записывает в ShaderType значение TEXT("Pixel")
492       Выходит из ближайшего цикла или switch — break;
493     Ветка GFSDK_Aftermath_ShaderType_Compute
494       Записывает в ShaderType значение TEXT("Compute")
495       Выходит из ближайшего цикла или switch — break;
496     Ветка GFSDK_Aftermath_ShaderType_RayTracing_RayGeneration
497       Записывает в ShaderType значение TEXT("RayTracing Generation")
498       Выходит из ближайшего цикла или switch — break;
499     Ветка GFSDK_Aftermath_ShaderType_RayTracing_Miss
500       Записывает в ShaderType значение TEXT("RayTracing Miss")
501       Выходит из ближайшего цикла или switch — break;
502     Ветка GFSDK_Aftermath_ShaderType_RayTracing_Intersection
503       Записывает в ShaderType значение TEXT("RayTracing Intersection")
504       Выходит из ближайшего цикла или switch — break;
505     Ветка GFSDK_Aftermath_ShaderType_RayTracing_AnyHit
506       Записывает в ShaderType значение TEXT("RayTracing AnyHit")
507       Выходит из ближайшего цикла или switch — break;
508     Ветка GFSDK_Aftermath_ShaderType_RayTracing_ClosestHit
509       Записывает в ShaderType значение TEXT("RayTracing ClosestHit")
510       Выходит из ближайшего цикла или switch — break;
511     Ветка GFSDK_Aftermath_ShaderType_RayTracing_Callable
512       Записывает в ShaderType значение TEXT("RayTracing Callable")
513       Выходит из ближайшего цикла или switch — break;
514     Ветка GFSDK_Aftermath_ShaderType_RayTracing_Internal
515       Записывает в ShaderType значение TEXT("RayTracing Internal")
516       Выходит из ближайшего цикла или switch — break;
517     Ветка GFSDK_Aftermath_ShaderType_Mesh
518       Записывает в ShaderType значение TEXT("Mesh")
519       Выходит из ближайшего цикла или switch — break;
520     Ветка GFSDK_Aftermath_ShaderType_Task
521       Записывает в ShaderType значение TEXT("Task")
522       Выходит из ближайшего цикла или switch — break;
525   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tType = %s"), ShaderType)
526   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t\tAftermath Hash = %llu"), Shader.shaderHash)
528   Вызывает AppendGpuCrashShaderBinaryInfo(Decoder, Shader, CrashResult)
```

<a id="sym-1518486"></a>

## UE::RHICore::Nvidia::Aftermath::ResidencyStateToString

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 532 · function

```
const TCHAR * UE::RHICore::Nvidia::Aftermath::ResidencyStateToString(GFSDK_Aftermath_ResourceResidency State)
```

AST · строки 532–544

```
534 Выбор ветви — switch (State)
536   Ветка GFSDK_Aftermath_ResourceResidency_FullyResident
536     Возвращает TEXT("Resident")
537   Ветка GFSDK_Aftermath_ResourceResidency_Evicted
537     Возвращает TEXT("Evicted")
538   Ветка GFSDK_Aftermath_ResourceResidency_MemoryFreed
538     Возвращает TEXT("Memory Freed")
539   Ветка GFSDK_Aftermath_ResourceResidency_MemoryUnbound
539     Возвращает TEXT("Memory Unbound")
540   Ветка GFSDK_Aftermath_ResourceResidency_Unknown
541   Ветка default
542     Возвращает TEXT("Unknown")
```

<a id="sym-1518487"></a>

## UE::RHICore::Nvidia::Aftermath::ProcessCrashDump

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 546 · function

```
void UE::RHICore::Nvidia::Aftermath::ProcessCrashDump(TArray<FCrashResult> & OutResults,const void * GPUCrashDumpData,const uint32_t GPUCrashDumpSize)
```

AST с фрагментами · строки 546–913

```
548 Объявляет — FCrashResult& CrashResult = OutResults.Emplace_GetRef();
551 Записывает в CrashResult.DumpPath значение FPaths::Combine(FPaths::ProjectLogDir(), FString::Printf( TEXT("%s.%u.%s.nv-gpudmp"), GDynamicRHI->GetNonValidationRHI()->GetName(), CrashIntermediates.Counter++, *FDateTime::Now().ToString() ))
557 Вызывает FGenericCrashContext::AddFile(*CrashResult.DumpPath)
559 Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\nWriting Aftermath dump to: %s"), *CrashResult.DumpPath.GetValue())
560 Если (TUniquePtr<FArchive> Writer = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*CrashResult.DumpPath.GetValue())))
562   Вызывает Writer->Serialize(const_cast<void*>(GPUCrashDumpData), GPUCrashDumpSize)
563   Вызывает Writer->Close()
565   Обновляет CrashResult.OutputLog операцией += с TEXT("\n\tSucceeded in writing Aftermath dump file.")
567 Иначе
569   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\tFailed to create dump file: %s"), *CrashResult.DumpPath.GetValue())
570   Вызывает CrashResult.DumpPath.Reset()
573 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\nDecoding Aftermath GPU Crash:")
575 Объявляет — GFSDK_Aftermath_GpuCrashDump_Decoder Decoder;
576 Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GpuCrashDump_CreateDecoder(GFSDK_Aftermath_Version_API, GPUCrashDumpData, GPUCrashDumpSize, &Decoder);
577 Если (Result != GFSDK_Aftermath_Result_Success)
579   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\n\tFailed to create a GPU crash dump decoder object: 0x%08x. No further GPU crash dump information available."), Result)
580   Завершает вызов без значения
583 Операция — ON_SCOPE_EXIT { GFSDK_Aftermath_GpuCrashDump_DestroyDecoder(Decoder); }
589 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\n\tDevice Info:")
591 Объявляет — GFSDK_Aftermath_GpuCrashDump_DeviceInfo DeviceInfo {};
592 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetDeviceInfo(Decoder, &DeviceInfo)
593 Если (Result != GFSDK_Aftermath_Result_Success)
595   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to retrieve device info: 0x%08x"), Result)
597 Иначе
599   Объявляет — FString StatusStr;
600   Выбор ветви — switch (DeviceInfo.status)
602     Ветка GFSDK_Aftermath_Device_Status_Active
602       Записывает в StatusStr значение TEXT("Active" )
602       Выходит из ближайшего цикла или switch — break;
603     Ветка GFSDK_Aftermath_Device_Status_Timeout
603       Записывает в StatusStr значение TEXT("Timeout" )
603       Выходит из ближайшего цикла или switch — break;
604     Ветка GFSDK_Aftermath_Device_Status_OutOfMemory
604       Записывает в StatusStr значение TEXT("OutOfMemory")
604       Выходит из ближайшего цикла или switch — break;
605     Ветка GFSDK_Aftermath_Device_Status_PageFault
605       Записывает в StatusStr значение TEXT("PageFault" )
605       Выходит из ближайшего цикла или switch — break;
606     Ветка GFSDK_Aftermath_Device_Status_Stopped
606       Записывает в StatusStr значение TEXT("Stopped" )
606       Выходит из ближайшего цикла или switch — break;
607     Ветка GFSDK_Aftermath_Device_Status_Reset
607       Записывает в StatusStr значение TEXT("Reset" )
607       Выходит из ближайшего цикла или switch — break;
608     Ветка GFSDK_Aftermath_Device_Status_Unknown
608       Записывает в StatusStr значение TEXT("Unknown" )
608       Выходит из ближайшего цикла или switch — break;
609     Ветка GFSDK_Aftermath_Device_Status_DmaFault
609       Записывает в StatusStr значение TEXT("DmaFault" )
609       Выходит из ближайшего цикла или switch — break;
610     Ветка default
611       Записывает в StatusStr значение FString::Printf(TEXT("Unknown (0x%08x)"), DeviceInfo.status)
612       Выходит из ближайшего цикла или switch — break;
615   Обновляет CrashResult.OutputLog операцией += с FString::Printf( TEXT("\n\t\tStatus       : %s") TEXT("\n\t\tAdapter Reset: %s") TEXT("\n\t\tEngine Reset : %s"), *StatusStr, DeviceInfo.adapterReset ? TEXT("True") : TEXT("False"), DeviceInfo.engineReset ? TEXT("True") : TEXT("False") )
627 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\n\t Page Fault Info:")
629 Объявляет — GFSDK_Aftermath_GpuCrashDump_PageFaultInfo FaultInfo;
630 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetPageFaultInfo(Decoder, &FaultInfo)
631 Если (Result == GFSDK_Aftermath_Result_NotAvailable)
633   Обновляет CrashResult.OutputLog операцией += с TEXT("\n\t\tNo information on faulting address.")
635 Иначе
635   Если (Result != GFSDK_Aftermath_Result_Success)
637     Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to retrieve page fault info (Result: 0x%08x)"), Result)
639   Иначе
641     Объявляет — FString FaultType;
642     Выбор ветви — switch (FaultInfo.faultType)
644       Ветка GFSDK_Aftermath_FaultType_AddressTranslationError
644         Записывает в FaultType значение TEXT("AddressTranslationError")
644         Выходит из ближайшего цикла или switch — break;
645       Ветка GFSDK_Aftermath_FaultType_IllegalAccessError
645         Записывает в FaultType значение TEXT("IllegalAccessError" )
645         Выходит из ближайшего цикла или switch — break;
646       Ветка default
647         Записывает в FaultType значение FString::Printf(TEXT("Unknown (0x%08x)"), FaultInfo.faultType)
648         Выходит из ближайшего цикла или switch — break;
651     Объявляет — FString AccessType;
652     Выбор ветви — switch (FaultInfo.accessType)
654       Ветка GFSDK_Aftermath_AccessType_Unknown
654         Записывает в AccessType значение TEXT("Unknown")
654         Выходит из ближайшего цикла или switch — break;
655       Ветка GFSDK_Aftermath_AccessType_Read
655         Записывает в AccessType значение TEXT("Read" )
655         Выходит из ближайшего цикла или switch — break;
656       Ветка GFSDK_Aftermath_AccessType_Write
656         Записывает в AccessType значение TEXT("Write" )
656         Выходит из ближайшего цикла или switch — break;
657       Ветка GFSDK_Aftermath_AccessType_Atomic
657         Записывает в AccessType значение TEXT("Atomic" )
657         Выходит из ближайшего цикла или switch — break;
658       Ветка default
659         Записывает в AccessType значение FString::Printf(TEXT("Unknown (0x%08x)"), FaultInfo.accessType)
660         Выходит из ближайшего цикла или switch — break;
663     Объявляет — FString Engine;
664     Выбор ветви — switch (FaultInfo.engine)
666       Ветка GFSDK_Aftermath_Engine_Unknown
666         Записывает в Engine значение TEXT("Unknown" )
666         Выходит из ближайшего цикла или switch — break;
667       Ветка GFSDK_Aftermath_Engine_Graphics
667         Записывает в Engine значение TEXT("Graphics" )
667         Выходит из ближайшего цикла или switch — break;
668       Ветка GFSDK_Aftermath_Engine_GraphicsCompute
668         Записывает в Engine значение TEXT("GraphicsCompute")
668         Выходит из ближайшего цикла или switch — break;
669       Ветка GFSDK_Aftermath_Engine_Display
669         Записывает в Engine значение TEXT("Display" )
669         Выходит из ближайшего цикла или switch — break;
670       Ветка GFSDK_Aftermath_Engine_CopyEngine
670         Записывает в Engine значение TEXT("CopyEngine" )
670         Выходит из ближайшего цикла или switch — break;
671       Ветка GFSDK_Aftermath_Engine_VideoDecoder
671         Записывает в Engine значение TEXT("VideoDecoder" )
671         Выходит из ближайшего цикла или switch — break;
672       Ветка GFSDK_Aftermath_Engine_VideoEncoder
672         Записывает в Engine значение TEXT("VideoEncoder" )
672         Выходит из ближайшего цикла или switch — break;
673       Ветка GFSDK_Aftermath_Engine_Other
673         Записывает в Engine значение TEXT("Other" )
673         Выходит из ближайшего цикла или switch — break;
674       Ветка default
675         Записывает в Engine значение FString::Printf(TEXT("Unknown (0x%08x)"), FaultInfo.engine)
676         Выходит из ближайшего цикла или switch — break;
679     Объявляет — FString Client;
680     Выбор ветви — switch (FaultInfo.client)
682       Ветка GFSDK_Aftermath_Client_Unknown
682         Записывает в Client значение TEXT("Unknown" )
682         Выходит из ближайшего цикла или switch — break;
683       Ветка GFSDK_Aftermath_Client_HostInterface
683         Записывает в Client значение TEXT("HostInterface" )
683         Выходит из ближайшего цикла или switch — break;
684       Ветка GFSDK_Aftermath_Client_FrontEnd
684         Записывает в Client значение TEXT("FrontEnd" )
684         Выходит из ближайшего цикла или switch — break;
685       Ветка GFSDK_Aftermath_Client_PrimitiveDistributor
685         Записывает в Client значение TEXT("PrimitiveDistributor" )
685         Выходит из ближайшего цикла или switch — break;
686       Ветка GFSDK_Aftermath_Client_GraphicsProcessingCluster
686         Записывает в Client значение TEXT("GraphicsProcessingCluster")
686         Выходит из ближайшего цикла или switch — break;
687       Ветка GFSDK_Aftermath_Client_PolymorphEngine
687         Записывает в Client значение TEXT("PolymorphEngine" )
687         Выходит из ближайшего цикла или switch — break;
688       Ветка GFSDK_Aftermath_Client_RasterEngine
688         Записывает в Client значение TEXT("RasterEngine" )
688         Выходит из ближайшего цикла или switch — break;
689       Ветка GFSDK_Aftermath_Client_Rasterizer2D
689         Записывает в Client значение TEXT("Rasterizer2D" )
689         Выходит из ближайшего цикла или switch — break;
690       Ветка GFSDK_Aftermath_Client_RenderOutputUnit
690         Записывает в Client значение TEXT("RenderOutputUnit" )
690         Выходит из ближайшего цикла или switch — break;
691       Ветка GFSDK_Aftermath_Client_TextureProcessingCluster
691         Записывает в Client значение TEXT("TextureProcessingCluster" )
691         Выходит из ближайшего цикла или switch — break;
692       Ветка GFSDK_Aftermath_Client_CopyEngine
692         Записывает в Client значение TEXT("CopyEngine" )
692         Выходит из ближайшего цикла или switch — break;
693       Ветка GFSDK_Aftermath_Client_VideoDecoder
693         Записывает в Client значение TEXT("VideoDecoder" )
693         Выходит из ближайшего цикла или switch — break;
694       Ветка GFSDK_Aftermath_Client_VideoEncoder
694         Записывает в Client значение TEXT("VideoEncoder" )
694         Выходит из ближайшего цикла или switch — break;
695       Ветка GFSDK_Aftermath_Client_Other
695         Записывает в Client значение TEXT("Other" )
695         Выходит из ближайшего цикла или switch — break;
696       Ветка default
697         Записывает в Client значение FString::Printf(TEXT("Unknown (0x%08x)"), FaultInfo.client)
698         Выходит из ближайшего цикла или switch — break;
701     Обновляет CrashResult.OutputLog операцией += с FString::Printf( TEXT("\n\t\tGPU VA  : 0x%016llx") TEXT("\n\t\tType    : %s") TEXT("\n\t\tAccess  : %s") TEXT("\n\t\tEngine  : %s") TEXT("\n\t\tClient  : %s"), FaultInfo.faultingGpuVA, *FaultType, *AccessType, *Engine, *Client)
713     Если (FaultInfo.resourceInfoCount > 0)
715       Объявляет — TArray<GFSDK_Aftermath_GpuCrashDump_ResourceInfo> FaultResources;
716       Вызывает FaultResources.SetNum(FaultInfo.resourceInfoCount)
717       Вызывает GFSDK_Aftermath_GpuCrashDump_GetPageFaultResourceInfo(Decoder, FaultInfo.resourceInfoCount, &FaultResources[0])
719       Цикл — for (uint32 ResIdx = 0; ResIdx < FaultInfo.resourceInfoCount; ++ResIdx)
721         Объявляет — const GFSDK_Aftermath_GpuCrashDump_ResourceInfo& FaultResInfo = FaultResources[ResIdx];
722         Обновляет CrashResult.OutputLog операцией += с FString::Printf( TEXT("\n\t\tResource %d/%d:") TEXT("\n\t\t\tName                : '%hs'") TEXT("\n\t\t\tGPU VA              : 0x%016llx") TEXT("\n\t\t\tSize                : 0x%016llx") TEXT("\n\t\t\tWidth               : %d") TEXT("\n\t\t\tHeight              : %d") TEXT("\n\t\t\tDepth               : %d") TEXT("\n\t\t\tMipLevels           : %d") TEXT("\n\t\t\tFormat              : %d") TEXT("\n\t\t\tIs Buffer           : %s") TEXT("\n\t\t\tIs Texture Heap     : %s") TEXT("\n\t\t\tIs RTV/DSV Heap     : %s") TEXT("\n\t\t\tPlaced Resource     : %s") TEXT("\n\t\t\tResidency           : %s") TEXT("\n\t\t\tWas Destroyed       : %s") TEXT("\n\t\t\tCreate/Destroy Count: %d"), ResIdx, FaultInfo.resourceInfoCount, FaultResInfo.debugName, FaultResInfo.gpuVa, FaultResInfo.size, FaultResInfo.width, FaultResInfo.height, FaultResInfo.depth, FaultResInfo.mipLevels, FaultResInfo.format, FaultResInfo.bIsBufferHeap ? TEXT("True") : TEXT("False"), FaultResInfo.bIsStaticTextureHeap ? TEXT("True") : TEXT("False"), FaultResInfo.bIsRenderTargetOrDepthStencilViewHeap ? TEXT("True") : TEXT("False"), FaultResInfo.bPlacedResource ? TEXT("True") : TEXT("False"), ResidencyStateToString(FaultResInfo.residency), FaultResInfo.bWasDestroyed ? TEXT("True") : TEXT("False"), FaultResInfo.createDestroyTickCount )
759     Иначе
761       Обновляет CrashResult.OutputLog операцией += с TEXT("\n\tResource: <no info>")
764     Если (FaultInfo.faultingGpuVA)
766       Записывает в CrashResult.GPUFaultAddress значение FaultInfo.faultingGpuVA
772 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\n\tMarker Data:")
774 Объявляет — uint32 MarkerCount;
775 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfoCount(Decoder, &MarkerCount)
776 Если (Result != GFSDK_Aftermath_Result_Success || MarkerCount == 0)
778   Обновляет CrashResult.OutputLog операцией += с TEXT("\n\t\tNo marker info.")
780 Иначе
782   Объявляет — TArray<GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo> MarkerInfos;
783   Вызывает MarkerInfos.AddUninitialized(MarkerCount)
784   Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetEventMarkersInfo(Decoder, MarkerInfos.Num(), MarkerInfos.GetData())
785   Если (Result != GFSDK_Aftermath_Result_Success)
787     Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to retrieve marker info array (0x%08x)."), Result)
789   Иначе
791     Перебор — for (GFSDK_Aftermath_GpuCrashDump_EventMarkerInfo const& Marker : MarkerInfos)
793       Объявляет — TCHAR const* Status;
794       Выбор ветви — switch (Marker.contextStatus)
796         Ветка GFSDK_Aftermath_Context_Status_NotStarted
796           Записывает в Status значение TEXT("Not Started")
796           Выходит из ближайшего цикла или switch — break;
797         Ветка GFSDK_Aftermath_Context_Status_Executing
797           Записывает в Status значение TEXT("Executing  ")
797           Выходит из ближайшего цикла или switch — break;
798         Ветка GFSDK_Aftermath_Context_Status_Finished
798           Записывает в Status значение TEXT("Finished   ")
798           Выходит из ближайшего цикла или switch — break;
799         Ветка GFSDK_Aftermath_Context_Status_Invalid
799           Записывает в Status значение TEXT("Invalid    ")
799           Выходит из ближайшего цикла или switch — break;
800         Ветка default
800           Записывает в Status значение TEXT("Unknown    ")
800           Выходит из ближайшего цикла или switch — break;
803       Объявляет — TCHAR const* Type;
804       Выбор ветви — switch (Marker.contextType)
806         Ветка GFSDK_Aftermath_Context_Type_Invalid
806           Записывает в Type значение TEXT("Invalid     ")
806           Выходит из ближайшего цикла или switch — break;
807         Ветка GFSDK_Aftermath_Context_Type_Immediate
807           Записывает в Type значение TEXT("Immediate   ")
807           Выходит из ближайшего цикла или switch — break;
808         Ветка GFSDK_Aftermath_Context_Type_CommandList
808           Записывает в Type значение TEXT("CommandList ")
808           Выходит из ближайшего цикла или switch — break;
809         Ветка GFSDK_Aftermath_Context_Type_Bundle
809           Записывает в Type значение TEXT("Bundle      ")
809           Выходит из ближайшего цикла или switch — break;
810         Ветка GFSDK_Aftermath_Context_Type_CommandQueue
810           Записывает в Type значение TEXT("CommandQueue")
810           Выходит из ближайшего цикла или switch — break;
811         Ветка default
811           Записывает в Type значение TEXT("Unknown     ")
811           Выходит из ближайшего цикла или switch — break;
814       Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
815         Объявляет — FRHIBreadcrumb::FBuffer Buffer;
818       Объявляет — FString Name;
819       Выбор ветви — switch (Marker.markerDataOwnership)
821         Ветка GFSDK_Aftermath_EventMarkerDataOwnership_User
823           Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
825             Объявляет — FRHIBreadcrumbNode const* Node = static_cast<FRHIBreadcrumbNode const*>(Marker.markerData);
826             Записывает в Name значение Node == FRHIBreadcrumbNode::Sentinel ? RootNodeName : Node->GetTCHAR(Buffer)
829             Ветка препроцессора — #else
830               Записывает в Name значение BreadcrumbsDisabledStr
833           Выходит из ближайшего цикла или switch — break;
835         Ветка GFSDK_Aftermath_EventMarkerDataOwnership_Decoder
837           Записывает в Name значение static_cast<TCHAR const*>(Marker.markerData)
838           Выходит из ближайшего цикла или switch — break;
841       Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\t[0x%016llx, %s]: [%s] %s"), Marker.contextId, Type, Status, *Name)
848 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\n\tActive Shaders:")
851 Если (GLateShaderAssociateFunc)
853   Вызывает GLateShaderAssociateFunc( CVarAftermath_LateShaderAssociationsTimeLimit->GetFloat(), CVarAftermath_LateShaderAssociationsFrameLimit->GetInt() )
859 Вызывает AppendGpuCrashShaderInfo(Decoder, CrashResult)
863 Обновляет CrashResult.OutputLog операцией += с TEXT("\n\n\tJSON Data:")
865 Объявляет — auto ShaderDebugInfoLookup = [](const GFSDK_Aftermath_ShaderDebugInfoIdentifier* Identifier, PFN_GFSDK_Aftermath_SetData SetShaderDebugInfo, void* UserData) { TArray<uint8>* DebugData = CrashIntermediates.ShaderDebugLookup.Find(Identifier->id[0]); if (!DebugData) { UE_LOGF(LogRHICore, Error, "Shader debug data not found (%llu)", Identifier->id[0]); return; } SetShaderDebugInfo(DebugData->GetData(), DebugData->Num()); };
877 Объявляет — uint32 JsonSize = 0;
878 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GenerateJSON( Decoder, GFSDK_Aftermath_GpuCrashDumpDecoderFlags_ALL_INFO, GFSDK_Aftermath_GpuCrashDumpFormatterFlags_UTF8_OUTPUT, ShaderDebugInfoLookup, nullptr, nullptr, nullptr, &JsonSize)
889 Вызывает CrashIntermediates.ShaderDebugLookup.Empty()
891 Если (Result != GFSDK_Aftermath_Result_Success)
893   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to generate JSON from GPU crash dump: 0x%08x"), Result)
894   Завершает вызов без значения
897 Объявляет — TArray<UTF8CHAR> JsonStr;
898 Вызывает JsonStr.AddUninitialized(JsonSize)
900 Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_GetJSON(Decoder, JsonSize, (char*)JsonStr.GetData())
901 Если (Result != GFSDK_Aftermath_Result_Success)
903   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\t\tFailed to get JSON string from GPU crash decoder: 0x%08x"), Result)
905 Иначе
907   Обновляет CrashResult.OutputLog операцией += с FString::Printf(TEXT("\n\n%s\n\n"), StringCast<TCHAR>(JsonStr.GetData()).Get())
912 Вызывает UE_LOGF(LogNvidiaAftermath, Error, "%ls", *CrashResult.OutputLog)
```

<a id="sym-1518488"></a>

## UE::RHICore::Nvidia::Aftermath::ProcessCrashDump::__anonf8ec35110102

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 866 · function

```
UE::RHICore::Nvidia::Aftermath::ProcessCrashDump::__anonf8ec35110102(const GFSDK_Aftermath_ShaderDebugInfoIdentifier* Identifier, PFN_GFSDK_Aftermath_SetData SetShaderDebugInfo, void* UserData)
```

Лямбда AST · строки 866–875

```
865 Захват лямбды — []
867 Объявляет — TArray<uint8>* DebugData = CrashIntermediates.ShaderDebugLookup.Find(Identifier->id[0]);
868 Если (!DebugData)
870   Вызывает UE_LOGF(LogRHICore, Error, "Shader debug data not found (%llu)", Identifier->id[0])
871   Завершает вызов без значения
874 Вызывает SetShaderDebugInfo(DebugData->GetData(), DebugData->Num())
```

<a id="sym-1518489"></a>

## UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 915 · function

```
FShaderHash UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary(const void * ShaderBinary,uint32 ByteSize,const FStringView & DebugName)
```

AST · строки 915–988

```
917 Если (ByteSize < sizeof(uint32))
919   Вызывает UE_LOGF(LogRHICore, Display, "Shader byte size too small, expected magic dword")
920   Возвращает InvalidShaderHash
923 Объявляет — FShaderDebugInfo DebugInfo;
925 Если (!DebugName.IsEmpty())
927   Записывает в DebugInfo.DebugName значение DebugName
931 Объявляет — GFSDK_Aftermath_ShaderBinaryHash AftermathHash{};
933 Выбор ветви — switch (*static_cast<const uint32*>(ShaderBinary))
935   Ветка default
937     Вызывает UE_LOGF(LogRHICore, Display, "Unknown shader format")
938     Возвращает InvalidShaderHash
940   Ветка 'CBXD'
942     Вызывает ShaderBinaryUtilities::GetShaderBinaryDebugHashDXBC(ShaderBinary, ByteSize, DebugInfo.DebugData)
944     Ветка препроцессора — #ifdef __d3d12_h__
945       Объявляет — D3D12_SHADER_BYTECODE ByteCode;
946       Записывает в ByteCode.pShaderBytecode значение ShaderBinary
947       Записывает в ByteCode.BytecodeLength значение ByteSize
949       Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GetShaderHash(GFSDK_Aftermath_Version_API, &ByteCode, &AftermathHash);
950       Если (Result != GFSDK_Aftermath_Result_Success)
952         Вызывает UE_LOGF(LogNvidiaAftermath, Display, "Failed to get aftermath shader hash (%u)", Result)
953         Возвращает InvalidShaderHash
955       Ветка препроцессора — #else // __d3d12_h__
956         Вызывает UE_LOGF(LogNvidiaAftermath, Display, "DXBC container without D3D12 support")
957         Возвращает InvalidShaderHash
960     Выходит из ближайшего цикла или switch — break;
962   Ветка 0x07230203
966     Ветка препроцессора — #ifdef VULKAN_H_
967       Объявляет — GFSDK_Aftermath_SpirvCode SPIRV;
968       Записывает в SPIRV.pData значение ShaderBinary
969       Записывает в SPIRV.size значение ByteSize
971       Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_GetShaderHashSpirv(GFSDK_Aftermath_Version_API, &SPIRV, &AftermathHash);
972       Если (Result != GFSDK_Aftermath_Result_Success)
974         Вызывает UE_LOGF(LogNvidiaAftermath, Display, "Failed to get aftermath shader hash (%u)", Result)
975         Возвращает InvalidShaderHash
977       Ветка препроцессора — #else // VULKAN_H_
978         Вызывает UE_LOGF(LogNvidiaAftermath, Display, "SPIRV container without Vulkan support")
979         Возвращает InvalidShaderHash
984 Объявляет — FScopeLock Lock(&ShaderRegistration.Lock);
985 Вызывает ShaderRegistration.ShaderBinaryToDebugHash.Add(AftermathHash.hash, DebugInfo)
987 Возвращает AftermathHash.hash
```

<a id="sym-1518490"></a>

## UE::RHICore::Nvidia::Aftermath::DeregisterShaderBinary

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 990 · function

```
void UE::RHICore::Nvidia::Aftermath::DeregisterShaderBinary(FShaderHash Hash)
```

AST · строки 990–994

```
992 Объявляет — FScopeLock Lock(&ShaderRegistration.Lock);
993 Вызывает ShaderRegistration.ShaderBinaryToDebugHash.Remove(Hash)
```

<a id="sym-1518491"></a>

## UE::RHICore::Nvidia::Aftermath::OnGPUCrash

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 996 · function

```
bool UE::RHICore::Nvidia::Aftermath::OnGPUCrash(TArray<FCrashResult> & OutResults)
```

AST с фрагментами · строки 996–1147

```
998 Если (!bEnabled)
999   Возвращает false
1001 Объявляет — const double StartTime = FPlatformTime::Seconds();
1002 Объявляет — const double ProcessingEndTime = StartTime + CVarAftermath_DumpProcessWaitTime->GetFloat();
1003 Объявляет — const double NotStartedEndTime = StartTime + CVarAftermath_DumpStartWaitTime->GetFloat();
1005 Объявляет — GFSDK_Aftermath_Result Result;
1008 Цикл с условием — while (true)
1010   Объявляет — GFSDK_Aftermath_CrashDump_Status Status;
1011   Если (Result = GFSDK_Aftermath_GetCrashDumpStatus(&Status); Result != GFSDK_Aftermath_Result_Success)
1013     Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "GFSDK_Aftermath_GetCrashDumpStatus failed: 0x%08x. Skipping crash dump processing.", Result)
1014     Возвращает false
1017   Выбор ветви — switch (Status)
1019     Ветка default
1019       Операция — [[fallthrough]];
1020     Ветка GFSDK_Aftermath_CrashDump_Status_Unknown
1022       Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Unknown aftermath crash dump state. Skipping crash dump processing.")
1023       Возвращает false
1026     Ветка GFSDK_Aftermath_CrashDump_Status_NotStarted
1029       Если (FPlatformTime::Seconds() >= NotStartedEndTime)
1031         Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Timed out while waiting for Aftermath to start the GPU crash dump.")
1032         Возвращает false
1034       Иначе
1036         Вызывает FPlatformProcess::Sleep(0.01f)
1038       Выходит из ближайшего цикла или switch — break;
1041     Ветка GFSDK_Aftermath_CrashDump_Status_CollectingData
1042     Ветка GFSDK_Aftermath_CrashDump_Status_InvokingCallback
1045       Если (FPlatformTime::Seconds() >= ProcessingEndTime)
1047         Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Timed out while waiting for Aftermath to complete GPU crash dump.")
1048         Возвращает false
1050       Иначе
1052         Вызывает FPlatformProcess::Sleep(0.01f)
1054       Выходит из ближайшего цикла или switch — break;
1057     Ветка GFSDK_Aftermath_CrashDump_Status_CollectingDataFailed
1059       Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "Aftermath failed to collect GPU crash data.")
1060       Возвращает false
1063     Ветка GFSDK_Aftermath_CrashDump_Status_Finished
1064       Переходит к метке — goto DumpReady;
1068 Операция — DumpReady: FScopeLock Lock(&CrashIntermediates.Lock);
1071 Перебор — for (auto& CrashDump : CrashIntermediates.CrashDumps)
1074   Объявляет — GFSDK_Aftermath_GpuCrashDump_Editor Editor {};
1075   Записывает в Result значение GFSDK_Aftermath_GpuCrashDump_CreateEditor( GFSDK_Aftermath_Version_API, CrashDump.Data.GetData(), CrashDump.Data.Num(), &Editor)
1081   Если (Result != GFSDK_Aftermath_Result_Success)
1083     Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "GFSDK_Aftermath_GpuCrashDump_CreateEditor failed: 0x%08x. Skipping crash dump processing.", Result)
1084     Возвращает false
1087   Операция — ON_SCOPE_EXIT { GFSDK_Aftermath_GpuCrashDump_DestroyEditor(Editor); }
1092   Объявляет — auto ResolveMarker = [](const void* MarkerData, const uint32_t MarkerDataSize, void* UserData, PFN_GFSDK_Aftermath_ResolveMarker ResolveMarker) { #if WITH_RHI_BREADCRUMBS FRHIBreadcrumbNode const* Breadcrumb = static_cast<FRHIBreadcrumbNode const*>(MarkerData); if (Breadcrumb == FRHIBreadcrumbNode::Sentinel) { ResolveMarker(RootNodeName, sizeof(RootNodeName)); } else { // Retrieve the breadcrumb formatted string FRHIBreadcrumb::FBuffer Buffer; TCHAR const* NameStr = Breadcrumb->GetTCHAR(Buffer); uint32 NameLen = FCString::Strlen(NameStr) + 1; // Include null terminator ResolveMarker(NameStr, NameLen * sizeof(TCHAR)); } #else ResolveMarker(BreadcrumbsDisabledStr, sizeof(BreadcrumbsDisabledStr)); #endif };
1114   Если (Result = GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers(Editor, ResolveMarker, nullptr); Result != GFSDK_Aftermath_Result_Success)
1116     Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "GFSDK_Aftermath_GpuCrashDumpEditor_ResolveEventMarkers failed: 0x%08x. Skipping crash dump processing.", Result)
1117     Возвращает false
1121   Объявляет — uint32 CrashDumpSize = 0;
1122   Если (Result = GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData(Editor, nullptr, 0, &CrashDumpSize); Result != GFSDK_Aftermath_Result_Success)
1124     Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData failed: 0x%08x. Skipping crash dump processing.", Result)
1125     Возвращает false
1128   Объявляет — TArray<uint8> FinalDumpData;
1129   Вызывает FinalDumpData.SetNumUninitialized(CrashDumpSize)
1130   Если (Result = GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData(Editor, FinalDumpData.GetData(), FinalDumpData.Num(), &CrashDumpSize); Result != GFSDK_Aftermath_Result_Success)
1132     Вызывает UE_LOGF(LogNvidiaAftermath, Warning, "GFSDK_Aftermath_GpuCrashDumpEditor_GetCrashDumpData failed: 0x%08x. Skipping crash dump processing.", Result)
1133     Возвращает false
1136   Вызывает ProcessCrashDump(OutResults, FinalDumpData.GetData(), FinalDumpData.Num())
1140 Объявляет — const bool bHasDump = OutResults.ContainsByPredicate([](const FCrashResult& Result) { return Result.DumpPath.IsSet(); });
1145 Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.HasAftermathCrashDump"), bHasDump ? TEXT("true") : TEXT("false"))
1146 Возвращает true
```

<a id="sym-1518492"></a>

## UE::RHICore::Nvidia::Aftermath::OnGPUCrash::__anonf8ec35110202

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 1093 · function

```
UE::RHICore::Nvidia::Aftermath::OnGPUCrash::__anonf8ec35110202(const void* MarkerData, const uint32_t MarkerDataSize, void* UserData, PFN_GFSDK_Aftermath_ResolveMarker ResolveMarker)
```

Лямбда AST · строки 1093–1112

```
1092 Захват лямбды — []
1094 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1095   Объявляет — FRHIBreadcrumbNode const* Breadcrumb = static_cast<FRHIBreadcrumbNode const*>(MarkerData);
1096   Если (Breadcrumb == FRHIBreadcrumbNode::Sentinel)
1098     Вызывает ResolveMarker(RootNodeName, sizeof(RootNodeName))
1100   Иначе
1103     Объявляет — FRHIBreadcrumb::FBuffer Buffer;
1104     Объявляет — TCHAR const* NameStr = Breadcrumb->GetTCHAR(Buffer);
1105     Объявляет — uint32 NameLen = FCString::Strlen(NameStr) + 1;
1107     Вызывает ResolveMarker(NameStr, NameLen * sizeof(TCHAR))
1109   Ветка препроцессора — #else
1110     Вызывает ResolveMarker(BreadcrumbsDisabledStr, sizeof(BreadcrumbsDisabledStr))
```

<a id="sym-1518493"></a>

## UE::RHICore::Nvidia::Aftermath::OnGPUCrash::__anonf8ec35110302

Source/Runtime/RHICore/Private/RHICoreNvidiaAftermath.cpp, строка 1141 · function

```
UE::RHICore::Nvidia::Aftermath::OnGPUCrash::__anonf8ec35110302(const FCrashResult& Result)
```

Лямбда AST · строки 1141–1143

```
1140 Захват лямбды — []
1142 Возвращает Result.DumpPath.IsSet()
```

<a id="sym-1518494"></a>

## UE::RHICore::ValidateStaticUniformBuffer

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 8 · function

```
void UE::RHICore::ValidateStaticUniformBuffer(FRHIUniformBuffer * UniformBuffer,FUniformBufferStaticSlot Slot,uint32 ExpectedHash)
```

Границы Ctags · строки 8–57

```
10 Ветка препроцессора — #if RHI_VALIDATE_STATIC_UNIFORM_BUFFERS
11   Объявляет — FUniformBufferStaticSlotRegistry& SlotRegistry = FUniformBufferStaticSlotRegistry::Get();
13   Если (!UniformBuffer)
15     Объявляет — const FShaderParametersMetadata* ExpectedStructMetadata = FindUniformBufferStructByLayoutHash(ExpectedHash);
17     Вызывает checkf( ExpectedStructMetadata, TEXT("Shader is requesting a uniform buffer at slot %s with hash '%u', but a reverse lookup of the hash can't find it. The shader cache may be out of date."), *SlotRegistry.GetDebugDescription(Slot), ExpectedHash)
22     Объявляет — const EUniformBufferBindingFlags BindingFlags = ExpectedStructMetadata->GetBindingFlags();
24     Вызывает checkf(EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static), TEXT("Shader requested a global uniform buffer of type '%s' at static slot '%s', but it is not registered with the Global binding flag. The shader cache may be out of date."), ExpectedStructMetadata->GetShaderVariableName(), *SlotRegistry.GetDebugDescription(Slot))
30     Если (!EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Shader))
32       Вызывает UE_LOGF(LogRHICore, Fatal, "Shader requested a global uniform buffer of type '%ls' at static slot '%ls', but it was null. The uniform buffer should " "be bound using RHICmdList.SetStaticUniformBuffers() or passed into an RDG pass using SHADER_PARAMETER_STRUCT_REF() or " "SHADER_PARAMETER_RDG_UNIFORM_BUFFER().", ExpectedStructMetadata->GetShaderVariableName(), *SlotRegistry.GetDebugDescription(Slot))
37   Иначе
39     Объявляет — const FRHIUniformBufferLayout& Layout = UniformBuffer->GetLayout();
41     Если (Layout.GetHash() != ExpectedHash)
43       Объявляет — const FShaderParametersMetadata* ExpectedStructMetadata = FindUniformBufferStructByLayoutHash(ExpectedHash);
45       Вызывает checkf( ExpectedStructMetadata, TEXT("Shader is requesting uniform buffer '%s' at slot %s with hash '%u', but a reverse lookup of the hash can't find it. The shader cache may be out of date."), *Layout.GetDebugName(), *SlotRegistry.GetDebugDescription(Slot), ExpectedHash)
50       Вызывает checkf( false, TEXT("Shader attempted to bind uniform buffer '%s' at slot %s with hash '%u', but the shader expected '%s' with hash '%u'."), *Layout.GetDebugName(), *SlotRegistry.GetDebugDescription(Slot), Layout.GetHash(), ExpectedStructMetadata->GetShaderVariableName(), ExpectedHash)
```

<a id="sym-1518495"></a>

## UE::RHICore::SetupShaderCodeValidationData

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 59 · function

```
void UE::RHICore::SetupShaderCodeValidationData(FRHIShader * RHIShader,FShaderCodeReader & ShaderCodeReader)
```

Границы Ctags · строки 59–78

```
61 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA && ENABLE_RHI_VALIDATION
62   Если (GRHIValidationEnabled && RHIShader)
64     Объявляет — int32 ShaderCodeValidationExtensionSize = 0;
65     Объявляет — const uint8* ShaderCodeValidationExtensionData = ShaderCodeReader.FindOptionalDataAndSize(FShaderCodeValidationExtension::Key, ShaderCodeValidationExtensionSize);
66     Если (ShaderCodeValidationExtensionData && ShaderCodeValidationExtensionSize > 0)
68       Объявляет — FBufferReader ArValidationExtensionData((void*)ShaderCodeValidationExtensionData, ShaderCodeValidationExtensionSize, false);
69       Объявляет — FShaderCodeValidationExtension ShaderCodeValidationExtension;
70       Операция — ArValidationExtensionData << ShaderCodeValidationExtension
71       Вызывает RHIShader->DebugStrideValidationData.Append(ShaderCodeValidationExtension.ShaderCodeValidationStride)
72       Вызывает RHIShader->DebugSRVTypeValidationData.Append(ShaderCodeValidationExtension.ShaderCodeValidationSRVType)
73       Вызывает RHIShader->DebugUAVTypeValidationData.Append(ShaderCodeValidationExtension.ShaderCodeValidationUAVType)
74       Вызывает RHIShader->DebugUBSizeValidationData.Append(ShaderCodeValidationExtension.ShaderCodeValidationUBSize)
```

<a id="sym-1518496"></a>

## UE::RHICore::DispatchShaderBundleEmulation

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 80 · function

```
void UE::RHICore::DispatchShaderBundleEmulation(FRHIComputeCommandList & InRHICmdList,FRHIShaderBundle * ShaderBundle,FRHIBuffer * ArgumentBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches)
```

Границы Ctags · строки 80–128

```
87 Перебор — for (const FRHIShaderBundleComputeDispatch& Dispatch : Dispatches)
89   Если (!Dispatch.IsValid() || Dispatch.Shader == nullptr)
91     Переходит к следующей итерации — continue;
94   Вызывает checkf(Dispatch.Shader->HasShaderBundleUsage(), TEXT("All shaders in a bundle must specify CFLAG_ShaderBundle"))
96   Вызывает SetComputePipelineState(InRHICmdList, Dispatch.Shader)
98   Если (SharedBindlessParameters.Num())
100     Вызывает InRHICmdList.SetShaderParameters( Dispatch.Shader, {}, {}, {}, SharedBindlessParameters )
109   Если (Dispatch.Parameters->HasParameters())
111     Вызывает InRHICmdList.SetShaderParameters( Dispatch.Shader, Dispatch.Parameters->ParametersData, Dispatch.Parameters->Parameters, Dispatch.Parameters->ResourceParameters, Dispatch.Parameters->BindlessParameters )
120   Если (GRHISupportsShaderRootConstants)
122     Вызывает InRHICmdList.SetShaderRootConstants(Dispatch.Constants)
125   Объявляет — const uint32 IndirectOffset = (Dispatch.RecordIndex * ShaderBundle->ArgStride) + ShaderBundle->ArgOffset;
126   Вызывает InRHICmdList.DispatchIndirectComputeShader(ArgumentBuffer, IndirectOffset)
```

<a id="sym-1518497"></a>

## UE::RHICore::DispatchShaderBundleEmulation

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 130 · function

```
void UE::RHICore::DispatchShaderBundleEmulation(FRHICommandList & InRHICmdList,FRHIShaderBundle * ShaderBundle,FRHIBuffer * ArgumentBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches)
```

Границы Ctags · строки 130–232

```
138 Если (Dispatches.Num() == 0)
140   Завершает вызов без значения
143 Вызывает InRHICmdList.SetViewport( BundleState.ViewRect.Min.X, BundleState.ViewRect.Min.Y, BundleState.DepthMin, FMath::Min(BundleState.ViewRect.Max.X, 32767), FMath::Min(BundleState.ViewRect.Max.Y, 32767), BundleState.DepthMax )
152 Перебор — for (const FRHIShaderBundleGraphicsDispatch& Dispatch : Dispatches)
154   Если (!Dispatch.IsValid())
156     Переходит к следующей итерации — continue;
159   Объявляет — const FBoundShaderStateInput& ShaderState = Dispatch.PipelineInitializer.BoundShaderState;
160   Объявляет — FRHIGraphicsShader* MSVSShader = ShaderBundle->Mode == ERHIShaderBundleMode::MSPS ? (FRHIGraphicsShader*)ShaderState.GetMeshShader() : (FRHIGraphicsShader*)ShaderState.GetVertexShader();
162   Если (ShaderState.GetPixelShader() == nullptr || MSVSShader == nullptr)
164     Переходит к следующей итерации — continue;
167   Вызывает checkf(ShaderState.GetPixelShader()->HasShaderBundleUsage(), TEXT("All shaders in a bundle must specify CFLAG_ShaderBundle"))
168   Вызывает checkf(MSVSShader->HasShaderBundleUsage(), TEXT("All shaders in a bundle must specify CFLAG_ShaderBundle"))
170   Вызывает SetGraphicsPipelineState(InRHICmdList, Dispatch.PipelineInitializer, BundleState.StencilRef)
172   Если (SharedBindlessParameters.Num())
174     Вызывает InRHICmdList.SetShaderParameters( MSVSShader, {}, {}, {}, SharedBindlessParameters )
183   Если (Dispatch.Parameters_MSVS->HasParameters())
185     Вызывает InRHICmdList.SetShaderParameters( MSVSShader, Dispatch.Parameters_MSVS->ParametersData, Dispatch.Parameters_MSVS->Parameters, Dispatch.Parameters_MSVS->ResourceParameters, Dispatch.Parameters_MSVS->BindlessParameters )
194   Если (SharedBindlessParameters.Num())
196     Вызывает InRHICmdList.SetShaderParameters( ShaderState.GetPixelShader(), {}, {}, {}, SharedBindlessParameters )
205   Если (Dispatch.Parameters_PS->HasParameters())
207     Вызывает InRHICmdList.SetShaderParameters( ShaderState.GetPixelShader(), Dispatch.Parameters_PS->ParametersData, Dispatch.Parameters_PS->Parameters, Dispatch.Parameters_PS->ResourceParameters, Dispatch.Parameters_PS->BindlessParameters )
216   Если (GRHISupportsShaderRootConstants)
218     Вызывает InRHICmdList.SetShaderRootConstants(Dispatch.Constants)
221   Объявляет — const uint32 IndirectOffset = (Dispatch.RecordIndex * ShaderBundle->ArgStride) + ShaderBundle->ArgOffset;
223   Если (ShaderBundle->Mode == ERHIShaderBundleMode::MSPS)
225     Вызывает InRHICmdList.DispatchIndirectMeshShader(ArgumentBuffer, IndirectOffset)
227   Иначе
229     Вызывает InRHICmdList.DrawPrimitiveIndirect(ArgumentBuffer, IndirectOffset)
```

<a id="sym-1518498"></a>

## UE::RHICore::SetupShaderDiagnosticData

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 235 · function

```
void UE::RHICore::SetupShaderDiagnosticData(FRHIShader * RHIShader,FShaderCodeReader & ShaderCodeReader)
```

Границы Ctags · строки 235–249

```
237 Если (RHIShader && GRHIShaderDiagnosticEnabled)
239   Объявляет — int32 ShaderDiagnosticExtensionSize = 0;
240   Объявляет — const uint8* ShaderDiagnosticExtensionData = ShaderCodeReader.FindOptionalDataAndSize(FShaderDiagnosticExtension::Key, ShaderDiagnosticExtensionSize);
241   Если (ShaderDiagnosticExtensionData && ShaderDiagnosticExtensionSize > 0)
243     Объявляет — FBufferReader ArValidationExtensionData((void*)ShaderDiagnosticExtensionData, ShaderDiagnosticExtensionSize, false);
244     Объявляет — FShaderDiagnosticExtension ShaderDiagnosticExtension;
245     Операция — ArValidationExtensionData << ShaderDiagnosticExtension
246     Вызывает RegisterDiagnosticMessages(ShaderDiagnosticExtension.ShaderDiagnosticDatas)
```

<a id="sym-1518499"></a>

## UE::RHICore::RegisterDiagnosticMessages

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 253 · function

```
void UE::RHICore::RegisterDiagnosticMessages(const TArray<FShaderDiagnosticData> & In)
```

Границы Ctags · строки 253–257

```
255 Объявляет — FScopeLock ScopeLock(&GShaderDiagnosticDatasCS);
256 Вызывает GShaderDiagnosticDatas.Append(In)
```

<a id="sym-1518500"></a>

## UE::RHICore::GetDiagnosticMessage

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 259 · function

```
const FString * UE::RHICore::GetDiagnosticMessage(uint32 MessageID)
```

Границы Ctags · строки 259–267

```
261 Объявляет — FScopeLock ScopeLock(&GShaderDiagnosticDatasCS);
262 Если (const FShaderDiagnosticData* Found = GShaderDiagnosticDatas.FindByPredicate([MessageID](const FShaderDiagnosticData& In) { return In.Hash == MessageID; }))
264   Возвращает &Found->Message
266 Возвращает nullptr
```

<a id="sym-1518501"></a>

## UE::RHICore::GetDiagnosticMessage::__anon9f5c04910102

Source/Runtime/RHICore/Private/RHICoreShader.cpp, строка 262 · function

```
UE::RHICore::GetDiagnosticMessage::__anon9f5c04910102(const FShaderDiagnosticData& In)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [MessageID]
262 Возвращает In.Hash == MessageID
```

<a id="sym-1518502"></a>

## UE::RHICore::UpdateReservedResourceVirtualSizeStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 23 · function

```
void UE::RHICore::UpdateReservedResourceVirtualSizeStats(int64 SizeDelta)
```

AST · строки 23–42

```
25 Объявляет — int64 PreviousSize = FPlatformAtomics::InterlockedAdd((volatile int64*)&GRHIGlobals.ReservedResources.VirtualSize, SizeDelta);
27 Если (SizeDelta > 0)
29   Объявляет — const uint64 BudgetSizeGB = uint64(CVarRHIReservedResourcesVirtualSizeWarningGB.GetValueOnAnyThread());
30   Объявляет — const uint64 CurrentSizeGB = (uint64(PreviousSize) + uint64(SizeDelta)) >> 30;
32   Объявляет — static bool bWarningReported = false;
33   Если (CurrentSizeGB > BudgetSizeGB && !bWarningReported)
35     Вызывает UE_LOGF(LogRHICore, Warning, "Total reserved resource allocated virtual size (%d GB) exceeds the budget (%d GB). " "Use `rhi.DumpMemory` and `rhi.DumpResourceMemory` console commands to investigate.", uint32(CurrentSizeGB), uint32(BudgetSizeGB))
39     Записывает в bWarningReported значение true
```

<a id="sym-1518503"></a>

## UE::RHICore::UpdateGlobalTextureStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 44 · function

```
void UE::RHICore::UpdateGlobalTextureStats(ETextureCreateFlags TextureFlags,ETextureDimension Dimension,uint64 TextureSizeInBytes,bool bOnlyStreamableTexturesInTexturePool,bool bAllocating)
```

AST · строки 44–128

```
46 Объявляет — constexpr ETextureCreateFlags AllRenderTargetFlags = ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable | ETextureCreateFlags::DepthStencilTargetable;
48 Объявляет — const int64 TextureSizeDeltaInBytes = bAllocating ? static_cast<int64>(TextureSizeInBytes) : -static_cast<int64>(TextureSizeInBytes);
50 Ветка препроцессора — #if STATS
51   Если (EnumHasAnyFlags(TextureFlags, ETextureCreateFlags::ReservedResource))
53     Вызывает INC_MEMORY_STAT_BY(STAT_ReservedUncommittedTextureMemory, TextureSizeDeltaInBytes)
55   Иначе
55     Если (EnumHasAnyFlags(TextureFlags, AllRenderTargetFlags))
57       Выбор ветви — switch (Dimension)
59         Ветка default
60           Вызывает checkNoEntry()
61           Операция — [[fallthrough]];
62         Ветка ETextureDimension::Texture2D
63           Операция — [[fallthrough]];
64         Ветка ETextureDimension::Texture2DArray
65           Вызывает INC_MEMORY_STAT_BY(STAT_RenderTargetMemory2D, TextureSizeDeltaInBytes)
66           Выходит из ближайшего цикла или switch — break;
67         Ветка ETextureDimension::Texture3D
68           Вызывает INC_MEMORY_STAT_BY(STAT_RenderTargetMemory3D, TextureSizeDeltaInBytes)
69           Выходит из ближайшего цикла или switch — break;
70         Ветка ETextureDimension::TextureCube
71           Операция — [[fallthrough]];
72         Ветка ETextureDimension::TextureCubeArray
73           Вызывает INC_MEMORY_STAT_BY(STAT_RenderTargetMemoryCube, TextureSizeDeltaInBytes)
74           Выходит из ближайшего цикла или switch — break;
75       Операция — ;
77     Иначе
77       Если (EnumHasAnyFlags(TextureFlags, ETextureCreateFlags::UAV))
79         Вызывает INC_MEMORY_STAT_BY(STAT_UAVTextureMemory, TextureSizeDeltaInBytes)
81       Иначе
83         Выбор ветви — switch (Dimension)
85           Ветка default
86             Вызывает checkNoEntry()
87             Операция — [[fallthrough]];
88           Ветка ETextureDimension::Texture2D
89             Операция — [[fallthrough]];
90           Ветка ETextureDimension::Texture2DArray
91             Вызывает INC_MEMORY_STAT_BY(STAT_TextureMemory2D, TextureSizeDeltaInBytes)
92             Выходит из ближайшего цикла или switch — break;
93           Ветка ETextureDimension::Texture3D
94             Вызывает INC_MEMORY_STAT_BY(STAT_TextureMemory3D, TextureSizeDeltaInBytes)
95             Выходит из ближайшего цикла или switch — break;
96           Ветка ETextureDimension::TextureCube
97             Операция — [[fallthrough]];
98           Ветка ETextureDimension::TextureCubeArray
99             Вызывает INC_MEMORY_STAT_BY(STAT_TextureMemoryCube, TextureSizeDeltaInBytes)
100             Выходит из ближайшего цикла или switch — break;
101         Операция — ;
104 Объявляет — const int64 AlignedTextureSizeInKB = static_cast<int64>(Align(TextureSizeInBytes, 1024) / 1024);
105 Объявляет — const int64 TextureSizeDeltaInKB = bAllocating ? AlignedTextureSizeInKB : -AlignedTextureSizeInKB;
107 Объявляет — const bool bAlwaysExcludedFromStreamingSize = EnumHasAnyFlags(TextureFlags, AllRenderTargetFlags | ETextureCreateFlags::UAV | ETextureCreateFlags::ForceIntoNonStreamingMemoryTracking );
113 Объявляет — const bool bStreamable = EnumHasAnyFlags(TextureFlags, ETextureCreateFlags::Streamable);
115 Если (!bAlwaysExcludedFromStreamingSize && (!bOnlyStreamableTexturesInTexturePool || bStreamable))
117   Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GRHIGlobals.StreamingTextureMemorySizeInKB, TextureSizeDeltaInKB)
119 Иначе
121   Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GRHIGlobals.NonStreamingTextureMemorySizeInKB, TextureSizeDeltaInKB)
124 Если (EnumHasAnyFlags(TextureFlags, ETextureCreateFlags::ReservedResource))
126   Вызывает UpdateReservedResourceVirtualSizeStats(TextureSizeDeltaInBytes)
```

<a id="sym-1518504"></a>

## UE::RHICore::UpdateGlobalTextureStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 130 · function

```
void UE::RHICore::UpdateGlobalTextureStats(const FRHITextureDesc & TextureDesc,uint64 TextureSizeInBytes,bool bOnlyStreamableTexturesInTexturePool,bool bAllocating)
```

Возвращает результат UpdateGlobalTextureStats с аргументами TextureDesc.Flags, TextureDesc.Dimension, TextureSizeInBytes, bOnlyStreamableTexturesInTexturePool, bAllocating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает UpdateGlobalTextureStats(TextureDesc.Flags, TextureDesc.Dimension, TextureSizeInBytes, bOnlyStreamableTexturesInTexturePool, bAllocating)
```

<a id="sym-1518505"></a>

## UE::RHICore::FillBaselineTextureMemoryStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 135 · function

```
void UE::RHICore::FillBaselineTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 135–140

```
137 Записывает в OutStats.StreamingMemorySize значение GRHIGlobals.StreamingTextureMemorySizeInKB * 1024
138 Записывает в OutStats.NonStreamingMemorySize значение GRHIGlobals.NonStreamingTextureMemorySizeInKB * 1024
139 Записывает в OutStats.TexturePoolSize значение GRHIGlobals.TexturePoolSize
```

<a id="sym-1518506"></a>

## UE::RHICore::UpdateGlobalBufferStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 142 · function

```
void UE::RHICore::UpdateGlobalBufferStats(const FRHIBufferDesc & BufferDesc,int64 BufferSizeDelta)
```

AST · строки 142–185

```
144 Ветка препроцессора — #if STATS
145   Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::ReservedResource))
147     Вызывает INC_MEMORY_STAT_BY(STAT_ReservedUncommittedBufferMemory, BufferSizeDelta)
149   Иначе
149     Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::VertexBuffer))
151       Вызывает INC_MEMORY_STAT_BY(STAT_VertexBufferMemory, BufferSizeDelta)
153     Иначе
153       Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::IndexBuffer))
155         Вызывает INC_MEMORY_STAT_BY(STAT_IndexBufferMemory, BufferSizeDelta)
157       Иначе
157         Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::AccelerationStructure))
159           Вызывает INC_MEMORY_STAT_BY(STAT_RTAccelerationStructureMemory, BufferSizeDelta)
161         Иначе
161           Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::ByteAddressBuffer))
163             Вызывает INC_MEMORY_STAT_BY(STAT_ByteAddressBufferMemory, BufferSizeDelta)
165           Иначе
165             Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::DrawIndirect))
167               Вызывает INC_MEMORY_STAT_BY(STAT_DrawIndirectBufferMemory, BufferSizeDelta)
169             Иначе
169               Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::StructuredBuffer))
171                 Вызывает INC_MEMORY_STAT_BY(STAT_StructuredBufferMemory, BufferSizeDelta)
173               Иначе
175                 Вызывает INC_MEMORY_STAT_BY(STAT_MiscBufferMemory, BufferSizeDelta)
179 Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GRHIGlobals.BufferMemorySize, BufferSizeDelta)
181 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::ReservedResource))
183   Вызывает UpdateReservedResourceVirtualSizeStats(BufferSizeDelta)
```

<a id="sym-1518507"></a>

## UE::RHICore::UpdateGlobalUniformBufferStats

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 187 · function

```
void UE::RHICore::UpdateGlobalUniformBufferStats(int64 BufferSize,bool bAllocating)
```

AST · строки 187–193

```
189 Объявляет — const int64 BufferSizeDelta = bAllocating ? static_cast<int64>(BufferSize) : -static_cast<int64>(BufferSize);
191 Вызывает INC_MEMORY_STAT_BY(STAT_UniformBufferMemory, BufferSizeDelta)
192 Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GRHIGlobals.UniformBufferMemorySize, BufferSizeDelta)
```

<a id="sym-1518508"></a>

## UE::RHICore::UpdateReservedResourceStatsOnCommit

Source/Runtime/RHICore/Private/RHICoreStats.cpp, строка 195 · function

```
void UE::RHICore::UpdateReservedResourceStatsOnCommit(int64 CommitDelta,bool bBuffer,bool bCommitting)
```

AST · строки 195–211

```
197 Ветка препроцессора — #if STATS
198   Объявляет — const int64 CommittedDelta = bCommitting ? static_cast<int64>(CommitDelta) : -static_cast<int64>(CommitDelta);
200   Если (bBuffer)
202     Вызывает INC_MEMORY_STAT_BY(STAT_ReservedCommittedBufferMemory, CommittedDelta)
203     Вызывает DEC_MEMORY_STAT_BY(STAT_ReservedUncommittedBufferMemory, CommittedDelta)
205   Иначе
207     Вызывает INC_MEMORY_STAT_BY(STAT_ReservedCommittedTextureMemory, CommittedDelta)
208     Вызывает DEC_MEMORY_STAT_BY(STAT_ReservedUncommittedTextureMemory, CommittedDelta)
```

<a id="sym-1518509"></a>

## LLM_DEFINE_TAG

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 86 · prototype

```
LLM_DEFINE_TAG(RHITransientResources,NAME_None,NAME_None,GET_STATFNAME (STAT_RHITransientResourcesLLM),GET_STATFNAME (STAT_EngineSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1518510"></a>

## FRHITransientMemoryStats::Submit

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 90 · function

```
void FRHITransientMemoryStats::Submit(uint64 UsedSize)
```

AST · строки 90–118

```
92 Объявляет — const int32 CreateResourceCount = Textures.CreateCount + Buffers.CreateCount;
93 Объявляет — const int64 MemoryUsed = UsedSize;
94 Объявляет — const int64 MemoryRequested = AliasedSize;
95 Объявляет — const float ToMB = 1.0f / (1024.0f * 1024.0f);
97 Вызывает TRACE_COUNTER_SET(TransientResourceCreateCount, CreateResourceCount)
98 Вызывает TRACE_COUNTER_SET(TransientTextureCreateCount, Textures.CreateCount)
99 Вызывает TRACE_COUNTER_SET(TransientBufferCreateCount, Buffers.CreateCount)
100 Вызывает TRACE_COUNTER_SET(TransientMemoryUsed, MemoryUsed)
101 Вызывает TRACE_COUNTER_SET(TransientMemoryRequested, MemoryRequested)
103 Вызывает CSV_CUSTOM_STAT_GLOBAL(TransientResourceCreateCount, CreateResourceCount, ECsvCustomStatOp::Set)
104 Вызывает CSV_CUSTOM_STAT_GLOBAL(TransientMemoryUsedMB, static_cast<float>(MemoryUsed * ToMB) , ECsvCustomStatOp::Set)
105 Вызывает CSV_CUSTOM_STAT_GLOBAL(TransientMemoryAliasedMB, static_cast<float>(MemoryRequested * ToMB), ECsvCustomStatOp::Set)
107 Вызывает SET_MEMORY_STAT(STAT_RHITransientMemoryUsed, UsedSize)
108 Вызывает SET_MEMORY_STAT(STAT_RHITransientMemoryAliased, AliasedSize)
109 Вызывает SET_MEMORY_STAT(STAT_RHITransientMemoryRequested, Textures.AllocatedSize + Buffers.AllocatedSize)
110 Вызывает SET_MEMORY_STAT(STAT_RHITransientBufferMemoryRequested, Buffers.AllocatedSize)
111 Вызывает SET_MEMORY_STAT(STAT_RHITransientTextureMemoryRequested, Textures.AllocatedSize)
113 Вызывает SET_DWORD_STAT(STAT_RHITransientTextures, Textures.AllocationCount)
114 Вызывает SET_DWORD_STAT(STAT_RHITransientBuffers, Buffers.AllocationCount)
115 Вызывает SET_DWORD_STAT(STAT_RHITransientResources, Textures.AllocationCount + Buffers.AllocationCount)
117 Вызывает Reset()
```

<a id="sym-1518511"></a>

## FRHITransientHeapAllocator::FRHITransientHeapAllocator

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 124 · function

```
FRHITransientHeapAllocator::FRHITransientHeapAllocator(uint64 InCapacity,uint32 InAlignment)
```

AST · строки 124–130

```
125 Инициализирует — : Capacity(InCapacity) , AlignmentMin(InAlignment)
128 Записывает в HeadHandle значение CreateRange()
129 Вызывает InsertRange(HeadHandle, nullptr, {}, 0, Capacity)
```

<a id="sym-1518512"></a>

## FRHITransientHeapAllocator::Allocate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 132 · function

```
FRHITransientHeapAllocation FRHITransientHeapAllocator::Allocate(const FRHITransientAllocationFences & Fences,uint64 Size,uint32 Alignment,TArray<FAliasingOverlap> & OutAliasingOverlaps)
```

AST с фрагментами · строки 132–259

```
134 Вызывает check(Size > 0)
136 Если (Alignment < AlignmentMin)
138   Записывает в Alignment значение AlignmentMin
141 Объявляет — TArray<FRangeHandle, TInlineAllocator<64>> RangeCandidates;
143 Объявляет — FRangeHandle Handle = GetFirstFreeRangeHandle();
144 Объявляет — FRangeHandle FirstPreviousHandle = HeadHandle;
145 Объявляет — FRangeHandle PreviousHandle = InvalidRangeHandle;
146 Объявляет — uint64 FirstAllocationRegionMin = 0;
147 Объявляет — uint64 AllocationMin = 0;
148 Объявляет — uint64 AllocationMax = 0;
149 Объявляет — uint64 NextRangeMin = 0;
150 Объявляет — uint64 LeftoverSize = 0;
151 Объявляет — bool bAllocationComplete = false;
153 Цикл с условием — while (Handle != InvalidRangeHandle)
155   Объявляет — FRange& Range = Ranges[Handle];
156   Объявляет — const uint64 RangeMax = Range.Offset + Range.Size;
158   Объявляет — const auto NextRegion = [&] { PreviousHandle = Handle; Handle = Range.NextFreeHandle; };
165   Если (RangeCandidates.IsEmpty())
167     Объявляет — const uint64 AlignedOffset = Align(GpuVirtualAddress + Range.Offset, Alignment) - GpuVirtualAddress;
170     Если (AlignedOffset >= RangeMax)
172       Записывает в FirstPreviousHandle значение InvalidRangeHandle
173       Вызывает NextRegion()
174       Переходит к следующей итерации — continue;
177     Записывает в FirstAllocationRegionMin значение NextRangeMin = Range.Offset
178     Записывает в AllocationMin значение AlignedOffset
179     Записывает в AllocationMax значение AlignedOffset + Size
183   Если (Range.Offset == NextRangeMin)
185     Операция — ON_SCOPE_EXIT { NextRegion(); }
187     Если (!FRHITransientAllocationFences::Contains(Range.Fences, Fences))
189       Если (FirstPreviousHandle == InvalidRangeHandle)
191         Записывает в FirstPreviousHandle значение PreviousHandle
194       Вызывает RangeCandidates.Emplace(Handle)
197       Если (AllocationMax <= RangeMax)
199         Записывает в LeftoverSize значение RangeMax - AllocationMax
200         Записывает в bAllocationComplete значение true
201         Выходит из ближайшего цикла или switch — break;
204       Обновляет NextRangeMin операцией += с Range.Size
205       Переходит к следующей итерации — continue;
209   Вызывает RangeCandidates.Reset()
210   Записывает в FirstPreviousHandle значение InvalidRangeHandle
213 Объявляет — FRHITransientHeapAllocation Allocation;
215 Если (bAllocationComplete)
217   Вызывает check(!RangeCandidates.IsEmpty())
218   Объявляет — const uint64 AlignedSize = AllocationMax - FirstAllocationRegionMin;
219   Объявляет — const uint64 AlignmentPad = AlignedSize - Size;
221   Операция — AllocationCount++
222   Обновляет UsedSize операцией += с AlignedSize
223   Обновляет AlignmentWaste операцией += с AlignmentPad
225   Цикл — for (int32 Index = 0; Index < RangeCandidates.Num(); ++Index)
227     Объявляет — int32 RangeIndex = RangeCandidates[Index];
228     Объявляет — const FRange& Range = Ranges[RangeIndex];
230     Если (FRHITransientResource* ResourceToOverlap = Range.Resource)
232       Вызывает OutAliasingOverlaps.Emplace(ResourceToOverlap, FRHITransientAllocationFences::GetAcquireFence(Range.Fences, Fences))
235     Если (Index < RangeCandidates.Num() - 1)
237       Вызывает RemoveRange(FirstPreviousHandle, RangeIndex)
241   Если (LeftoverSize > 0)
243     Объявляет — FRange& LastRange = Ranges[RangeCandidates.Last()];
244     Записывает в LastRange.Offset значение AllocationMax
245     Записывает в LastRange.Size значение LeftoverSize
247   Иначе
249     Вызывает RemoveRange(FirstPreviousHandle, RangeCandidates.Last())
252   Записывает в Allocation.Size значение Size
253   Записывает в Allocation.Offset значение AllocationMin
254   Записывает в Allocation.AlignmentPad значение AlignmentPad
257 Вызывает Validate()
258 Возвращает Allocation
```

<a id="sym-1518513"></a>

## FRHITransientHeapAllocator::Allocate::__anon762155db0102

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 159 · function

```
FRHITransientHeapAllocator::Allocate::__anon762155db0102
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — [&]
160 Записывает в PreviousHandle значение Handle
161 Записывает в Handle значение Range.NextFreeHandle
```

<a id="sym-1518514"></a>

## FRHITransientHeapAllocator::Deallocate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 261 · function

```
void FRHITransientHeapAllocator::Deallocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

AST · строки 261–296

```
263 Вызывает check(Resource)
264 Объявляет — const FRHITransientHeapAllocation& Allocation = Resource->GetHeapAllocation();
265 Вызывает check(Allocation.Size > 0 && Allocation.Size <= UsedSize)
268 Объявляет — const uint64 RangeToFreeOffset = Allocation.Offset - Allocation.AlignmentPad;
269 Объявляет — const uint64 RangeToFreeSize = Allocation.Size + Allocation.AlignmentPad;
270 Объявляет — const uint64 RangeToFreeEnd = RangeToFreeOffset + RangeToFreeSize;
272 Объявляет — FRangeHandle PreviousHandle = HeadHandle;
273 Объявляет — FRangeHandle Handle = GetFirstFreeRangeHandle();
275 Цикл с условием — while (Handle != InvalidRangeHandle)
277   Объявляет — const FRange& Range = Ranges[Handle];
280   Если (RangeToFreeOffset < Range.Offset)
282     Выходит из ближайшего цикла или switch — break;
285   Записывает в PreviousHandle значение Handle
286   Записывает в Handle значение Range.NextFreeHandle
289 Вызывает InsertRange(PreviousHandle, Resource, Fences, RangeToFreeOffset, RangeToFreeSize)
291 Обновляет UsedSize операцией -= с RangeToFreeSize
292 Обновляет AlignmentWaste операцией -= с Allocation.AlignmentPad
293 Операция — AllocationCount--
295 Вызывает Validate()
```

<a id="sym-1518515"></a>

## FRHITransientHeapAllocator::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 298 · function

```
void FRHITransientHeapAllocator::Flush()
```

AST · строки 298–324

```
300 Объявляет — FRangeHandle Handle = GetFirstFreeRangeHandle();
301 Объявляет — FRangeHandle PreviousHandle = InvalidRangeHandle;
303 Цикл с условием — while (Handle != InvalidRangeHandle)
305   Объявляет — FRange& Range = Ranges[Handle];
306   Записывает в Range.Fences значение {}
307   Записывает в Range.Resource значение nullptr
309   Если (PreviousHandle != InvalidRangeHandle)
311     Объявляет — FRange& PreviousRange = Ranges[PreviousHandle];
313     Если (PreviousRange.Offset + PreviousRange.Size == Range.Offset)
315       Обновляет PreviousRange.Size операцией += с Range.Size
316       Записывает в Handle значение RemoveRange(PreviousHandle, Handle)
317       Переходит к следующей итерации — continue;
321   Записывает в Handle значение Range.NextFreeHandle
322   Записывает в PreviousHandle значение Handle
```

<a id="sym-1518516"></a>

## FRHITransientHeapAllocator::Validate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 326 · function

```
void FRHITransientHeapAllocator::Validate()
```

AST · строки 326–354

```
328 Ветка препроцессора — #if UE_BUILD_DEBUG
329   Объявляет — uint64 DerivedFreeSize = 0;
331   Объявляет — FRangeHandle PreviousHandle = HeadHandle;
332   Объявляет — FRangeHandle NextHandle = InvalidRangeHandle;
333   Объявляет — FRangeHandle Handle = GetFirstFreeRangeHandle();
335   Цикл с условием — while (Handle != InvalidRangeHandle)
337     Объявляет — const FRange& Range = Ranges[Handle];
338     Обновляет DerivedFreeSize операцией += с Range.Size
340     Если (PreviousHandle != HeadHandle)
342       Объявляет — const FRange& PreviousRange = Ranges[PreviousHandle];
345       Вызывает check(PreviousRange.Offset + PreviousRange.Size <= Range.Offset)
348     Записывает в PreviousHandle значение Handle
349     Записывает в Handle значение Range.NextFreeHandle
352   Вызывает check(Capacity == DerivedFreeSize + UsedSize)
```

<a id="sym-1518517"></a>

## FRHITransientHeap::CreateTexture

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 358 · function

```
FRHITransientTexture * FRHITransientHeap::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 CurrentAllocatorCycle,uint64 TextureSize,uint32 TextureAlignment,FCreateTextureFunction CreateTextureFunction)
```

AST · строки 358–386

```
367 Объявляет — FRHITransientHeapAllocation Allocation = Allocator.Allocate(Fences, TextureSize, TextureAlignment, AliasingOverlaps);
368 Записывает в Allocation.Heap значение this
370 Если (!Allocation.IsValid())
372   Возвращает nullptr
375 Объявляет — FRHITransientTexture* Texture = Textures.Acquire(ComputeHash(CreateInfo, Allocation.Offset), [&](uint64 Hash) { Stats.Textures.CreateCount++; return CreateTextureFunction(FResourceInitializer(Allocation, Hash)); });
381 Вызывает check(Texture)
382 Вызывает Texture->Acquire(DebugName, Fences.GetSinglePipeline(), Fences.GetPipelines(), CurrentAllocatorCycle)
383 Вызывает AllocateMemoryInternal(Texture, Allocation)
384 Вызывает Stats.AllocateTexture(Allocation.Size)
385 Возвращает Texture
```

<a id="sym-1518518"></a>

## FRHITransientHeap::CreateTexture::__anon762155db0202

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 376 · function

```
FRHITransientHeap::CreateTexture::__anon762155db0202(uint64 Hash)
```

Лямбда AST · строки 376–379

```
375 Захват лямбды — [&]
377 Операция — Stats.Textures.CreateCount++
378 Возвращает CreateTextureFunction(FResourceInitializer(Allocation, Hash))
```

<a id="sym-1518519"></a>

## FRHITransientHeap::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 388 · function

```
void FRHITransientHeap::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

AST · строки 388–392

```
390 Вызывает DeallocateMemoryInternal(Texture, Fences)
391 Вызывает Stats.DeallocateTexture(Texture->GetSize())
```

<a id="sym-1518520"></a>

## FRHITransientHeap::CreateBuffer

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 394 · function

```
FRHITransientBuffer * FRHITransientHeap::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 CurrentAllocatorCycle,uint64 BufferSize,uint32 BufferAlignment,FCreateBufferFunction CreateBufferFunction)
```

AST · строки 394–422

```
403 Объявляет — FRHITransientHeapAllocation Allocation = Allocator.Allocate(Fences, BufferSize, BufferAlignment, AliasingOverlaps);
404 Записывает в Allocation.Heap значение this
406 Если (!Allocation.IsValid())
408   Возвращает nullptr
411 Объявляет — FRHITransientBuffer* Buffer = Buffers.Acquire(ComputeHash(CreateInfo, Allocation.Offset), [&](uint64 Hash) { Stats.Buffers.CreateCount++; return CreateBufferFunction(FResourceInitializer(Allocation, Hash)); });
417 Вызывает check(Buffer)
418 Вызывает Buffer->Acquire(DebugName, Fences.GetSinglePipeline(), Fences.GetPipelines(), CurrentAllocatorCycle)
419 Вызывает AllocateMemoryInternal(Buffer, Allocation)
420 Вызывает Stats.AllocateBuffer(Allocation.Size)
421 Возвращает Buffer
```

<a id="sym-1518521"></a>

## FRHITransientHeap::CreateBuffer::__anon762155db0302

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 412 · function

```
FRHITransientHeap::CreateBuffer::__anon762155db0302(uint64 Hash)
```

Лямбда AST · строки 412–415

```
411 Захват лямбды — [&]
413 Операция — Stats.Buffers.CreateCount++
414 Возвращает CreateBufferFunction(FResourceInitializer(Allocation, Hash))
```

<a id="sym-1518522"></a>

## FRHITransientHeap::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 424 · function

```
void FRHITransientHeap::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

AST · строки 424–428

```
426 Вызывает DeallocateMemoryInternal(Buffer, Fences)
427 Вызывает Stats.DeallocateBuffer(Buffer->GetSize())
```

<a id="sym-1518523"></a>

## FRHITransientHeap::AllocateMemoryInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 430 · function

```
void FRHITransientHeap::AllocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientHeapAllocation & Allocation)
```

AST · строки 430–441

```
432 Записывает в Resource->GetHeapAllocation() значение Allocation
434 Перебор — for (const FRHITransientHeapAllocator::FAliasingOverlap& AliasingOverlap : AliasingOverlaps)
436   Вызывает Resource->AddAliasingOverlap(AliasingOverlap.Resource, AliasingOverlap.AcquireFence)
438 Вызывает AliasingOverlaps.Reset()
440 Записывает в CommitSize значение FMath::Max(CommitSize, Allocation.Offset + Allocation.Size)
```

<a id="sym-1518524"></a>

## FRHITransientHeap::DeallocateMemoryInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 443 · function

```
void FRHITransientHeap::DeallocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

AST · строки 443–447

```
445 Вызывает Resource->Discard(Fences)
446 Вызывает Allocator.Deallocate(Resource, Fences)
```

<a id="sym-1518525"></a>

## FRHITransientHeap::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 449 · function

```
void FRHITransientHeap::Flush(uint64 AllocatorCycle,FRHITransientMemoryStats & OutMemoryStats,FRHITransientAllocationStats * OutAllocationStats)
```

AST · строки 449–517

```
451 Объявляет — const bool bHasDeallocations = Stats.HasDeallocations();
452 Вызывает OutMemoryStats.Accumulate(Stats)
453 Вызывает Stats.Reset()
455 Вызывает Allocator.Flush()
457 Если (OutAllocationStats)
459   Объявляет — const auto AddResourceToStats = [](FRHITransientAllocationStats& AllocationStats, FRHITransientResource* Resource) { const FRHITransientHeapAllocation& HeapAllocation = Resource->GetHeapAllocation(); FRHITransientAllocationStats::FAllocation Allocation; Allocation.OffsetMin = HeapAllocation.Offset; Allocation.OffsetMax = HeapAllocation.Offset + HeapAllocation.Size; Allocation.MemoryRangeIndex = AllocationStats.MemoryRanges.Num(); AllocationStats.Resources.Emplace(Resource, FRHITransientAllocationStats::FAllocationArray{ Allocation }); };
471   Вызывает OutAllocationStats->Resources.Reserve(OutAllocationStats->Resources.Num() + Textures.GetAllocatedCount() + Buffers.GetAllocatedCount())
473   Перебор — for (FRHITransientTexture* Texture : Textures.GetAllocated())
475     Вызывает AddResourceToStats(*OutAllocationStats, Texture)
478   Перебор — for (FRHITransientBuffer* Buffer : Buffers.GetAllocated())
480     Вызывает AddResourceToStats(*OutAllocationStats, Buffer)
483   Объявляет — FRHITransientAllocationStats::FMemoryRange MemoryRange;
484   Записывает в MemoryRange.Capacity значение GetCapacity()
485   Записывает в MemoryRange.CommitSize значение GetCommitSize()
486   Вызывает OutAllocationStats->MemoryRanges.Add(MemoryRange)
490 Объявляет — uint64 CurrentMax = CommitSizeMax.load(std::memory_order_relaxed);
491 Цикл с условием — while (CommitSize > CurrentMax && !CommitSizeMax.compare_exchange_weak(CurrentMax, CommitSize, std::memory_order_relaxed))
493 Если (bHasDeallocations)
495   Записывает в CommitSize значение 0
498   Вызывает Textures.Forfeit(GFrameCounterRenderThread)
500   Перебор — for (FRHITransientTexture* Texture : Textures.GetAllocated())
502     Объявляет — const FRHITransientHeapAllocation& Allocation = Texture->GetHeapAllocation();
503     Записывает в CommitSize значение FMath::Max(CommitSize, Allocation.Offset + Allocation.Size)
508   Вызывает Buffers.Forfeit(GFrameCounterRenderThread)
510   Перебор — for (FRHITransientBuffer* Buffer : Buffers.GetAllocated())
512     Объявляет — const FRHITransientHeapAllocation& Allocation = Buffer->GetHeapAllocation();
513     Записывает в CommitSize значение FMath::Max(CommitSize, Allocation.Offset + Allocation.Size)
```

<a id="sym-1518526"></a>

## FRHITransientHeap::Flush::__anon762155db0402

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 460 · function

```
FRHITransientHeap::Flush::__anon762155db0402(FRHITransientAllocationStats& AllocationStats, FRHITransientResource* Resource)
```

Лямбда AST · строки 460–469

```
459 Захват лямбды — []
461 Объявляет — const FRHITransientHeapAllocation& HeapAllocation = Resource->GetHeapAllocation();
463 Объявляет — FRHITransientAllocationStats::FAllocation Allocation;
464 Записывает в Allocation.OffsetMin значение HeapAllocation.Offset
465 Записывает в Allocation.OffsetMax значение HeapAllocation.Offset + HeapAllocation.Size
466 Записывает в Allocation.MemoryRangeIndex значение AllocationStats.MemoryRanges.Num()
468 Вызывает AllocationStats.Resources.Emplace(Resource, FRHITransientAllocationStats::FAllocationArray{ Allocation })
```

<a id="sym-1518527"></a>

## FRHITransientHeapCache::FInitializer::CreateDefault

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 521 · function

```
FRHITransientHeapCache::FInitializer FRHITransientHeapCache::FInitializer::CreateDefault()
```

Границы Ctags · строки 521–530

```
523 Объявляет — FInitializer Initializer;
524 Записывает в Initializer.MinimumHeapSize значение GRHITransientAllocatorMinimumHeapSize * 1024 * 1024
525 Записывает в Initializer.HeapAlignment значение 64 * 1024
526 Записывает в Initializer.BufferCacheSize значение GRHITransientAllocatorBufferCacheSize
527 Записывает в Initializer.TextureCacheSize значение GRHITransientAllocatorTextureCacheSize
528 Записывает в Initializer.GarbageCollectLatency значение GRHITransientAllocatorGarbageCollectLatency
529 Возвращает Initializer
```

<a id="sym-1518528"></a>

## FRHITransientHeapCache::~FRHITransientHeapCache

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 532 · function

```
FRHITransientHeapCache::~FRHITransientHeapCache()
```

AST · строки 532–540

```
534 Перебор — for (FRHITransientHeap* Heap : LiveList)
536   Операция — delete Heap
538 Вызывает LiveList.Empty()
539 Вызывает FreeList.Empty()
```

<a id="sym-1518529"></a>

## FRHITransientHeapCache::Acquire

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 542 · function

```
FRHITransientHeap * FRHITransientHeapCache::Acquire(uint64 FirstAllocationSize,ERHITransientHeapFlags FirstAllocationHeapFlags)
```

AST · строки 542–581

```
544 Объявляет — FScopeLock Lock(&CriticalSection);
546 Цикл — for (int32 HeapIndex = FreeList.Num() - 1; HeapIndex >= 0; --HeapIndex)
548   Объявляет — FRHITransientHeap* Heap = FreeList[HeapIndex];
550   Если (Heap->IsAllocationSupported(FirstAllocationSize, FirstAllocationHeapFlags))
552     Вызывает FreeList.RemoveAt(HeapIndex)
553     Возвращает Heap
557 Объявляет — FRHITransientHeap::FInitializer HeapInitializer;
558 Записывает в HeapInitializer.Size значение GetHeapSize(FirstAllocationSize)
559 Записывает в HeapInitializer.Alignment значение Initializer.HeapAlignment
560 Если (GNumExplicitGPUsForRendering > 1)
565   Записывает в HeapInitializer.Flags значение Initializer.bSupportsAllHeapFlags && FirstAllocationHeapFlags != ERHITransientHeapFlags::AllowNNEBuffers ? ERHITransientHeapFlags::AllowBuffers | ERHITransientHeapFlags::AllowTextures | ERHITransientHeapFlags::AllowRenderTargets : FirstAllocationHeapFlags
568 Иначе
570   Записывает в HeapInitializer.Flags значение Initializer.bSupportsAllHeapFlags ? ERHITransientHeapFlags::AllowAll : FirstAllocationHeapFlags
572 Записывает в HeapInitializer.TextureCacheSize значение Initializer.TextureCacheSize
573 Записывает в HeapInitializer.BufferCacheSize значение Initializer.BufferCacheSize
575 Вызывает LLM_SCOPE_BYTAG(RHITransientResources)
576 Объявляет — FRHITransientHeap* Heap = CreateHeap(HeapInitializer);
577 Вызывает check(Heap)
579 Вызывает LiveList.Emplace(Heap)
580 Возвращает Heap
```

<a id="sym-1518530"></a>

## FRHITransientHeapCache::Forfeit

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 583 · function

```
void FRHITransientHeapCache::Forfeit(TConstArrayView<FRHITransientHeap * > InForfeitedHeaps)
```

AST · строки 583–595

```
585 Объявляет — FScopeLock Lock(&CriticalSection);
587 Вызывает LiveList.Reserve(InForfeitedHeaps.Num())
588 Цикл — for (int32 HeapIndex = InForfeitedHeaps.Num() - 1; HeapIndex >= 0; --HeapIndex)
590   Объявляет — FRHITransientHeap* Heap = InForfeitedHeaps[HeapIndex];
591   Вызывает check(Heap->IsEmpty())
592   Записывает в Heap->LastUsedGarbageCollectCycle значение GarbageCollectCycle
593   Вызывает FreeList.Add(Heap)
```

<a id="sym-1518531"></a>

## FRHITransientHeapCache::GarbageCollect

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 597 · function

```
void FRHITransientHeapCache::GarbageCollect()
```

AST · строки 597–627

```
599 Объявляет — FScopeLock Lock(&CriticalSection);
601 Объявляет — uint64 TotalCommitSize = 0;
603 Цикл — for (int32 HeapIndex = 0; HeapIndex < FreeList.Num(); ++HeapIndex)
605   Объявляет — FRHITransientHeap* Heap = FreeList[HeapIndex];
607   Если (Heap->GetLastUsedGarbageCollectCycle() + Initializer.GarbageCollectLatency <= GarbageCollectCycle)
609     Вызывает FreeList.RemoveAt(HeapIndex)
610     Вызывает LiveList.Remove(Heap)
611     Операция — HeapIndex--
613     Операция — delete Heap
617 Перебор — for (FRHITransientHeap* Heap : LiveList)
619   Обновляет TotalCommitSize операцией += с Initializer.bSupportsVirtualMapping ? Heap->CommitSizeMax.exchange(0, std::memory_order_relaxed) : Heap->GetCapacity()
622 Вызывает TRACE_COUNTER_SET(TransientMemoryRangeCount, LiveList.Num())
624 Вызывает Stats.Submit(TotalCommitSize)
626 Операция — GarbageCollectCycle++
```

<a id="sym-1518532"></a>

## FRHITransientResourceHeapAllocator::FRHITransientResourceHeapAllocator

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 631 · function

```
FRHITransientResourceHeapAllocator::FRHITransientResourceHeapAllocator(FRHITransientHeapCache & InHeapCache)
```

AST · строки 631–633

```
632 Инициализирует — : HeapCache(InHeapCache)
633 Пустое тело функции.
```

<a id="sym-1518533"></a>

## FRHITransientResourceHeapAllocator::~FRHITransientResourceHeapAllocator

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 635 · prototype

```
FRHITransientResourceHeapAllocator::~FRHITransientResourceHeapAllocator()
```

Явное объявление · строки 635–635

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518534"></a>

## FRHITransientResourceHeapAllocator::CreateTextureInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 637 · function

```
FRHITransientTexture * FRHITransientResourceHeapAllocator::CreateTextureInternal(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 TextureSize,uint32 TextureAlignment,FRHITransientHeap::FCreateTextureFunction CreateTextureFunction)
```

AST с фрагментами · строки 637–684

```
645 Объявляет — const ERHITransientHeapFlags TextureHeapFlags = EnumHasAnyFlags(CreateInfo.Flags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable | TexCreate_DepthStencilResolveTarget) ? ERHITransientHeapFlags::AllowRenderTargets : ERHITransientHeapFlags::AllowTextures;
650 Объявляет — FRHITransientTexture* Texture = nullptr;
652 Перебор — for (FRHITransientHeap* Heap : Heaps)
654   Если (!Heap->IsAllocationSupported(TextureSize, TextureHeapFlags))
656     Переходит к следующей итерации — continue;
659   Записывает в Texture значение Heap->CreateTexture(CreateInfo, DebugName, Fences, CurrentCycle, TextureSize, TextureAlignment, CreateTextureFunction)
661   Если (Texture)
663     Выходит из ближайшего цикла или switch — break;
667 Если (!Texture)
669   Объявляет — FRHITransientHeap* Heap = HeapCache.Acquire(TextureSize, TextureHeapFlags);
670   Вызывает Heaps.Emplace(Heap)
672   Записывает в Texture значение Heap->CreateTexture(CreateInfo, DebugName, Fences, CurrentCycle, TextureSize, TextureAlignment, CreateTextureFunction)
675 Если (!Texture)
677   Вызывает UE_LOG(LogRHICore, Fatal, TEXT("Transient allocator failed to allocate Texture %s. Extent: (%u, %u), Depth: %u, ArraySize: %u, NumMips: %u. Allocation Size: %" UINT64_FMT ", Allocation Alignment %u."), DebugName, CreateInfo.Extent.X, CreateInfo.Extent.Y, CreateInfo.Depth, CreateInfo.ArraySize, CreateInfo.NumMips, TextureSize, TextureAlignment)
682 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Emplace(Texture))
683 Возвращает Texture
```

<a id="sym-1518535"></a>

## FRHITransientResourceHeapAllocator::CreateBufferInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 686 · function

```
FRHITransientBuffer * FRHITransientResourceHeapAllocator::CreateBufferInternal(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint32 BufferSize,uint32 BufferAlignment,FRHITransientHeap::FCreateBufferFunction CreateBufferFunction)
```

AST · строки 686–734

```
694 Объявляет — FRHITransientBuffer* Buffer = nullptr;
696 Ветка препроцессора — #if WITH_MGPU
697   Объявляет — ERHITransientHeapFlags BufferHeapFlag = (GNumExplicitGPUsForRendering > 1) && EnumHasAnyFlags(CreateInfo.Usage, EBufferUsageFlags::NNE) ? ERHITransientHeapFlags::AllowNNEBuffers : ERHITransientHeapFlags::AllowBuffers;
698   Ветка препроцессора — #else
699     Объявляет — ERHITransientHeapFlags BufferHeapFlag = ERHITransientHeapFlags::AllowBuffers;
702 Перебор — for (FRHITransientHeap* Heap : Heaps)
704   Если (!Heap->IsAllocationSupported(BufferSize, BufferHeapFlag))
706     Переходит к следующей итерации — continue;
709   Записывает в Buffer значение Heap->CreateBuffer(CreateInfo, DebugName, Fences, CurrentCycle, BufferSize, BufferAlignment, CreateBufferFunction)
711   Если (Buffer)
713     Выходит из ближайшего цикла или switch — break;
717 Если (!Buffer)
719   Объявляет — FRHITransientHeap* Heap = HeapCache.Acquire(BufferSize, BufferHeapFlag);
720   Вызывает Heaps.Emplace(Heap)
722   Записывает в Buffer значение Heap->CreateBuffer(CreateInfo, DebugName, Fences, CurrentCycle, BufferSize, BufferAlignment, CreateBufferFunction)
725 Если (!Buffer)
727   Вызывает UE_LOGF(LogRHICore, Fatal, "Transient allocator failed to allocate Buffer %ls. Size: %u, Stride: %u. Allocation Size: %u, Allocation Alignment %u.", DebugName, CreateInfo.Size, CreateInfo.Stride, BufferSize, BufferAlignment)
732 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Emplace(Buffer))
733 Возвращает Buffer
```

<a id="sym-1518536"></a>

## FRHITransientResourceHeapAllocator::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 736 · function

```
void FRHITransientResourceHeapAllocator::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

AST · строки 736–749

```
738 Вызывает check(Texture)
740 Объявляет — FRHITransientHeap* Heap = Texture->GetHeapAllocation().Heap;
742 Вызывает check(Heap)
743 Вызывает check(Heaps.Contains(Heap))
745 Вызывает Heap->DeallocateMemory(Texture, Fences)
746 Операция — DeallocationCount++
748 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Remove(Texture))
```

<a id="sym-1518537"></a>

## FRHITransientResourceHeapAllocator::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 751 · function

```
void FRHITransientResourceHeapAllocator::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

AST · строки 751–764

```
753 Вызывает check(Buffer)
755 Объявляет — FRHITransientHeap* Heap = Buffer->GetHeapAllocation().Heap;
757 Вызывает check(Heap)
758 Вызывает check(Heaps.Contains(Heap))
760 Вызывает Heap->DeallocateMemory(Buffer, Fences)
761 Операция — DeallocationCount++
763 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Remove(Buffer))
```

<a id="sym-1518538"></a>

## FRHITransientResourceHeapAllocator::SetCreateMode

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 766 · function

```
void FRHITransientResourceHeapAllocator::SetCreateMode(ERHITransientResourceCreateMode InCreateMode)
```

AST с фрагментами · строки 766–776

```
768 Объявляет — const bool bSupportsParallelResourceCreation = GRHITransientAllocatorParallelResourceCreation #if NV_AFTERMATH // Aftermath adds locks that serialize placed resource creation. && !UE::RHICore::Nvidia::Aftermath::IsResourceTrackingEnabled() #endif ;
775 Записывает в CreateMode значение bSupportsParallelResourceCreation ? InCreateMode : ERHITransientResourceCreateMode::Inline
```

<a id="sym-1518539"></a>

## FRHITransientResourceHeapAllocator::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 778 · function

```
void FRHITransientResourceHeapAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutAllocationStats)
```

AST · строки 778–828

```
780 Объявляет — FRHITransientMemoryStats Stats;
782 Объявляет — uint32 NumBuffers = 0;
783 Объявляет — uint32 NumTextures = 0;
785 Перебор — for (FRHITransientHeap* Heap : Heaps)
787   Вызывает Heap->Flush(CurrentCycle, Stats, OutAllocationStats)
789   Обновляет NumBuffers операцией += с Heap->Buffers.GetSize()
790   Обновляет NumTextures операцией += с Heap->Textures.GetSize()
793 Вызывает TRACE_COUNTER_SET(TransientBufferCacheSize, NumBuffers)
794 Вызывает TRACE_COUNTER_SET(TransientTextureCacheSize, NumTextures)
796 Если (DeallocationCount > 0)
800   Объявляет — TArray<FRHITransientHeap*, FConcurrentLinearArrayAllocator> EmptyHeaps;
801   Объявляет — TArray<FRHITransientHeap*, FConcurrentLinearArrayAllocator> ActiveHeaps;
802   Вызывает EmptyHeaps.Reserve(Heaps.Num())
803   Вызывает ActiveHeaps.Reserve(Heaps.Num())
805   Перебор — for (FRHITransientHeap* Heap : Heaps)
807     Если (Heap->IsEmpty())
809       Вызывает EmptyHeaps.Emplace(Heap)
811     Иначе
813       Вызывает ActiveHeaps.Emplace(Heap)
817   Вызывает HeapCache.Forfeit(EmptyHeaps)
818   Записывает в Heaps значение ActiveHeaps
819   Записывает в DeallocationCount значение 0
822 Вызывает RHICmdList.EnqueueLambda([&HeapCache = HeapCache, Stats](FRHICommandListBase&) { HeapCache.Stats.Accumulate(Stats); })
827 Операция — CurrentCycle++
```

<a id="sym-1518540"></a>

## FRHITransientResourceHeapAllocator::Flush::__anon762155db0502

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 823 · function

```
FRHITransientResourceHeapAllocator::Flush::__anon762155db0502(FRHICommandListBase&)
```

Лямбда AST · строки 823–825

```
822 Захват лямбды — [&HeapCache = HeapCache, Stats]
824 Вызывает HeapCache.Stats.Accumulate(Stats)
```

<a id="sym-1518541"></a>

## FRHITransientPageSpanAllocator::Init

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 834 · function

```
void FRHITransientPageSpanAllocator::Init()
```

AST · строки 834–845

```
836 Вызывает check(MaxSpanCount == MaxPageCount + 2)
838 Вызывает PageToSpanStart.AddDefaulted(MaxPageCount + 1)
839 Вызывает PageToSpanEnd.AddDefaulted(MaxPageCount + 1)
841 Вызывает PageSpans.AddDefaulted(MaxSpanCount)
842 Вызывает UnusedSpanList.AddDefaulted(MaxSpanCount)
844 Вызывает Reset()
```

<a id="sym-1518542"></a>

## FRHITransientPageSpanAllocator::Reset

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 847 · function

```
void FRHITransientPageSpanAllocator::Reset()
```

AST · строки 847–906

```
849 Записывает в FreePageCount значение MaxPageCount
850 Записывает в AllocationCount значение 0
853 Цикл — for (uint32 Index = 0; Index < MaxSpanCount; Index++)
855   Записывает в UnusedSpanList[Index] значение MaxSpanCount - 1 - Index
857 Записывает в UnusedSpanListCount значение MaxSpanCount
860 Объявляет — uint32 HeadSpanIndex = AllocSpan();
861 Объявляет — uint32 TailSpanIndex = AllocSpan();
862 Вызывает check(HeadSpanIndex == FreeSpanListHeadIndex)
863 Вызывает check(TailSpanIndex == FreeSpanListTailIndex)
865 Если (MaxPageCount > 0)
867   Объявляет — uint32 FirstFreeNodeIndex = AllocSpan();
870   Цикл — for (uint32 Index = 0; Index < 2; Index++)
872     Записывает в PageSpans[Index].Resource значение nullptr
873     Записывает в PageSpans[Index].Offset значение 0
874     Записывает в PageSpans[Index].Count значение 0
875     Записывает в PageSpans[Index].Fences значение {}
876     Записывает в PageSpans[Index].NextSpanIndex значение InvalidIndex
877     Записывает в PageSpans[Index].PrevSpanIndex значение InvalidIndex
878     Записывает в PageSpans[Index].bAllocated значение false
880   Записывает в PageSpans[HeadSpanIndex].NextSpanIndex значение FirstFreeNodeIndex
881   Записывает в PageSpans[TailSpanIndex].PrevSpanIndex значение FirstFreeNodeIndex
884   Записывает в PageSpans[FirstFreeNodeIndex].Resource значение nullptr
885   Записывает в PageSpans[FirstFreeNodeIndex].Offset значение 0
886   Записывает в PageSpans[FirstFreeNodeIndex].Count значение MaxPageCount
887   Записывает в PageSpans[FirstFreeNodeIndex].Fences значение {}
888   Записывает в PageSpans[FirstFreeNodeIndex].PrevSpanIndex значение HeadSpanIndex
889   Записывает в PageSpans[FirstFreeNodeIndex].NextSpanIndex значение TailSpanIndex
890   Записывает в PageSpans[FirstFreeNodeIndex].bAllocated значение false
893   Цикл — for (uint32 Index = 0; Index < MaxPageCount + 1; Index++)
895     Записывает в PageToSpanStart[Index] значение InvalidIndex
896     Записывает в PageToSpanEnd[Index] значение InvalidIndex
898   Записывает в PageToSpanStart[0] значение FirstFreeNodeIndex
899   Записывает в PageToSpanEnd[MaxPageCount] значение FirstFreeNodeIndex
901 Иначе
903   Записывает в PageSpans[HeadSpanIndex].NextSpanIndex значение TailSpanIndex
904   Записывает в PageSpans[TailSpanIndex].PrevSpanIndex значение HeadSpanIndex
```

<a id="sym-1518543"></a>

## FRHITransientPageSpanAllocator::Allocate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 908 · function

```
bool FRHITransientPageSpanAllocator::Allocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint32 PageCount,uint32 & OutNumPagesAllocated,uint32 & OutSpanIndex)
```

AST с фрагментами · строки 908–978

```
910 Записывает в OutNumPagesAllocated значение 0
912 Если (FreePageCount == 0)
914   Возвращает false
918 Объявляет — uint32 NumPagesToFind = PageCount;
919 Объявляет — uint32 FoundPages = 0;
920 Объявляет — FPageSpan& HeadSpan = PageSpans[FreeSpanListHeadIndex];
921 Объявляет — uint32 FirstSpanIndex = InvalidIndex;
922 Объявляет — uint32 LastSpanIndex = InvalidIndex;
923 Объявляет — uint32 SpanIndex = HeadSpan.NextSpanIndex;
924 Цикл с условием — while (SpanIndex != FreeSpanListTailIndex && SpanIndex != InvalidIndex && NumPagesToFind > 0)
926   Объявляет — FPageSpan& Span = PageSpans[SpanIndex];
927   Объявляет — uint32 NextSpanIndex = Span.NextSpanIndex;
929   Если (!FRHITransientAllocationFences::Contains(Span.Fences, Fences))
931     Если (NumPagesToFind <= Span.Count)
934       Если (Span.Count > NumPagesToFind)
936         Вызывает SplitSpan(SpanIndex, NumPagesToFind)
938       Вызывает check(NumPagesToFind == Span.Count)
940     Записывает в Span.bAllocated значение true
942     Записывает в NextSpanIndex значение Span.NextSpanIndex
943     Вызывает Unlink(SpanIndex)
944     Если (FirstSpanIndex == InvalidIndex)
946       Записывает в FirstSpanIndex значение LastSpanIndex = SpanIndex
948     Иначе
950       Вызывает InsertAfter(LastSpanIndex, SpanIndex)
951       Записывает в LastSpanIndex значение SpanIndex
955     Если (Span.Resource)
957       Вызывает Resource->AddAliasingOverlap(Span.Resource, FRHITransientAllocationFences::GetAcquireFence(Span.Fences, Fences))
960     Вызывает check(NumPagesToFind >= Span.Count)
961     Обновляет NumPagesToFind операцией -= с Span.Count
964   Записывает в SpanIndex значение NextSpanIndex
967 Объявляет — const uint32 NumPagesAllocated = PageCount - NumPagesToFind;
968 Если (NumPagesAllocated > 0)
970   Обновляет FreePageCount операцией -= с NumPagesAllocated
971   Операция — AllocationCount++
972   Записывает в OutSpanIndex значение FirstSpanIndex
973   Записывает в OutNumPagesAllocated значение NumPagesAllocated
976 Вызывает Validate()
977 Возвращает NumPagesAllocated != 0
```

<a id="sym-1518544"></a>

## FRHITransientPageSpanAllocator::Deallocate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 980 · function

```
void FRHITransientPageSpanAllocator::Deallocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint32 SpanIndex)
```

AST · строки 980–1003

```
982 Если (SpanIndex == InvalidIndex)
984   Завершает вызов без значения
986 Вызывает check(AllocationCount > 0)
987 Цикл с условием — while (SpanIndex != InvalidIndex)
989   Объявляет — FPageSpan& FreedSpan = PageSpans[SpanIndex];
990   Вызывает check(FreedSpan.bAllocated)
991   Обновляет FreePageCount операцией += с FreedSpan.Count
992   Объявляет — uint32 NextSpanIndex = FreedSpan.NextSpanIndex;
993   Записывает в FreedSpan.Resource значение Resource
994   Записывает в FreedSpan.Fences значение Fences
995   Записывает в FreedSpan.bAllocated значение false
996   Вызывает Unlink(SpanIndex)
997   Вызывает InsertAfter(FreeSpanListHeadIndex, SpanIndex)
998   Записывает в SpanIndex значение NextSpanIndex
1000 Операция — AllocationCount--
1002 Вызывает Validate()
```

<a id="sym-1518545"></a>

## FRHITransientPageSpanAllocator::SplitSpan

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1005 · function

```
void FRHITransientPageSpanAllocator::SplitSpan(uint32 InSpanIndex,uint32 InPageCount)
```

AST · строки 1005–1032

```
1007 Объявляет — FPageSpan& Span = PageSpans[InSpanIndex];
1008 Вызывает check(InPageCount <= Span.Count)
1009 Если (InPageCount < Span.Count)
1011   Объявляет — uint32 NewSpanIndex = AllocSpan();
1012   Объявляет — FPageSpan& NewSpan = PageSpans[NewSpanIndex];
1013   Записывает в NewSpan.Resource значение Span.Resource
1014   Записывает в NewSpan.Fences значение Span.Fences
1015   Записывает в NewSpan.NextSpanIndex значение Span.NextSpanIndex
1016   Записывает в NewSpan.PrevSpanIndex значение InSpanIndex
1017   Записывает в NewSpan.Count значение Span.Count - InPageCount
1018   Записывает в NewSpan.Offset значение Span.Offset + InPageCount
1019   Записывает в NewSpan.bAllocated значение Span.bAllocated
1020   Записывает в Span.Count значение InPageCount
1021   Записывает в Span.NextSpanIndex значение NewSpanIndex
1022   Если (NewSpan.NextSpanIndex != InvalidIndex)
1024     Записывает в PageSpans[NewSpan.NextSpanIndex].PrevSpanIndex значение NewSpanIndex
1028   Записывает в PageToSpanEnd[NewSpan.Offset] значение InSpanIndex
1029   Записывает в PageToSpanStart[NewSpan.Offset] значение NewSpanIndex
1030   Записывает в PageToSpanEnd[NewSpan.Offset + NewSpan.Count] значение NewSpanIndex
```

<a id="sym-1518546"></a>

## FRHITransientPageSpanAllocator::MergeSpans

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1034 · function

```
void FRHITransientPageSpanAllocator::MergeSpans(uint32 SpanIndex0,uint32 SpanIndex1)
```

AST · строки 1034–1055

```
1036 Объявляет — FPageSpan& Span0 = PageSpans[SpanIndex0];
1037 Объявляет — FPageSpan& Span1 = PageSpans[SpanIndex1];
1038 Вызывает check(Span0.Offset + Span0.Count == Span1.Offset)
1039 Вызывает check(Span0.bAllocated == Span1.bAllocated)
1040 Вызывает check(Span0.NextSpanIndex == SpanIndex1)
1041 Вызывает check(Span1.PrevSpanIndex == SpanIndex0)
1043 Объявляет — uint32 SpanIndexToKeep = SpanIndex0;
1044 Объявляет — uint32 SpanIndexToRemove = SpanIndex1;
1047 Записывает в PageToSpanStart[Span0.Offset] значение SpanIndexToKeep
1048 Записывает в PageToSpanStart[Span1.Offset] значение InvalidIndex
1049 Записывает в PageToSpanEnd[Span0.Offset + Span0.Count] значение InvalidIndex
1050 Записывает в PageToSpanEnd[Span1.Offset + Span1.Count] значение SpanIndexToKeep
1051 Обновляет Span0.Count операцией += с Span1.Count
1053 Вызывает Unlink(SpanIndexToRemove)
1054 Вызывает ReleaseSpan(SpanIndexToRemove)
```

<a id="sym-1518547"></a>

## FRHITransientPageSpanAllocator::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1057 · function

```
void FRHITransientPageSpanAllocator::Flush()
```

AST · строки 1057–1099

```
1059 Объявляет — uint32 PageIndex = 0;
1060 Цикл с условием — while (PageIndex < MaxPageCount)
1062   Объявляет — int32 SpanIndex = PageToSpanStart[PageIndex];
1063   Вызывает check(SpanIndex != InvalidIndex)
1064   Объявляет — FPageSpan& Span = PageSpans[SpanIndex];
1066   Если (!Span.bAllocated)
1068     Записывает в Span.Resource значение nullptr
1069     Записывает в Span.Fences значение {}
1071     Цикл с условием — while (true)
1074       Объявляет — int32 NextSpanIndex = PageToSpanStart[Span.Offset + Span.Count];
1076       Если (NextSpanIndex == InvalidIndex)
1078         Выходит из ближайшего цикла или switch — break;
1081       Объявляет — FPageSpan& NextPageSpan = PageSpans[NextSpanIndex];
1083       Если (NextPageSpan.bAllocated)
1085         Обновляет PageIndex операцией += с NextPageSpan.Count
1086         Выходит из ближайшего цикла или switch — break;
1089       Записывает в NextPageSpan.Resource значение nullptr
1090       Вызывает Unlink(SpanIndex)
1091       Вызывает InsertBefore(NextSpanIndex, SpanIndex)
1092       Вызывает MergeSpans(SpanIndex, NextSpanIndex)
1093       Вызывает Validate()
1097   Обновляет PageIndex операцией += с Span.Count
```

<a id="sym-1518548"></a>

## FRHITransientPageSpanAllocator::InsertAfter

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1102 · function

```
void FRHITransientPageSpanAllocator::InsertAfter(uint32 InsertPosition,uint32 InsertSpanIndex)
```

AST · строки 1102–1119

```
1104 Вызывает check(InsertPosition != InvalidIndex)
1105 Вызывает check(InsertSpanIndex != InvalidIndex)
1106 Объявляет — FPageSpan& SpanAtPos = PageSpans[InsertPosition];
1107 Объявляет — FPageSpan& SpanToInsert = PageSpans[InsertSpanIndex];
1108 Вызывает check(!SpanToInsert.IsLinked())
1111 Записывает в SpanToInsert.NextSpanIndex значение SpanAtPos.NextSpanIndex
1112 Если (SpanAtPos.NextSpanIndex != InvalidIndex)
1114   Записывает в PageSpans[SpanAtPos.NextSpanIndex].PrevSpanIndex значение InsertSpanIndex
1117 Записывает в SpanAtPos.NextSpanIndex значение InsertSpanIndex
1118 Записывает в SpanToInsert.PrevSpanIndex значение InsertPosition
```

<a id="sym-1518549"></a>

## FRHITransientPageSpanAllocator::InsertBefore

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1122 · function

```
void FRHITransientPageSpanAllocator::InsertBefore(uint32 InsertPosition,uint32 InsertSpanIndex)
```

AST · строки 1122–1140

```
1124 Вызывает check(InsertPosition != InvalidIndex && InsertPosition != 0)
1125 Вызывает check(InsertSpanIndex != InvalidIndex)
1126 Объявляет — FPageSpan& SpanAtPos = PageSpans[InsertPosition];
1127 Объявляет — FPageSpan& SpanToInsert = PageSpans[InsertSpanIndex];
1128 Вызывает check(!SpanToInsert.IsLinked())
1131 Записывает в SpanToInsert.PrevSpanIndex значение SpanAtPos.PrevSpanIndex
1132 Если (SpanAtPos.PrevSpanIndex != InvalidIndex)
1134   Записывает в PageSpans[SpanAtPos.PrevSpanIndex].NextSpanIndex значение InsertSpanIndex
1138 Записывает в SpanAtPos.PrevSpanIndex значение InsertSpanIndex
1139 Записывает в SpanToInsert.NextSpanIndex значение InsertPosition
```

<a id="sym-1518550"></a>

## FRHITransientPageSpanAllocator::Unlink

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1142 · function

```
void FRHITransientPageSpanAllocator::Unlink(uint32 SpanIndex)
```

AST · строки 1142–1156

```
1144 Объявляет — FPageSpan& Span = PageSpans[SpanIndex];
1145 Вызывает check(SpanIndex != FreeSpanListHeadIndex)
1146 Если (Span.PrevSpanIndex != InvalidIndex)
1148   Записывает в PageSpans[Span.PrevSpanIndex].NextSpanIndex значение Span.NextSpanIndex
1150 Если (Span.NextSpanIndex != InvalidIndex)
1152   Записывает в PageSpans[Span.NextSpanIndex].PrevSpanIndex значение Span.PrevSpanIndex
1154 Записывает в Span.PrevSpanIndex значение InvalidIndex
1155 Записывает в Span.NextSpanIndex значение InvalidIndex
```

<a id="sym-1518551"></a>

## FRHITransientPageSpanAllocator::GetAllocationPageCount

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1158 · function

```
uint32 FRHITransientPageSpanAllocator::GetAllocationPageCount(uint32 SpanIndex) const
```

AST · строки 1158–1172

```
1160 Вызывает check(SpanIndex != InvalidIndex && SpanIndex < MaxSpanCount)
1161 Вызывает check(PageSpans[SpanIndex].bAllocated)
1163 Объявляет — uint32 Count = 0;
1164 Тело цикла — do
1166   Обновляет Count операцией += с PageSpans[SpanIndex].Count
1167   Записывает в SpanIndex значение PageSpans[SpanIndex].NextSpanIndex
1164 Условие продолжения — (SpanIndex != InvalidIndex)
1171 Возвращает Count
```

<a id="sym-1518552"></a>

## FRHITransientPageSpanAllocator::Validate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1174 · function

```
void FRHITransientPageSpanAllocator::Validate()
```

AST · строки 1174–1198

```
1176 Ветка препроцессора — #if UE_BUILD_DEBUG
1178   Цикл — for (uint32 Index = 0; Index < MaxPageCount; Index++)
1180     Вызывает check(PageToSpanStart[Index] == InvalidIndex || PageSpans[PageToSpanStart[Index]].Offset == Index)
1181     Вызывает check(PageToSpanEnd[Index] == InvalidIndex || PageSpans[PageToSpanEnd[Index]].Offset + PageSpans[PageToSpanEnd[Index]].Count == Index)
1185   Объявляет — uint32 FreeCount = 0;
1186   Объявляет — uint32 PrevIndex = FreeSpanListHeadIndex;
1187   Цикл — for (uint32 Index = GetFirstSpanIndex(); PageSpans.IsValidIndex(Index); Index = PageSpans[Index].NextSpanIndex)
1189     Объявляет — FPageSpan& Span = PageSpans[Index];
1190     Вызывает check(Span.PrevSpanIndex == PrevIndex)
1191     Вызывает check(Index == FreeSpanListHeadIndex || Index == FreeSpanListTailIndex || Span.Count != 0)
1192     Записывает в PrevIndex значение Index
1193     Обновляет FreeCount операцией += с Span.Count
1195   Вызывает check(FreeCount <= MaxPageCount)
1196   Вызывает check(FreeCount == FreePageCount)
```

<a id="sym-1518553"></a>

## FRHITransientPagePool::Allocate

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1202 · function

```
void FRHITransientPagePool::Allocate(FAllocationContext & Context)
```

AST · строки 1202–1255

```
1204 Объявляет — uint32 SpanIndex = 0;
1205 Объявляет — uint32 PagesAllocated = 0;
1207 Объявляет — uint32 PagesRemaining = Context.MaxAllocationPage > 0 ? FMath::Min(Context.PagesRemaining, Context.MaxAllocationPage) : Context.PagesRemaining;
1208 Если (Allocator.Allocate(&Context.Resource, Context.Fences, PagesRemaining, PagesAllocated, SpanIndex))
1210   Объявляет — const uint64 DestinationGpuVirtualAddress = Context.GpuVirtualAddress + Context.PagesAllocated * Initializer.PageSize;
1211   Объявляет — const uint32 PageSpanOffsetMin = PageSpans.Num();
1213   Вызывает Allocator.GetSpanArray(SpanIndex, PageSpans)
1215   Объявляет — const uint32 PageSpanOffsetMax = PageSpans.Num();
1216   Объявляет — const uint32 PageSpanCount = PageSpanOffsetMax - PageSpanOffsetMin;
1218   Объявляет — const int32 AllocationIndex = Context.Allocations.Num();
1219   Объявляет — const uint64 AllocationHash = CityHash64WithSeed((const char*)&PageSpans[PageSpanOffsetMin], PageSpanCount * sizeof(FRHITransientPageSpan), DestinationGpuVirtualAddress);
1221   Объявляет — FRHITransientPagePoolAllocation Allocation;
1222   Записывает в Allocation.Pool значение this
1223   Записывает в Allocation.Hash значение AllocationHash
1224   Записывает в Allocation.SpanOffsetMin значение Context.Spans.Num()
1225   Записывает в Allocation.SpanOffsetMax значение Context.Spans.Num() + PageSpanCount
1226   Записывает в Allocation.SpanIndex значение SpanIndex
1227   Вызывает Context.Allocations.Emplace(Allocation)
1228   Вызывает Context.Spans.Append(&PageSpans[PageSpanOffsetMin], PageSpanCount)
1230   Объявляет — bool bMapPages = true;
1232   Если (AllocationIndex < Context.AllocationsBefore.Num())
1234     Объявляет — const FRHITransientPagePoolAllocation& AllocationBefore = Context.AllocationsBefore[AllocationIndex];
1236     Если (AllocationBefore.Hash == AllocationHash && AllocationBefore.Pool == this)
1238       Операция — Context.AllocationMatchingCount++
1239       Записывает в bMapPages значение false
1243   Если (bMapPages)
1245     Вызывает PageMapRequests.Emplace(DestinationGpuVirtualAddress, GpuVirtualAddress, Initializer.PageCount, PageSpanOffsetMin, PageSpanCount)
1246     Обновляет Context.PagesMapped операцией += с PagesAllocated
1249   Вызывает check(Context.PagesRemaining >= PagesAllocated)
1250   Обновляет Context.PagesRemaining операцией -= с PagesAllocated
1251   Обновляет Context.PagesAllocated операцией += с PagesAllocated
1252   Обновляет Context.PageSpansAllocated операцией += с PageSpanCount
1253   Операция — Context.AllocationCount++
```

<a id="sym-1518554"></a>

## FRHITransientPagePool::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1257 · function

```
void FRHITransientPagePool::Flush(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1257–1271

```
1259 Если (!PageMapRequests.IsEmpty())
1261   Записывает в PageMapRequestCountMax значение FMath::Max<uint32>(PageMapRequests.Num(), PageMapRequestCountMax)
1262   Записывает в PageSpanCountMax значение FMath::Max<uint32>(PageSpans.Num(), PageSpanCountMax)
1264   Вызывает Flush(RHICmdList, MoveTemp(PageMapRequests), MoveTemp(PageSpans))
1266   Вызывает PageMapRequests.Reserve(PageMapRequestCountMax)
1267   Вызывает PageSpans.Reserve(PageSpanCountMax)
1270 Вызывает Allocator.Flush()
```

<a id="sym-1518555"></a>

## FRHITransientPagePoolCache::FInitializer::CreateDefault

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1275 · function

```
FRHITransientPagePoolCache::FInitializer FRHITransientPagePoolCache::FInitializer::CreateDefault()
```

Границы Ctags · строки 1275–1282

```
1277 Объявляет — FInitializer Initializer;
1278 Записывает в Initializer.BufferCacheSize значение GRHITransientAllocatorBufferCacheSize
1279 Записывает в Initializer.TextureCacheSize значение GRHITransientAllocatorTextureCacheSize
1280 Записывает в Initializer.GarbageCollectLatency значение GRHITransientAllocatorGarbageCollectLatency
1281 Возвращает Initializer
```

<a id="sym-1518556"></a>

## FRHITransientPagePoolCache::~FRHITransientPagePoolCache

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1284 · function

```
FRHITransientPagePoolCache::~FRHITransientPagePoolCache()
```

AST · строки 1284–1295

```
1286 Операция — delete FastPagePool
1287 Записывает в FastPagePool значение nullptr
1289 Перебор — for (FRHITransientPagePool* PagePool : LiveList)
1291   Операция — delete PagePool
1293 Вызывает LiveList.Empty()
1294 Вызывает FreeList.Empty()
```

<a id="sym-1518557"></a>

## FRHITransientPagePoolCache::Acquire

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1297 · function

```
FRHITransientPagePool * FRHITransientPagePoolCache::Acquire()
```

AST · строки 1297–1327

```
1299 Объявляет — FScopeLock Lock(&CriticalSection);
1301 Если (!FreeList.IsEmpty())
1303   Возвращает FreeList.Pop()
1306 Вызывает LLM_SCOPE_BYTAG(RHITransientResources)
1308 Объявляет — FRHITransientPagePool::FInitializer PagePoolInitializer;
1309 Записывает в PagePoolInitializer.PageSize значение Initializer.PageSize
1311 Если (LiveList.IsEmpty() && Initializer.PoolSizeFirst > Initializer.PoolSize)
1313   Записывает в PagePoolInitializer.PageCount значение Initializer.PoolSizeFirst / Initializer.PageSize
1315 Иначе
1317   Записывает в PagePoolInitializer.PageCount значение Initializer.PoolSize / Initializer.PageSize
1320 Объявляет — FRHITransientPagePool* PagePool = CreatePagePool(PagePoolInitializer);
1321 Вызывает check(PagePool)
1323 Обновляет TotalMemoryCapacity операцией += с PagePool->GetCapacity()
1324 Вызывает LiveList.Emplace(PagePool)
1326 Возвращает PagePool
```

<a id="sym-1518558"></a>

## FRHITransientPagePoolCache::GetFastPagePool

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1329 · function

```
FRHITransientPagePool * FRHITransientPagePoolCache::GetFastPagePool()
```

AST · строки 1329–1344

```
1331 Если (!FastPagePool)
1333   Вызывает LLM_SCOPE_BYTAG(RHITransientResources)
1334   Записывает в FastPagePool значение CreateFastPagePool()
1336   Если (FastPagePool)
1338     Обновляет TotalMemoryCapacity операцией += с FastPagePool->GetCapacity()
1339     Возвращает FastPagePool
1343 Возвращает nullptr
```

<a id="sym-1518559"></a>

## FRHITransientPagePoolCache::Forfeit

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1346 · function

```
void FRHITransientPagePoolCache::Forfeit(TConstArrayView<FRHITransientPagePool * > InForfeitedPagePools)
```

AST · строки 1346–1358

```
1348 Объявляет — FScopeLock Lock(&CriticalSection);
1351 Цикл — for (int32 Index = InForfeitedPagePools.Num() - 1; Index >= 0; --Index)
1353   Объявляет — FRHITransientPagePool* PagePool = InForfeitedPagePools[Index];
1354   Вызывает check(PagePool->IsEmpty())
1355   Записывает в PagePool->LastUsedGarbageCollectCycle значение GarbageCollectCycle
1356   Вызывает FreeList.Add(PagePool)
```

<a id="sym-1518560"></a>

## FRHITransientPagePoolCache::GarbageCollect

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1360 · function

```
void FRHITransientPagePoolCache::GarbageCollect()
```

AST · строки 1360–1397

```
1362 Вызывает SCOPED_NAMED_EVENT_TEXT("TransientPagePoolCache::GarbageCollect", FColor::Magenta)
1363 Объявляет — TArray<FRHITransientPagePool*, TInlineAllocator<16>> PoolsToDelete;
1366 Объявляет — FScopeLock Lock(&CriticalSection);
1368 Цикл — for (int32 PagePoolIndex = 0; PagePoolIndex < FreeList.Num(); ++PagePoolIndex)
1370   Объявляет — FRHITransientPagePool* PagePool = FreeList[PagePoolIndex];
1372   Если (PagePool->GetLastUsedGarbageCollectCycle() + Initializer.GarbageCollectLatency <= GarbageCollectCycle)
1374     Обновляет TotalMemoryCapacity операцией -= с PagePool->GetCapacity()
1375     Вызывает FreeList.RemoveAt(PagePoolIndex)
1376     Вызывает LiveList.Remove(PagePool)
1377     Операция — PagePoolIndex--
1379     Вызывает PoolsToDelete.Emplace(PagePool)
1382     Выходит из ближайшего цикла или switch — break;
1386 Вызывает TRACE_COUNTER_SET(TransientMemoryRangeCount, LiveList.Num())
1389 Вызывает Stats.Submit(TotalMemoryCapacity)
1391 Операция — GarbageCollectCycle++
1393 Перебор — for (FRHITransientPagePool* PagePool : PoolsToDelete)
1395   Операция — delete PagePool
```

<a id="sym-1518561"></a>

## FRHITransientResourcePageAllocator::CreateTexture

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1401 · function

```
FRHITransientTexture * FRHITransientResourcePageAllocator::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 1401–1421

```
1406 Объявляет — FRHITransientTexture* Texture = Textures.Acquire(ComputeHash(CreateInfo), [&](uint64 Hash) { Stats.Textures.CreateCount++; return CreateTextureInternal(CreateInfo, DebugName, Hash); });
1412 Объявляет — const bool bFastPool = EnumHasAnyFlags(CreateInfo.Flags, ETextureCreateFlags::FastVRAM) || EnumHasAnyFlags(CreateInfo.Flags, ETextureCreateFlags::FastVRAMPartialAlloc);
1413 Объявляет — const float FastPoolPercentageRequested = bFastPool ? CreateInfo.FastVRAMPercentage / 255.f : 0.f;
1415 Вызывает check(Texture)
1416 Вызывает Texture->Acquire(DebugName, Fences.GetSinglePipeline(), Fences.GetPipelines(), CurrentCycle)
1417 Вызывает AllocateMemoryInternal(Texture, DebugName, Fences, bFastPool, FastPoolPercentageRequested)
1418 Вызывает Stats.AllocateTexture(Texture->GetSize())
1419 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Emplace(Texture))
1420 Возвращает Texture
```

<a id="sym-1518562"></a>

## FRHITransientResourcePageAllocator::CreateTexture::__anon762155db0602

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1407 · function

```
FRHITransientResourcePageAllocator::CreateTexture::__anon762155db0602(uint64 Hash)
```

Лямбда AST · строки 1407–1410

```
1406 Захват лямбды — [&]
1408 Операция — Stats.Textures.CreateCount++
1409 Возвращает CreateTextureInternal(CreateInfo, DebugName, Hash)
```

<a id="sym-1518563"></a>

## FRHITransientResourcePageAllocator::CreateBuffer

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1423 · function

```
FRHITransientBuffer * FRHITransientResourcePageAllocator::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 1423–1440

```
1428 Объявляет — FRHITransientBuffer* Buffer = Buffers.Acquire(ComputeHash(CreateInfo), [&](uint64 Hash) { Stats.Buffers.CreateCount++; return CreateBufferInternal(CreateInfo, DebugName, Hash); });
1434 Вызывает check(Buffer)
1435 Вызывает Buffer->Acquire(DebugName, Fences.GetSinglePipeline(), Fences.GetPipelines(), CurrentCycle)
1436 Вызывает AllocateMemoryInternal(Buffer, DebugName, Fences, EnumHasAnyFlags(CreateInfo.Usage, EBufferUsageFlags::FastVRAM), false)
1437 Вызывает Stats.AllocateBuffer(Buffer->GetSize())
1438 Вызывает IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(ActiveResources.Emplace(Buffer))
1439 Возвращает Buffer
```

<a id="sym-1518564"></a>

## FRHITransientResourcePageAllocator::CreateBuffer::__anon762155db0702

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1429 · function

```
FRHITransientResourcePageAllocator::CreateBuffer::__anon762155db0702(uint64 Hash)
```

Лямбда AST · строки 1429–1432

```
1428 Захват лямбды — [&]
1430 Операция — Stats.Buffers.CreateCount++
1431 Возвращает CreateBufferInternal(CreateInfo, DebugName, Hash)
```

<a id="sym-1518565"></a>

## FRHITransientResourcePageAllocator::AllocateMemoryInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1442 · function

```
void FRHITransientResourcePageAllocator::AllocateMemoryInternal(FRHITransientResource * Resource,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,bool bFastPoolRequested,float FastPoolPercentageRequested)
```

AST · строки 1442–1477

```
1444 Объявляет — FRHITransientPagePool::FAllocationContext AllocationContext(*Resource, Fences, PageSize);
1446 Если (bFastPoolRequested && FastPagePool)
1449   Записывает в AllocationContext.MaxAllocationPage значение FastPoolPercentageRequested > 0 ? FMath::CeilToInt(AllocationContext.PagesRemaining * FastPoolPercentageRequested) : AllocationContext.MaxAllocationPage
1450   Вызывает FastPagePool->Allocate(AllocationContext)
1451   Записывает в AllocationContext.MaxAllocationPage значение 0
1454 Если (!AllocationContext.IsComplete())
1456   Перебор — for (FRHITransientPagePool* PagePool : PagePools)
1458     Вызывает PagePool->Allocate(AllocationContext)
1460     Если (AllocationContext.IsComplete())
1462       Выходит из ближайшего цикла или switch — break;
1467 Цикл с условием — while (!AllocationContext.IsComplete())
1469   Объявляет — FRHITransientPagePool* PagePool = PagePoolCache.Acquire();
1470   Вызывает PagePool->Allocate(AllocationContext)
1471   Вызывает PagePools.Emplace(PagePool)
1474 Обновляет PageMapCount операцией += с AllocationContext.PagesMapped
1475 Обновляет PageAllocateCount операцией += с AllocationContext.PagesAllocated
1476 Обновляет PageSpanCount операцией += с AllocationContext.PageSpansAllocated
```

<a id="sym-1518566"></a>

## FRHITransientResourcePageAllocator::DeallocateMemoryInternal

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1479 · function

```
void FRHITransientResourcePageAllocator::DeallocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

AST · строки 1479–1487

```
1481 Вызывает Resource->Discard(Fences)
1483 Перебор — for (const FRHITransientPagePoolAllocation& Allocation : Resource->GetPageAllocation().PoolAllocations)
1485   Вызывает Allocation.Pool->Deallocate(Resource, Fences, Allocation.SpanIndex)
```

<a id="sym-1518567"></a>

## FRHITransientResourcePageAllocator::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1489 · function

```
void FRHITransientResourcePageAllocator::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

AST · строки 1489–1493

```
1491 Вызывает DeallocateMemoryInternal(Texture, Fences)
1492 Вызывает Stats.DeallocateTexture(Texture->GetSize())
```

<a id="sym-1518568"></a>

## FRHITransientResourcePageAllocator::DeallocateMemory

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1495 · function

```
void FRHITransientResourcePageAllocator::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

AST · строки 1495–1499

```
1497 Вызывает DeallocateMemoryInternal(Buffer, Fences)
1498 Вызывает Stats.DeallocateBuffer(Buffer->GetSize())
```

<a id="sym-1518569"></a>

## FRHITransientResourcePageAllocator::Flush

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1501 · function

```
void FRHITransientResourcePageAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutAllocationStats)
```

AST · строки 1501–1626

```
1503 Если (OutAllocationStats)
1505   Объявляет — TMap<FRHITransientPagePool*, int32> PagePoolToMemoryRangeIndex;
1506   Вызывает PagePoolToMemoryRangeIndex.Reserve(PagePools.Num() + !!FastPagePool)
1508   Объявляет — const auto AddMemoryRange = [&](FRHITransientPagePool* PagePool, FRHITransientAllocationStats::EMemoryRangeFlags Flags) { PagePoolToMemoryRangeIndex.Emplace(PagePool, OutAllocationStats->MemoryRanges.Num()); FRHITransientAllocationStats::FMemoryRange MemoryRange; MemoryRange.Capacity = PagePool->GetCapacity(); MemoryRange.CommitSize = PagePool->GetCapacity(); MemoryRange.Flags = Flags; OutAllocationStats->MemoryRanges.Emplace(MemoryRange); };
1519   Если (FastPagePool)
1521     Вызывает AddMemoryRange(FastPagePool, FRHITransientAllocationStats::EMemoryRangeFlags::FastVRAM)
1524   Перебор — for (FRHITransientPagePool* PagePool : PagePools)
1526     Вызывает AddMemoryRange(PagePool, FRHITransientAllocationStats::EMemoryRangeFlags::None)
1529   Перебор — for (const FRHITransientTexture* Texture : Textures.GetAllocated())
1531     Объявляет — FRHITransientAllocationStats::FAllocationArray& Allocations = OutAllocationStats->Resources.Emplace(Texture);
1533     Вызывает EnumeratePageSpans(Texture, [&](FRHITransientPagePool* PagePool, FRHITransientPageSpan PageSpan) { FRHITransientAllocationStats::FAllocation Allocation; Allocation.OffsetMin = PageSize * PageSpan.Offset; Allocation.OffsetMax = PageSize * (PageSpan.Offset + PageSpan.Count); Allocation.MemoryRangeIndex = PagePoolToMemoryRangeIndex[PagePool]; Allocations.Emplace(Allocation); })
1543   Перебор — for (const FRHITransientBuffer* Buffer : Buffers.GetAllocated())
1545     Объявляет — FRHITransientAllocationStats::FAllocationArray& Allocations = OutAllocationStats->Resources.Emplace(Buffer);
1547     Вызывает EnumeratePageSpans(Buffer, [&](FRHITransientPagePool* PagePool, FRHITransientPageSpan PageSpan) { FRHITransientAllocationStats::FAllocation Allocation; Allocation.OffsetMin = PageSize * PageSpan.Offset; Allocation.OffsetMax = PageSize * (PageSpan.Offset + PageSpan.Count); Allocation.MemoryRangeIndex = PagePoolToMemoryRangeIndex[PagePool]; Allocations.Emplace(Allocation); })
1559 Вызывает TRACE_COUNTER_SET(TransientPageMapCount, PageMapCount)
1560 Вызывает TRACE_COUNTER_SET(TransientPageAllocateCount, PageAllocateCount)
1561 Вызывает TRACE_COUNTER_SET(TransientPageSpanCount, PageSpanCount)
1562 Записывает в PageMapCount значение 0
1563 Записывает в PageAllocateCount значение 0
1564 Записывает в PageSpanCount значение 0
1568 Вызывает TRACE_COUNTER_SET(TransientTextureCount, Textures.GetAllocatedCount())
1569 Вызывает TRACE_COUNTER_SET(TransientTextureCacheHitPercentage, Textures.GetHitPercentage())
1571 Вызывает Textures.Forfeit(GFrameCounterRenderThread, [this](FRHITransientTexture* Texture) { ReleaseTextureInternal(Texture); })
1573 Вызывает TRACE_COUNTER_SET(TransientTextureCacheSize, Textures.GetSize())
1577 Вызывает TRACE_COUNTER_SET(TransientBufferCount, Buffers.GetAllocatedCount())
1578 Вызывает TRACE_COUNTER_SET(TransientBufferCacheHitPercentage, Buffers.GetHitPercentage())
1580 Вызывает Buffers.Forfeit(GFrameCounterRenderThread, [this](FRHITransientBuffer* Buffer) { ReleaseBufferInternal(Buffer); })
1582 Вызывает TRACE_COUNTER_SET(TransientBufferCacheSize, Buffers.GetSize())
1585 Если (FastPagePool)
1587   Вызывает FastPagePool->Flush(RHICmdList)
1590 Перебор — for (FRHITransientPagePool* PagePool : PagePools)
1592   Вызывает PagePool->Flush(RHICmdList)
1595 Если (Stats.HasDeallocations())
1597   Объявляет — TArray<FRHITransientPagePool*, FConcurrentLinearArrayAllocator> EmptyPagePools;
1598   Объявляет — TArray<FRHITransientPagePool*, FConcurrentLinearArrayAllocator> ActivePagePools;
1599   Вызывает EmptyPagePools.Reserve(PagePools.Num())
1600   Вызывает ActivePagePools.Reserve(PagePools.Num())
1602   Перебор — for (FRHITransientPagePool* PagePool : PagePools)
1604     Если (PagePool->IsEmpty())
1606       Вызывает EmptyPagePools.Emplace(PagePool)
1608     Иначе
1610       Вызывает ActivePagePools.Emplace(PagePool)
1614   Вызывает PagePoolCache.Forfeit(EmptyPagePools)
1615   Записывает в PagePools значение ActivePagePools
1618 Вызывает RHICmdList.EnqueueLambda([&PagePoolCache = PagePoolCache, Stats = Stats](FRHICommandListBase&) { PagePoolCache.Stats.Accumulate(Stats); })
1623 Вызывает Stats.Reset()
1625 Операция — CurrentCycle++
```

<a id="sym-1518570"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0802

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1509 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0802(FRHITransientPagePool* PagePool, FRHITransientAllocationStats::EMemoryRangeFlags Flags)
```

Лямбда AST · строки 1509–1517

```
1508 Захват лямбды — [&]
1510 Вызывает PagePoolToMemoryRangeIndex.Emplace(PagePool, OutAllocationStats->MemoryRanges.Num())
1512 Объявляет — FRHITransientAllocationStats::FMemoryRange MemoryRange;
1513 Записывает в MemoryRange.Capacity значение PagePool->GetCapacity()
1514 Записывает в MemoryRange.CommitSize значение PagePool->GetCapacity()
1515 Записывает в MemoryRange.Flags значение Flags
1516 Вызывает OutAllocationStats->MemoryRanges.Emplace(MemoryRange)
```

<a id="sym-1518571"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0902

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1534 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0902(FRHITransientPagePool* PagePool, FRHITransientPageSpan PageSpan)
```

Лямбда AST · строки 1534–1540

```
1533 Захват лямбды — [&]
1535 Объявляет — FRHITransientAllocationStats::FAllocation Allocation;
1536 Записывает в Allocation.OffsetMin значение PageSize * PageSpan.Offset
1537 Записывает в Allocation.OffsetMax значение PageSize * (PageSpan.Offset + PageSpan.Count)
1538 Записывает в Allocation.MemoryRangeIndex значение PagePoolToMemoryRangeIndex[PagePool]
1539 Вызывает Allocations.Emplace(Allocation)
```

<a id="sym-1518572"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0a02

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1548 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0a02(FRHITransientPagePool* PagePool, FRHITransientPageSpan PageSpan)
```

Лямбда AST · строки 1548–1554

```
1547 Захват лямбды — [&]
1549 Объявляет — FRHITransientAllocationStats::FAllocation Allocation;
1550 Записывает в Allocation.OffsetMin значение PageSize * PageSpan.Offset
1551 Записывает в Allocation.OffsetMax значение PageSize * (PageSpan.Offset + PageSpan.Count)
1552 Записывает в Allocation.MemoryRangeIndex значение PagePoolToMemoryRangeIndex[PagePool]
1553 Вызывает Allocations.Emplace(Allocation)
```

<a id="sym-1518573"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0b02

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1571 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0b02(FRHITransientTexture* Texture)
```

Лямбда AST · строки 1571–1571

```
1571 Захват лямбды — [this]
1571 Вызывает ReleaseTextureInternal(Texture)
```

<a id="sym-1518574"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0c02

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1580 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0c02(FRHITransientBuffer* Buffer)
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — [this]
1580 Вызывает ReleaseBufferInternal(Buffer)
```

<a id="sym-1518575"></a>

## FRHITransientResourcePageAllocator::Flush::__anon762155db0d02

Source/Runtime/RHICore/Private/RHICoreTransientResourceAllocator.cpp, строка 1619 · function

```
FRHITransientResourcePageAllocator::Flush::__anon762155db0d02(FRHICommandListBase&)
```

Лямбда AST · строки 1619–1621

```
1618 Захват лямбды — [&PagePoolCache = PagePoolCache, Stats = Stats]
1620 Вызывает PagePoolCache.Stats.Accumulate(Stats)
```

<a id="sym-1518576"></a>

## FRHIDescriptorAllocator::FRHIDescriptorAllocator

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 28 · function

```
FRHIDescriptorAllocator::FRHIDescriptorAllocator()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1518577"></a>

## FRHIDescriptorAllocator::FRHIDescriptorAllocator

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 32 · function

```
FRHIDescriptorAllocator::FRHIDescriptorAllocator(uint32 InNumDescriptors,TConstArrayView<TStatId> InStats)
```

Передаёт управление Init с аргументами InNumDescriptors, InStats. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Init(InNumDescriptors, InStats)
```

<a id="sym-1518578"></a>

## FRHIDescriptorAllocator::~FRHIDescriptorAllocator

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 37 · function

```
FRHIDescriptorAllocator::~FRHIDescriptorAllocator()
```

AST · строки 37–62

```
39 Ветка препроцессора — #if DO_CHECK
40   Если (GRHITrackOutstandingDescriptorAllocations && !DebugOutstandingAllocations.IsEmpty())
42     Вызывает UE_LOGF(LogRHICore, Error, "FRHIDescriptorAllocator destroyed with %d outstanding allocations. Possible descriptor leak.", DebugOutstandingAllocations.Num())
45     Перебор — for (const TPair<uint32, FDebugDescriptorAllocation>& Pair : DebugOutstandingAllocations)
47       Вызывает UE_LOGF(LogRHICore, Error, "  Leaked allocation: Offset=%u, Count=%u", Pair.Key, Pair.Value.Count)
48       Перебор — for (uint64 Address : Pair.Value.Callstack)
50         Объявляет — FProgramCounterSymbolInfo SymbolInfo;
51         Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(Address, SymbolInfo)
52         Объявляет — ANSICHAR HumanReadableString[1024] = {};
53         Вызывает FPlatformStackWalk::SymbolInfoToHumanReadableString(SymbolInfo, HumanReadableString, UE_ARRAY_COUNT(HumanReadableString))
54         Вызывает UE_LOGF(LogRHICore, Error, "    %s", HumanReadableString)
58     Вызывает checkf(false, TEXT("FRHIDescriptorAllocator destroyed with %d outstanding allocations. See log above for details."), DebugOutstandingAllocations.Num())
```

<a id="sym-1518579"></a>

## FRHIDescriptorAllocator::Init

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 64 · function

```
void FRHIDescriptorAllocator::Init(uint32 InNumDescriptors,TConstArrayView<TStatId> InStats)
```

AST · строки 64–72

```
66 Записывает в Capacity значение InNumDescriptors
67 Вызывает Ranges.Emplace(0, InNumDescriptors - 1)
69 Ветка препроцессора — #if STATS
70   Записывает в Stats значение InStats
```

<a id="sym-1518580"></a>

## FRHIDescriptorAllocator::Shutdown

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 74 · function

```
void FRHIDescriptorAllocator::Shutdown()
```

AST · строки 74–78

```
76 Вызывает Ranges.Empty()
77 Записывает в Capacity значение 0
```

<a id="sym-1518581"></a>

## FRHIDescriptorAllocator::ResizeGrowAndAllocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 80 · function

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::ResizeGrowAndAllocate(uint32 NewCapacity,uint32 NumAllocations)
```

AST · строки 80–110

```
82 Вызывает check(Capacity < NewCapacity)
84 Объявляет — FScopeLock Lock(&CriticalSection);
86 Объявляет — bool bAddEndRange = true;
87 Если (Ranges.Num() > 0)
90   Объявляет — FRHIDescriptorAllocatorRange& LastRange = Ranges[Ranges.Num() - 1];
91   Объявляет — const uint32 VeryLastIndex = GetCapacity() - 1;
92   Если (LastRange.Last == VeryLastIndex)
94     Записывает в LastRange.Last значение NewCapacity - 1
95     Записывает в bAddEndRange значение false
100 Если (bAddEndRange)
102   Вызывает Ranges.Emplace(Capacity, NewCapacity - 1)
105 Записывает в Capacity значение NewCapacity
107 Объявляет — TOptional<FRHIDescriptorAllocation> Allocation = Allocate(NumAllocations);
108 Вызывает verify(Allocation)
109 Возвращает Allocation
```

<a id="sym-1518582"></a>

## FRHIDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 112 · function

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

AST · строки 112–116

```
114 Объявляет — FScopeLock Lock(&CriticalSection);
115 Возвращает AllocateInternal(NumDescriptors)
```

<a id="sym-1518583"></a>

## FRHIDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 118 · function

```
FRHIDescriptorHandle FRHIDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

AST · строки 118–125

```
120 Если (TOptional<FRHIDescriptorAllocation> Allocation = Allocate(1))
122   Возвращает FRHIDescriptorHandle(InType, Allocation->StartIndex)
124 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1518584"></a>

## FRHIDescriptorAllocator::AllocateInternal

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 127 · function

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::AllocateInternal(uint32 NumDescriptors)
```

AST · строки 127–172

```
129 Если (const uint32 NumRanges = Ranges.Num(); NumRanges > 0)
131   Объявляет — uint32 Index = 0;
132   Тело цикла — do
134     Объявляет — FRHIDescriptorAllocatorRange& CurrentRange = Ranges[Index];
135     Объявляет — const uint32 Size = 1 + CurrentRange.Last - CurrentRange.First;
136     Если (NumDescriptors <= Size)
138       Объявляет — uint32 First = CurrentRange.First;
139       Если (NumDescriptors == Size && Index + 1 < NumRanges)
142         Вызывает Ranges.RemoveAt(Index)
144       Иначе
146         Обновляет CurrentRange.First операцией += с NumDescriptors
149       Вызывает RecordAlloc(NumDescriptors)
151       Ветка препроцессора — #if DO_CHECK
152         Если (GRHITrackOutstandingDescriptorAllocations)
154           Объявляет — FDebugDescriptorAllocation& DebugAlloc = DebugOutstandingAllocations.Add(First);
155           Записывает в DebugAlloc.Count значение NumDescriptors
156           Если (GRHITrackDescriptorCallstacks)
158             Вызывает DebugAlloc.Callstack.SetNumUninitialized(16)
159             Объявляет — uint32 Depth = FPlatformStackWalk::CaptureStackBackTrace(reinterpret_cast<uint64*>(DebugAlloc.Callstack.GetData()), 16);
160             Вызывает DebugAlloc.Callstack.SetNum(Depth)
165       Возвращает FRHIDescriptorAllocation(First, NumDescriptors)
167     Операция — ++Index
132   Условие продолжения — (Index < NumRanges)
171 Возвращает TOptional<FRHIDescriptorAllocation>()
```

<a id="sym-1518585"></a>

## FRHIDescriptorAllocator::FreeInternal

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 174 · function

```
void FRHIDescriptorAllocator::FreeInternal(FRHIDescriptorAllocation Allocation)
```

AST · строки 174–302

```
176 Объявляет — const uint32 Offset = Allocation.StartIndex;
177 Объявляет — const uint32 NumDescriptors = Allocation.Count;
179 Если (Offset == UINT_MAX || NumDescriptors == 0)
181   Завершает вызов без значения
184 Ветка препроцессора — #if DO_CHECK
185   Если (GRHITrackOutstandingDescriptorAllocations)
187     Объявляет — FDebugDescriptorAllocation RemovedAlloc;
188     Если (!DebugOutstandingAllocations.RemoveAndCopyValue(Offset, RemovedAlloc))
190       Вызывает UE_LOGF(LogRHICore, Fatal, "FRHIDescriptorAllocator::Free - Allocation at offset %u (count %u) was not found in outstanding allocations. Possible double-free.", Offset, NumDescriptors)
193     Иначе
193       Если (RemovedAlloc.Count != NumDescriptors)
195         Вызывает UE_LOGF(LogRHICore, Error, "FRHIDescriptorAllocator::Free - Allocation at offset %u has mismatched count: freeing %u but allocated %u. Original allocation callstack:", Offset, NumDescriptors, RemovedAlloc.Count)
197         Перебор — for (uint64 Address : RemovedAlloc.Callstack)
199           Объявляет — FProgramCounterSymbolInfo SymbolInfo;
200           Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(Address, SymbolInfo)
201           Объявляет — ANSICHAR HumanReadableString[1024] = {};
202           Вызывает FPlatformStackWalk::SymbolInfoToHumanReadableString(SymbolInfo, HumanReadableString, UE_ARRAY_COUNT(HumanReadableString))
203           Вызывает UE_LOGF(LogRHICore, Error, "    %s", HumanReadableString)
205         Вызывает UE_LOGF(LogRHICore, Fatal, "FRHIDescriptorAllocator::Free - Mismatched allocation count.")
210 Объявляет — const uint32 End = Offset + NumDescriptors;
212 Объявляет — uint32 Index0 = 0;
213 Объявляет — uint32 Index1 = Ranges.Num() - 1;
214 Цикл — for (;;)
216   Объявляет — const uint32 Index = (Index0 + Index1) / 2;
217   Если (Offset < Ranges[Index].First)
220     Если (End >= Ranges[Index].First)
222       Вызывает check(End == Ranges[Index].First)
224       Если (Index > Index0 && Offset - 1 == Ranges[Index - 1].Last)
227         Записывает в Ranges[Index - 1].Last значение Ranges[Index].Last
228         Вызывает Ranges.RemoveAt(Index)
230       Иначе
233         Записывает в Ranges[Index].First значение Offset
236       Вызывает RecordFree(NumDescriptors)
237       Завершает вызов без значения
239     Иначе
242       Если (Index != Index0)
245         Записывает в Index1 значение Index - 1
247       Иначе
250         Вызывает Ranges.EmplaceAt(Index, Offset, End - 1)
252         Вызывает RecordFree(NumDescriptors)
253         Завершает вызов без значения
257   Иначе
257     Если (Offset > Ranges[Index].Last)
260       Если (Offset - 1 == Ranges[Index].Last)
263         Если (Index < Index1 && End == Ranges[Index + 1].First)
266           Записывает в Ranges[Index].Last значение Ranges[Index + 1].Last
267           Вызывает Ranges.RemoveAt(Index + 1)
269         Иначе
272           Обновляет Ranges[Index].Last операцией += с NumDescriptors
275         Вызывает RecordFree(NumDescriptors)
276         Завершает вызов без значения
278       Иначе
281         Если (Index != Index1)
284           Записывает в Index0 значение Index + 1
286         Иначе
289           Вызывает Ranges.EmplaceAt(Index + 1, Offset, End - 1)
291           Вызывает RecordFree(NumDescriptors)
292           Завершает вызов без значения
296     Иначе
299       Вызывает checkNoEntry()
```

<a id="sym-1518586"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 304 · function

```
void FRHIDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

AST · строки 304–308

```
306 Объявляет — FScopeLock Lock(&CriticalSection);
307 Вызывает FreeInternal(Allocation)
```

<a id="sym-1518587"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 310 · function

```
void FRHIDescriptorAllocator::Free(TConstArrayView<FRHIDescriptorHandle> InHandles)
```

AST · строки 310–325

```
312 Если (InHandles.Num() == 0)
314   Завершает вызов без значения
317 Объявляет — FScopeLock Lock(&CriticalSection);
318 Перебор — for (FRHIDescriptorHandle Handle : InHandles)
320   Если (Handle.IsValid())
322     Вызывает FreeInternal(FRHIDescriptorAllocation(Handle.GetIndex(), 1))
```

<a id="sym-1518588"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 327 · function

```
void FRHIDescriptorAllocator::Free(FRHIDescriptorHandle InHandle)
```

AST · строки 327–334

```
329 Если (InHandle.IsValid())
331   Объявляет — FScopeLock Lock(&CriticalSection);
332   Вызывает FreeInternal(FRHIDescriptorAllocation(InHandle.GetIndex(), 1))
```

<a id="sym-1518589"></a>

## FRHIDescriptorAllocator::GetAllocatedRange

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 336 · function

```
bool FRHIDescriptorAllocator::GetAllocatedRange(FRHIDescriptorAllocatorRange & OutRange)
```

AST · строки 336–371

```
338 Объявляет — const uint32 VeryFirstIndex = 0;
339 Объявляет — const uint32 VeryLastIndex = GetCapacity() - 1;
341 Записывает в OutRange.First значение VeryFirstIndex
342 Записывает в OutRange.Last значение VeryLastIndex
344 Объявляет — FScopeLock Lock(&CriticalSection);
345 Если (Ranges.Num() > 0)
347   Объявляет — const FRHIDescriptorAllocatorRange FirstRange = Ranges[0];
350   Если (FirstRange.First == VeryFirstIndex && FirstRange.Last == VeryLastIndex)
352     Возвращает false
356   Если (FirstRange.First == VeryFirstIndex)
358     Записывает в OutRange.First значение FMath::Min(FirstRange.Last + 1, VeryLastIndex)
361   Объявляет — const FRHIDescriptorAllocatorRange LastRange = Ranges[Ranges.Num() - 1];
364   Если (LastRange.Last == VeryLastIndex)
366     Записывает в OutRange.Last значение LastRange.First > 0 ? LastRange.First - 1 : 0
370 Возвращает true
```

<a id="sym-1518590"></a>

## FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 376 · function

```
FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator(ERHIDescriptorTypeMask InTypeMask,uint32 InDescriptorCount,TConstArrayView<TStatId> InStats)
```

AST · строки 376–380

```
377 Инициализирует — : FRHIDescriptorAllocator(InDescriptorCount, InStats) , TypeMask(InTypeMask)
379 Пустое тело функции.
```

<a id="sym-1518591"></a>

## FRHIHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 382 · function

```
FRHIDescriptorHandle FRHIHeapDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

Возвращает результат FRHIDescriptorAllocator::Allocate с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает FRHIDescriptorAllocator::Allocate(InType)
```

<a id="sym-1518592"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 387 · function

```
void FRHIHeapDescriptorAllocator::Free(TConstArrayView<FRHIDescriptorHandle> InHandles)
```

AST · строки 387–400

```
389 Если (InHandles.Num() > 0)
391   Ветка препроцессора — #if DO_GUARD_SLOW
392     Перебор — for (const FRHIDescriptorHandle& Handle : InHandles)
394       Вызывает checkSlow(HandlesAllocation(Handle.GetType()))
398   Вызывает FRHIDescriptorAllocator::Free(InHandles)
```

<a id="sym-1518593"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 402 · function

```
void FRHIHeapDescriptorAllocator::Free(FRHIDescriptorHandle InHandle)
```

AST · строки 402–409

```
404 Если (InHandle.IsValid())
406   Вызывает check(HandlesAllocation(InHandle.GetType()))
407   Вызывает FRHIDescriptorAllocator::Free(InHandle)
```

<a id="sym-1518594"></a>

## FRHIHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 411 · function

```
TOptional<FRHIDescriptorAllocation> FRHIHeapDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

Возвращает результат FRHIDescriptorAllocator::Allocate с аргументами NumDescriptors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает FRHIDescriptorAllocator::Allocate(NumDescriptors)
```

<a id="sym-1518595"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 416 · function

```
void FRHIHeapDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

Передаёт управление FRHIDescriptorAllocator::Free с аргументами Allocation. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает FRHIDescriptorAllocator::Free(Allocation)
```

<a id="sym-1518596"></a>

## FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 424 · function

```
FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator(ERHIDescriptorTypeMask InType,uint32 InDescriptorCount,uint32 InHeapOffset,TConstArrayView<TStatId> InStats)
```

AST · строки 424–428

```
425 Инициализирует — : FRHIHeapDescriptorAllocator(InType, InDescriptorCount, InStats) , HeapOffset(InHeapOffset)
427 Пустое тело функции.
```

<a id="sym-1518597"></a>

## FRHIOffsetHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 430 · function

```
FRHIDescriptorHandle FRHIOffsetHeapDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

AST · строки 430–438

```
432 Объявляет — const FRHIDescriptorHandle AlocatorHandle = FRHIHeapDescriptorAllocator::Allocate(InType);
433 Если (AlocatorHandle.IsValid())
435   Возвращает FRHIDescriptorHandle(AlocatorHandle.GetType(), AlocatorHandle.GetIndex() + HeapOffset)
437 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1518598"></a>

## FRHIOffsetHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 440 · function

```
void FRHIOffsetHeapDescriptorAllocator::Free(const FRHIDescriptorHandle InHandle)
```

AST · строки 440–447

```
442 Если (InHandle.IsValid())
444   Объявляет — const FRHIDescriptorHandle AdjustedHandle(InHandle.GetType(), InHandle.GetIndex() - HeapOffset);
445   Вызывает FRHIHeapDescriptorAllocator::Free(AdjustedHandle)
```

<a id="sym-1518599"></a>

## FRHIOffsetHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 449 · function

```
TOptional<FRHIDescriptorAllocation> FRHIOffsetHeapDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

AST · строки 449–457

```
451 Объявляет — TOptional<FRHIDescriptorAllocation> Allocation = FRHIHeapDescriptorAllocator::Allocate(NumDescriptors);
452 Если (Allocation)
454   Обновляет Allocation->StartIndex операцией += с HeapOffset
456 Возвращает Allocation
```

<a id="sym-1518600"></a>

## FRHIOffsetHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Private/RHIDescriptorAllocator.cpp, строка 459 · function

```
void FRHIOffsetHeapDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

AST · строки 459–463

```
461 Обновляет Allocation.StartIndex операцией -= с HeapOffset
462 Вызывает FRHIHeapDescriptorAllocator::Free(Allocation)
```

<a id="sym-1518601"></a>

## FRHIDiagnosticBuffer::GetShaderDiagnosticMessages

Source/Runtime/RHICore/Private/RHIDiagnosticBuffer.cpp, строка 6 · function

```
FString FRHIDiagnosticBuffer::GetShaderDiagnosticMessages(uint32 DeviceIndex,uint32 QueueIndex,const TCHAR * QueueName)
```

AST · строки 6–80

```
8 Объявляет — FString ShaderDiagnostics = FString::Printf(TEXT("\r\n\r\n\tDevice: %d, Queue %s:"), DeviceIndex, QueueName);
10 Если (!Data)
12   Обновляет ShaderDiagnostics операцией += с TEXT("\r\n\t\tDiagnostic buffer not allocated for this queue.")
13   Возвращает ShaderDiagnostics
16 Объявляет — bool bFound = false;
17 Объявляет — FString LanesString;
18 Цикл — for (int32 LaneIndex = 0; LaneIndex < UE_ARRAY_COUNT(Data->Lanes); ++LaneIndex)
20   Объявляет — FLane& Lane = Data->Lanes[LaneIndex];
22   Обновляет LanesString операцией += с FString::Printf(TEXT("\r\n\t\tLane %02d: "), LaneIndex)
24   Если (Lane.Counter)
26     Записывает в bFound значение true
28     Объявляет — const uint32 Line = Lane.Payload.AsUint[0];
29     Объявляет — const FString* File = UE::RHICore::GetDiagnosticMessage(Lane.Payload.AsUint[1]);
30     Объявляет — const FString* Message = UE::RHICore::GetDiagnosticMessage(Lane.Payload.AsUint[2]);
32     Если (File && Message)
34       Обновляет LanesString операцией += с FString::Printf(TEXT("Shader assertion failed - %s:%d - %s"), **File, Line, **Message)
36     Иначе
38       Обновляет LanesString операцией += с FString::Printf(TEXT("Shader assertion failed - ID: 0x%08X (%d)"), Lane.MessageID, Lane.MessageID)
41       Объявляет — const int32* Payload = Lane.Payload.AsInt;
42       Если (Payload[0] < 0 || Payload[1] < 0 || Payload[2] < 0 || Payload[3] < 0)
44         Обновляет LanesString операцией += с FString::Printf(TEXT("\r\n\t\t\tPayload [ int32]: %d %d %d %d"), Payload[0], Payload[1], Payload[2], Payload[3])
49       Объявляет — const uint32* Payload = Lane.Payload.AsUint;
50       Обновляет LanesString операцией += с FString::Printf(TEXT("\r\n\t\t\tPayload [uint32]: %u %u %u %u"), Payload[0], Payload[1], Payload[2], Payload[3])
54       Объявляет — const uint32* Payload = Lane.Payload.AsUint;
55       Обновляет LanesString операцией += с FString::Printf(TEXT("\r\n\t\t\tPayload [   hex]: 0x%08X 0x%08X 0x%08X 0x%08X"), Payload[0], Payload[1], Payload[2], Payload[3])
59       Объявляет — const float* Payload = Lane.Payload.AsFloat;
60       Обновляет LanesString операцией += с FString::Printf(TEXT("\r\n\t\t\tPayload [ float]: %f %f %f %f"), Payload[0], Payload[1], Payload[2], Payload[3])
64   Иначе
66     Обновляет LanesString операцией += с TEXT("OK")
70 Если (bFound)
72   Обновляет ShaderDiagnostics операцией += с LanesString
74 Иначе
76   Обновляет ShaderDiagnostics операцией += с TEXT("\r\n\t\tNo shader diagnostics found for this queue.")
79 Возвращает ShaderDiagnostics
```

<a id="sym-1518602"></a>

## FRHIPoolAllocationData::Reset

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 32 · function

```
void FRHIPoolAllocationData::Reset()
```

AST · строки 32–45

```
34 Записывает в Size значение 0
35 Записывает в Alignment значение 0
36 Вызывает SetAllocationType(EAllocationType::Unknown)
37 Записывает в PoolIndex значение -1
38 Записывает в Offset значение 0
39 Записывает в Locked значение false
41 Записывает в Owner значение nullptr
42 Записывает в PreviousAllocation значение nullptr
43 Записывает в NextAllocation значение nullptr
44 Записывает в AliasAllocation значение nullptr
```

<a id="sym-1518603"></a>

## FRHIPoolAllocationData::InitAsHead

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 47 · function

```
void FRHIPoolAllocationData::InitAsHead(int16 InPoolIndex)
```

AST · строки 47–55

```
49 Вызывает Reset()
51 Вызывает SetAllocationType(EAllocationType::Head)
52 Записывает в NextAllocation значение this
53 Записывает в PreviousAllocation значение this
54 Записывает в PoolIndex значение InPoolIndex
```

<a id="sym-1518604"></a>

## FRHIPoolAllocationData::InitAsFree

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 57 · function

```
void FRHIPoolAllocationData::InitAsFree(int16 InPoolIndex,uint32 InSize,uint32 InAlignment,uint32 InOffset)
```

AST · строки 57–66

```
59 Вызывает Reset()
61 Записывает в Size значение InSize
62 Записывает в Alignment значение InAlignment
63 Вызывает SetAllocationType(EAllocationType::Free)
64 Записывает в Offset значение InOffset
65 Записывает в PoolIndex значение InPoolIndex
```

<a id="sym-1518605"></a>

## FRHIPoolAllocationData::InitAsAllocated

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 69 · function

```
void FRHIPoolAllocationData::InitAsAllocated(uint32 InSize,uint32 InPoolAlignment,uint32 InAllocationAlignment,FRHIPoolAllocationData * InFree)
```

AST · строки 69–86

```
71 Вызывает check(InFree->IsFree())
73 Вызывает Reset()
75 Записывает в Size значение InSize
76 Записывает в Alignment значение InAllocationAlignment
77 Вызывает SetAllocationType(EAllocationType::Allocated)
78 Записывает в Offset значение FRHIMemoryPool::GetAlignedOffset(InFree->Offset, InPoolAlignment, InAllocationAlignment)
79 Записывает в PoolIndex значение InFree->PoolIndex
80 Записывает в Locked значение true
82 Объявляет — uint32 AlignedSize = FRHIMemoryPool::GetAlignedSize(InSize, InPoolAlignment, InAllocationAlignment);
83 Обновляет InFree->Size операцией -= с AlignedSize
84 Обновляет InFree->Offset операцией += с AlignedSize
85 Вызывает InFree->AddBefore(this)
```

<a id="sym-1518606"></a>

## FRHIPoolAllocationData::MoveFrom

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 89 · function

```
void FRHIPoolAllocationData::MoveFrom(FRHIPoolAllocationData & InAllocated,bool InLocked)
```

AST · строки 89–131

```
91 Вызывает check(InAllocated.IsAllocated())
93 Вызывает Reset()
95 Записывает в Size значение InAllocated.Size
96 Записывает в Alignment значение InAllocated.Alignment
97 Записывает в Type значение InAllocated.Type
98 Записывает в Offset значение InAllocated.Offset
99 Записывает в PoolIndex значение InAllocated.PoolIndex
100 Записывает в Locked значение InLocked
103 Если (InAllocated.PreviousAllocation)
105   Записывает в InAllocated.PreviousAllocation->NextAllocation значение this
106   Записывает в InAllocated.NextAllocation->PreviousAllocation значение this
107   Записывает в PreviousAllocation значение InAllocated.PreviousAllocation
108   Записывает в NextAllocation значение InAllocated.NextAllocation
111   Цикл — for (FRHIPoolAllocationData* Alias = InAllocated.GetFirstAlias(); Alias; Alias = Alias->GetNext())
113     Записывает в Alias->AliasAllocation значение this
115   Записывает в AliasAllocation значение InAllocated.AliasAllocation
117 Иначе
123   Объявляет — FRHIPoolAllocationData* AliasParent = InAllocated.AliasAllocation;
124   Вызывает check(AliasParent)
126   Вызывает InAllocated.RemoveAlias()
127   Вызывает AliasParent->AddAlias(this)
130 Вызывает InAllocated.Reset()
```

<a id="sym-1518607"></a>

## FRHIPoolAllocationData::MarkFree

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 134 · function

```
void FRHIPoolAllocationData::MarkFree(uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

AST · строки 134–143

```
136 Вызывает check(IsAllocated())
139 Вызывает SetAllocationType(EAllocationType::Free)
140 Записывает в Size значение FRHIMemoryPool::GetAlignedSize(Size, InPoolAlignment, InAllocationAlignment)
141 Записывает в Offset значение AlignDown(Offset, InPoolAlignment)
142 Записывает в Alignment значение InPoolAlignment
```

<a id="sym-1518608"></a>

## FRHIPoolAllocationData::Merge

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 146 · function

```
void FRHIPoolAllocationData::Merge(FRHIPoolAllocationData * InOther)
```

AST с фрагментами · строки 146–156

```
148 Вызывает check(IsFree() && InOther->IsFree())
149 Вызывает check((Offset + Size) == InOther->Offset)
150 Обновляет check(PoolIndex == InOther->GetPoolIndex()) операцией Size += с InOther->Size
154 Вызывает InOther->RemoveFromLinkedList()
155 Вызывает InOther->Reset()
```

<a id="sym-1518609"></a>

## FRHIPoolAllocationData::RemoveFromLinkedList

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 159 · function

```
void FRHIPoolAllocationData::RemoveFromLinkedList()
```

AST · строки 159–164

```
161 Вызывает check(IsFree())
162 Записывает в PreviousAllocation->NextAllocation значение NextAllocation
163 Записывает в NextAllocation->PreviousAllocation значение PreviousAllocation
```

<a id="sym-1518610"></a>

## FRHIPoolAllocationData::AddBefore

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 167 · function

```
void FRHIPoolAllocationData::AddBefore(FRHIPoolAllocationData * InOther)
```

AST · строки 167–174

```
169 Записывает в PreviousAllocation->NextAllocation значение InOther
170 Записывает в InOther->PreviousAllocation значение PreviousAllocation
172 Записывает в PreviousAllocation значение InOther
173 Записывает в InOther->NextAllocation значение this
```

<a id="sym-1518611"></a>

## FRHIPoolAllocationData::AddAfter

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 177 · function

```
void FRHIPoolAllocationData::AddAfter(FRHIPoolAllocationData * InOther)
```

AST · строки 177–184

```
179 Записывает в NextAllocation->PreviousAllocation значение InOther
180 Записывает в InOther->NextAllocation значение NextAllocation
182 Записывает в NextAllocation значение InOther
183 Записывает в InOther->PreviousAllocation значение this
```

<a id="sym-1518612"></a>

## FRHIPoolAllocationData::AddAlias

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 189 · function

```
void FRHIPoolAllocationData::AddAlias(FRHIPoolAllocationData * InAlias)
```

AST · строки 189–201

```
191 Если (AliasAllocation)
193   Записывает в AliasAllocation->PreviousAllocation значение InAlias
196 Записывает в InAlias->NextAllocation значение AliasAllocation
197 Записывает в InAlias->PreviousAllocation значение nullptr
198 Записывает в InAlias->AliasAllocation значение this
200 Записывает в AliasAllocation значение InAlias
```

<a id="sym-1518613"></a>

## FRHIPoolAllocationData::RemoveAlias

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 203 · function

```
void FRHIPoolAllocationData::RemoveAlias()
```

AST · строки 203–225

```
205 Если (AliasAllocation)
207   Если (PreviousAllocation)
209     Записывает в PreviousAllocation->NextAllocation значение NextAllocation
211   Иначе
214     Записывает в AliasAllocation->AliasAllocation значение NextAllocation
216   Если (NextAllocation)
218     Записывает в NextAllocation->PreviousAllocation значение PreviousAllocation
221   Записывает в NextAllocation значение nullptr
222   Записывает в PreviousAllocation значение nullptr
223   Записывает в AliasAllocation значение nullptr
```

<a id="sym-1518614"></a>

## LinkedListSortBySizePredicate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 231 · function

```
bool LinkedListSortBySizePredicate(const FRHIPoolAllocationData * InLeft,const FRHIPoolAllocationData * InRight)
```

AST · строки 231–234

```
233 Возвращает InLeft->GetSize() < InRight->GetSize()
```

<a id="sym-1518615"></a>

## LinkedListSortByOffsetPredicate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 240 · function

```
bool LinkedListSortByOffsetPredicate(const FRHIPoolAllocationData * InLeft,const FRHIPoolAllocationData * InRight)
```

AST · строки 240–243

```
242 Возвращает InLeft->GetOffset() < InRight->GetOffset()
```

<a id="sym-1518616"></a>

## FRHIMemoryPool::GetAlignedSize

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 252 · function

```
uint32 FRHIMemoryPool::GetAlignedSize(uint32 InSizeInBytes,uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

AST · строки 252–259

```
254 Вызывает check(InAllocationAlignment <= InPoolAlignment)
257 Объявляет — uint32 Size = ((InPoolAlignment % InAllocationAlignment) != 0) ? InSizeInBytes + InAllocationAlignment : InSizeInBytes;
258 Возвращает AlignArbitrary(Size, InPoolAlignment)
```

<a id="sym-1518617"></a>

## FRHIMemoryPool::GetAlignedOffset

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 262 · function

```
uint32 FRHIMemoryPool::GetAlignedOffset(uint32 InOffset,uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

AST · строки 262–277

```
264 Объявляет — uint32 AlignedOffset = InOffset;
267 Если ((InPoolAlignment % InAllocationAlignment) != 0)
269   Объявляет — uint32 AlignmentRest = AlignedOffset % InAllocationAlignment;
270   Если (AlignmentRest > 0)
272     Обновляет AlignedOffset операцией += с (InAllocationAlignment - AlignmentRest)
276 Возвращает AlignedOffset
```

<a id="sym-1518618"></a>

## FRHIMemoryPool::FRHIMemoryPool

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 280 · function

```
FRHIMemoryPool::FRHIMemoryPool(int16 InPoolIndex,uint64 InPoolSize,uint32 InPoolAlignment,ERHIPoolResourceTypes InSupportedResourceTypes,EFreeListOrder InFreeListOrder)
```

AST · строки 280–292

```
280 Инициализирует — : PoolIndex(InPoolIndex), PoolSize(InPoolSize), PoolAlignment(InPoolAlignment), SupportedResourceTypes(InSupportedResourceTypes), FreeListOrder(InFreeListOrder), FreeSize(0), AligmnentWaste(0), AllocatedBlocks(0)
291 Вызывает check(PoolSize < UINT32_MAX)
```

<a id="sym-1518619"></a>

## FRHIMemoryPool::~FRHIMemoryPool

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 295 · function

```
FRHIMemoryPool::~FRHIMemoryPool()
```

AST · строки 295–308

```
306 Вызывает Validate()
307 Вызывает Destroy()
```

<a id="sym-1518620"></a>

## FRHIMemoryPool::Init

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 311 · function

```
void FRHIMemoryPool::Init()
```

AST · строки 311–329

```
313 Записывает в FreeSize значение PoolSize
316 Вызывает AllocationDataPool.Reserve(DesiredAllocationPoolSize)
317 Цикл — for (int32 Index = 0; Index < DesiredAllocationPoolSize; ++Index)
319   Объявляет — FRHIPoolAllocationData* AllocationData = new FRHIPoolAllocationData();
320   Вызывает AllocationData->Reset()
321   Вызывает AllocationDataPool.Add(AllocationData)
325 Если (PoolIndex != InvalidPoolIndex)
327   Вызывает InitFreeBlocks()
```

<a id="sym-1518621"></a>

## FRHIMemoryPool::InitFreeBlocks

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 331 · function

```
void FRHIMemoryPool::InitFreeBlocks()
```

AST · строки 331–342

```
334 Вызывает check(PoolIndex != InvalidPoolIndex)
335 Вызывает HeadBlock.InitAsHead(PoolIndex)
336 Объявляет — FRHIPoolAllocationData* FreeBlock = GetNewAllocationData();
337 Вызывает FreeBlock->InitAsFree(PoolIndex, PoolSize, PoolAlignment, 0)
338 Вызывает HeadBlock.AddAfter(FreeBlock)
339 Вызывает FreeBlocks.Add(FreeBlock)
341 Вызывает Validate()
```

<a id="sym-1518622"></a>

## FRHIMemoryPool::Destroy

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 345 · function

```
void FRHIMemoryPool::Destroy()
```

AST · строки 345–360

```
349 Перебор — for (FRHIPoolAllocationData* FreeBlock : FreeBlocks)
351   Вызывает ReleaseAllocationData(FreeBlock)
353 Вызывает FreeBlocks.Empty()
355 Перебор — for (FRHIPoolAllocationData* AllocationData : AllocationDataPool)
357   Операция — delete AllocationData
359 Вызывает AllocationDataPool.Empty()
```

<a id="sym-1518623"></a>

## FRHIMemoryPool::TryAllocate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 363 · function

```
bool FRHIMemoryPool::TryAllocate(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType,FRHIPoolAllocationData & AllocationData)
```

AST · строки 363–407

```
365 Вызывает check(IsResourceTypeSupported(InAllocationResourceType))
367 Объявляет — int32 FreeBlockIndex = FindFreeBlock(InSizeInBytes, InAllocationAlignment);
368 Если (FreeBlockIndex != INDEX_NONE)
370   Объявляет — uint32 AlignedSize = GetAlignedSize(InSizeInBytes, PoolAlignment, InAllocationAlignment);
372   Объявляет — FRHIPoolAllocationData* FreeBlock = FreeBlocks[FreeBlockIndex];
373   Вызывает check(FreeBlock->GetSize() >= AlignedSize)
376   Вызывает FreeBlocks.RemoveAt(FreeBlockIndex)
379   Вызывает AllocationData.InitAsAllocated(InSizeInBytes, PoolAlignment, InAllocationAlignment, FreeBlock)
380   Вызывает check((AllocationData.GetOffset() % InAllocationAlignment) == 0)
383   Вызывает check(FreeSize >= AlignedSize)
384   Обновляет FreeSize операцией -= с AlignedSize
385   Обновляет AligmnentWaste операцией += с (AlignedSize - InSizeInBytes)
386   Операция — AllocatedBlocks++
389   Если (FreeBlock->GetSize() == 0)
391     Вызывает FreeBlock->RemoveFromLinkedList()
392     Вызывает ReleaseAllocationData(FreeBlock)
394     Вызывает Validate()
396   Иначе
398     Вызывает AddToFreeBlocks(FreeBlock)
401   Возвращает true
403 Иначе
405   Возвращает false
```

<a id="sym-1518624"></a>

## FRHIMemoryPool::Deallocate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 410 · function

```
void FRHIMemoryPool::Deallocate(FRHIPoolAllocationData & AllocationData)
```

AST · строки 410–432

```
412 Вызывает check(AllocationData.IsLocked())
413 Вызывает check(PoolIndex == AllocationData.GetPoolIndex())
416 Объявляет — uint32 AllocationAlignment = AllocationData.GetAlignment();
419 Объявляет — bool bLocked = false;
420 Объявляет — uint64 AllocationSize = AllocationData.GetSize();
422 Объявляет — FRHIPoolAllocationData* FreeBlock = GetNewAllocationData();
423 Вызывает FreeBlock->MoveFrom(AllocationData, bLocked)
424 Вызывает FreeBlock->MarkFree(PoolAlignment, AllocationAlignment)
427 Обновляет FreeSize операцией += с FreeBlock->GetSize()
428 Обновляет AligmnentWaste операцией -= с FreeBlock->GetSize() - AllocationSize
429 Операция — AllocatedBlocks--
431 Вызывает AddToFreeBlocks(FreeBlock)
```

<a id="sym-1518625"></a>

## FRHIMemoryPool::TryClear

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 435 · function

```
void FRHIMemoryPool::TryClear(FRHIContextArray const & Contexts,FRHIPoolAllocator * InAllocator,uint32 InMaxCopySize,uint32 & CopySize,const TArray<FRHIMemoryPool * > & InTargetPools)
```

AST · строки 435–472

```
437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRHIMemoryPool::TryClear)
439 Объявляет — FRHIPoolAllocationData* BlockToMove = HeadBlock.GetPrev();
440 Цикл с условием — while (BlockToMove != &HeadBlock && CopySize < InMaxCopySize)
442   Объявляет — FRHIPoolAllocationData* NextBlockToMove = BlockToMove->GetPrev();
445   Если (BlockToMove->IsAllocated() && !BlockToMove->IsLocked() && BlockToMove->GetOwner())
447     Объявляет — uint64 SizeToAllocate = BlockToMove->GetSize();
448     Объявляет — uint32 AllocationAlignment = BlockToMove->GetAlignment();
450     Объявляет — FRHIPoolAllocationData TempTargetAllocation;
453     Перебор — for (FRHIMemoryPool* TargetPool : InTargetPools)
455       Если (TargetPool->TryAllocate(SizeToAllocate, AllocationAlignment, SupportedResourceTypes, TempTargetAllocation))
458         Вызывает InAllocator->HandleDefragRequest(Contexts, BlockToMove, TempTargetAllocation)
461         Обновляет CopySize операцией += с BlockToMove->GetSize()
463         Выходит из ближайшего цикла или switch — break;
468   Записывает в BlockToMove значение NextBlockToMove
471 Вызывает Validate()
```

<a id="sym-1518626"></a>

## FRHIMemoryPool::FindFreeBlock

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 475 · function

```
int32 FRHIMemoryPool::FindFreeBlock(uint32 InSizeInBytes,uint32 InAllocationAlignment) const
```

AST · строки 475–515

```
477 Объявляет — uint32 AlignedSize = GetAlignedSize(InSizeInBytes, PoolAlignment, InAllocationAlignment);
480 Если (FreeSize < AlignedSize)
482   Возвращает INDEX_NONE
485 Если (FreeListOrder == EFreeListOrder::SortBySize)
488   Если (FreeBlocks[0]->GetSize() >= AlignedSize)
490     Возвращает 0
493   Объявляет — int32 FindIndex = Algo::LowerBoundBy(FreeBlocks, AlignedSize, [](const FRHIPoolAllocationData* FreeBlock) { return FreeBlock->GetSize(); });
497   Если (FindIndex < FreeBlocks.Num())
499     Возвращает FindIndex
502 Иначе
505   Цикл — for (int32 FreeBlockIndex = 0; FreeBlockIndex < FreeBlocks.Num(); ++FreeBlockIndex)
507     Если (FreeBlocks[FreeBlockIndex]->GetSize() >= AlignedSize)
509       Возвращает FreeBlockIndex
514 Возвращает INDEX_NONE
```

<a id="sym-1518627"></a>

## FRHIMemoryPool::FindFreeBlock::__anon83fbcf2c0102

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 494 · function

```
FRHIMemoryPool::FindFreeBlock::__anon83fbcf2c0102(const FRHIPoolAllocationData* FreeBlock)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — []
495 Возвращает FreeBlock->GetSize()
```

<a id="sym-1518628"></a>

## FRHIMemoryPool::RemoveFromFreeBlocks

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 518 · function

```
void FRHIMemoryPool::RemoveFromFreeBlocks(FRHIPoolAllocationData * InFreeBlock)
```

AST · строки 518–528

```
520 Цикл — for (int32 FreeBlockIndex = 0; FreeBlockIndex < FreeBlocks.Num(); ++FreeBlockIndex)
522   Если (FreeBlocks[FreeBlockIndex] == InFreeBlock)
524     Вызывает FreeBlocks.RemoveAt(FreeBlockIndex, EAllowShrinking::No)
525     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1518629"></a>

## FRHIMemoryPool::AddToFreeBlocks

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 531 · function

```
FRHIPoolAllocationData * FRHIMemoryPool::AddToFreeBlocks(FRHIPoolAllocationData * InFreeBlock)
```

AST · строки 531–579

```
533 Вызывает check(InFreeBlock->IsFree())
534 Вызывает check(IsAligned(InFreeBlock->GetSize(), PoolAlignment))
535 Вызывает check(IsAligned(InFreeBlock->GetOffset(), PoolAlignment))
537 Объявляет — FRHIPoolAllocationData* FreeBlock = InFreeBlock;
540 Если (FreeBlock->GetPrev()->IsFree() && !FreeBlock->GetPrev()->IsLocked())
542   Объявляет — FRHIPoolAllocationData* PrevFree = FreeBlock->GetPrev();
543   Вызывает PrevFree->Merge(FreeBlock)
544   Вызывает RemoveFromFreeBlocks(PrevFree)
545   Вызывает ReleaseAllocationData(FreeBlock)
547   Записывает в FreeBlock значение PrevFree
551 Если (FreeBlock->GetNext()->IsFree() && !FreeBlock->GetNext()->IsLocked())
553   Объявляет — FRHIPoolAllocationData* NextFree = FreeBlock->GetNext();
554   Вызывает FreeBlock->Merge(NextFree)
555   Вызывает RemoveFromFreeBlocks(NextFree)
556   Вызывает ReleaseAllocationData(NextFree)
560 Объявляет — int32 InsertIndex = 0;
561 Выбор ветви — switch (FreeListOrder)
563   Ветка EFreeListOrder::SortBySize
565     Записывает в InsertIndex значение Algo::LowerBound(FreeBlocks, FreeBlock, LinkedListSortBySizePredicate)
566     Выходит из ближайшего цикла или switch — break;
568   Ветка EFreeListOrder::SortByOffset
570     Записывает в InsertIndex значение Algo::LowerBound(FreeBlocks, FreeBlock, LinkedListSortByOffsetPredicate)
571     Выходит из ближайшего цикла или switch — break;
574 Вызывает FreeBlocks.Insert(FreeBlock, InsertIndex)
576 Вызывает Validate()
578 Возвращает FreeBlock
```

<a id="sym-1518630"></a>

## FRHIMemoryPool::GetNewAllocationData

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 582 · function

```
FRHIPoolAllocationData * FRHIMemoryPool::GetNewAllocationData()
```

AST · строки 582–585

```
584 Возвращает (AllocationDataPool.Num() > 0) ? AllocationDataPool.Pop(EAllowShrinking::No) : new FRHIPoolAllocationData()
```

<a id="sym-1518631"></a>

## FRHIMemoryPool::ReleaseAllocationData

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 588 · function

```
void FRHIMemoryPool::ReleaseAllocationData(FRHIPoolAllocationData * InData)
```

AST · строки 588–599

```
590 Вызывает InData->Reset()
591 Если (AllocationDataPool.Num() >= DesiredAllocationPoolSize)
593   Операция — delete InData
595 Иначе
597   Вызывает AllocationDataPool.Add(InData)
```

<a id="sym-1518632"></a>

## FRHIMemoryPool::Validate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 602 · function

```
void FRHIMemoryPool::Validate()
```

AST · строки 602–660

```
604 Если (GRHIPoolAllocatorValidateLinkList <= 0)
605   Завершает вызов без значения
607 Если (PoolIndex == InvalidPoolIndex)
608   Завершает вызов без значения
610 Объявляет — uint64 TotalFreeSize = 0;
611 Объявляет — uint64 TotalAllocatedSize = 0;
612 Объявляет — uint64 CurrentOffset = 0;
615 Объявляет — FRHIPoolAllocationData* CurrentBlock = HeadBlock.GetNext();
616 Цикл с условием — while (CurrentBlock != &HeadBlock)
619   Вызывает check(CurrentBlock == CurrentBlock->GetNext()->GetPrev())
620   Вызывает check(CurrentBlock == CurrentBlock->GetPrev()->GetNext())
622   Объявляет — uint32 AlignedSize = GetAlignedSize(CurrentBlock->GetSize(), PoolAlignment, CurrentBlock->GetAlignment());
623   Объявляет — uint32 AlignedOffset = AlignDown(CurrentBlock->GetOffset(), PoolAlignment);
625   Вызывает check(AlignedOffset == CurrentOffset)
627   Если (CurrentBlock->IsAllocated())
629     Обновляет TotalAllocatedSize операцией += с AlignedSize
631   Иначе
631     Если (CurrentBlock->IsFree())
633       Обновляет TotalFreeSize операцией += с AlignedSize
635     Иначе
637       Вызывает check(false)
640   Обновляет CurrentOffset операцией += с AlignedSize
641   Записывает в CurrentBlock значение CurrentBlock->GetNext()
644 Вызывает check(TotalFreeSize + TotalAllocatedSize == PoolSize)
645 Вызывает check(TotalFreeSize == FreeSize)
646 Вызывает check(TotalAllocatedSize == GetUsedSize())
649 Записывает в TotalFreeSize значение 0
650 Цикл — for (int32 FreeBlockIndex = 0; FreeBlockIndex < FreeBlocks.Num(); ++FreeBlockIndex)
652   Объявляет — FRHIPoolAllocationData* FreeBlock = FreeBlocks[FreeBlockIndex];
653   Вызывает check(!FreeBlock->GetPrev()->IsFree() || FreeBlock->GetPrev()->IsLocked())
654   Вызывает check(!FreeBlock->GetNext()->IsFree() || FreeBlock->GetNext()->IsLocked())
655   Вызывает check(FreeListOrder != EFreeListOrder::SortBySize || FreeBlockIndex == (FreeBlocks.Num() - 1) || FreeBlock->GetSize() <= FreeBlocks[FreeBlockIndex + 1]->GetSize())
656   Вызывает check(IsAligned(FreeBlock->GetOffset(), PoolAlignment))
657   Обновляет TotalFreeSize операцией += с FreeBlock->GetSize()
659 Вызывает check(TotalFreeSize == FreeSize)
```

<a id="sym-1518633"></a>

## FRHIPoolAllocator::FRHIPoolAllocator

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 667 · function

```
FRHIPoolAllocator::FRHIPoolAllocator(uint64 InDefaultPoolSize,uint32 InPoolAlignment,uint32 InMaxAllocationSize,FRHIMemoryPool::EFreeListOrder InFreeListOrder,bool InDefragEnabled,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

AST · строки 667–678

```
668 Инициализирует — : DefaultPoolSize(InDefaultPoolSize), PoolAlignment(InPoolAlignment), MaxAllocationSize(InMaxAllocationSize), FreeListOrder(InFreeListOrder), bDefragEnabled(InDefragEnabled), LastDefragPoolIndex(0), TotalAllocatedBlocks(0), PoolAllocationStrategy(InPoolAllocationStrategy), OverFlowPoolsCount(InOverFlowPoolsCount)
678 Пустое тело функции.
```

<a id="sym-1518634"></a>

## FRHIPoolAllocator::~FRHIPoolAllocator

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 681 · function

```
FRHIPoolAllocator::~FRHIPoolAllocator()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает Destroy()
```

<a id="sym-1518635"></a>

## FRHIPoolAllocator::Initialize

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 687 · function

```
void FRHIPoolAllocator::Initialize(ERHIPoolResourceTypes InAsyncAllocationResourceType)
```

AST · строки 687–705

```
689 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
691   Вызывает check(Pools.Num() == 0)
693   Вызывает Pools.Add(CreateNewPool(0, 16, InAsyncAllocationResourceType))
694   Вызывает PoolAllocationOrder.Add(0)
696   Вызывает check(OverFlowPoolsCount > 0)
698   Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Allocating
700   Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [this, InAsyncAllocationResourceType]() { PoolAsyncAllocate(DefaultPoolSize, 16, InAsyncAllocationResourceType); })
```

<a id="sym-1518636"></a>

## FRHIPoolAllocator::Initialize::__anon83fbcf2c0202

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 701 · function

```
FRHIPoolAllocator::Initialize::__anon83fbcf2c0202()
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [this, InAsyncAllocationResourceType]
702 Вызывает PoolAsyncAllocate(DefaultPoolSize, 16, InAsyncAllocationResourceType)
```

<a id="sym-1518637"></a>

## FRHIPoolAllocator::Destroy

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 708 · function

```
void FRHIPoolAllocator::Destroy()
```

AST · строки 708–737

```
710 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
712   Объявляет — FScopeLock Lock(&CS);
713   Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::ShutDown
716 Цикл — for (int32 i = (Pools.Num() - 1); i >= 0; i--)
718   Если (Pools[i] != nullptr)
720     Вызывает Pools[i]->Destroy()
721     Операция — delete(Pools[i])
725 Цикл — for (int32 c = 0; c < OverFlowPools.Num(); c++)
727   Если (OverFlowPools[c] != nullptr)
729     Вызывает OverFlowPools[c]->Destroy()
730     Операция — delete(OverFlowPools[c])
734 Вызывает Pools.Empty()
735 Вызывает PoolAllocationOrder.Empty()
736 Вызывает OverFlowPools.Empty()
```

<a id="sym-1518638"></a>

## FRHIPoolAllocator::TryAllocateInternal

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 740 · function

```
bool FRHIPoolAllocator::TryAllocateInternal(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType,FRHIPoolAllocationData & AllocationData)
```

AST с фрагментами · строки 740–894

```
742 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRHIPoolAllocator::TryAllocateInternal)
744 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
746   Вызывает CS.Lock()
748   Вызывает check(PoolAllocationOrder.Num() == Pools.Num())
750   Объявляет — bool bResourceAllocated = false;
752   Перебор — for (int32 PoolIndex : PoolAllocationOrder)
754     Объявляет — FRHIMemoryPool* Pool = Pools[PoolIndex];
755     Если (Pool != nullptr && Pool->IsResourceTypeSupported(InAllocationResourceType) && !Pool->IsFull() && Pool->TryAllocate(InSizeInBytes, InAllocationAlignment, InAllocationResourceType, AllocationData))
757       Записывает в bResourceAllocated значение true
758       Выходит из ближайшего цикла или switch — break;
761   Объявляет — uint32 AlignedSize = 0;
763   Если (!bResourceAllocated)
766     Объявляет — int16 NewPoolIndex = -1;
767     Цикл — for (int32 PoolIndex = 0; PoolIndex < Pools.Num(); PoolIndex++)
769       Если (Pools[PoolIndex] == nullptr)
771         Записывает в NewPoolIndex значение PoolIndex
772         Выходит из ближайшего цикла или switch — break;
776     Объявляет — int16 PoolIndexForInit = (NewPoolIndex >= 0) ? NewPoolIndex : Pools.Num();
778     Записывает в AlignedSize значение FRHIMemoryPool::GetAlignedSize(InSizeInBytes, PoolAlignment, InAllocationAlignment)
780     Объявляет — FRHIMemoryPool* ReadyPool = nullptr;
781     Цикл — for (int32 OverFlowPoolIndex = 0; OverFlowPoolIndex < OverFlowPools.Num(); OverFlowPoolIndex++)
783       Если ((OverFlowPools[OverFlowPoolIndex]->IsResourceTypeSupported(InAllocationResourceType)) && (OverFlowPools[OverFlowPoolIndex]->GetPoolAlignment() == PoolAlignment) && (OverFlowPools[OverFlowPoolIndex]->GetPoolSize() >= AlignedSize))
787         Записывает в ReadyPool значение OverFlowPools[OverFlowPoolIndex]
789         Вызывает check(PoolIndexForInit != -1)
792         Вызывает ReadyPool->SetPoolIndex(PoolIndexForInit)
793         Вызывает ReadyPool->InitFreeBlocks()
795         Вызывает check(OverFlowPools[OverFlowPoolIndex]->IsEmpty())
796         Вызывает OverFlowPools.RemoveAtSwap(OverFlowPoolIndex)
797         Выходит из ближайшего цикла или switch — break;
802     Если (ReadyPool == nullptr)
804       Записывает в ReadyPool значение CreateNewPool(PoolIndexForInit, AlignedSize, InAllocationResourceType)
807     Если (NewPoolIndex >= 0)
809       Записывает в Pools[NewPoolIndex] значение ReadyPool
811     Иначе
813       Записывает в NewPoolIndex значение Pools.Num()
814       Вызывает Pools.Add(ReadyPool)
815       Вызывает PoolAllocationOrder.Add(NewPoolIndex)
818     Вызывает check(NewPoolIndex == ReadyPool->GetPoolIndex())
820     Записывает в bResourceAllocated значение Pools[NewPoolIndex]->TryAllocate(InSizeInBytes, InAllocationAlignment, InAllocationResourceType, AllocationData)
824   Объявляет — int32 FreePoolsCount = 0;
826   Цикл — for (int32 OverFlowPoolIndex = 0; OverFlowPoolIndex < OverFlowPools.Num(); OverFlowPoolIndex++)
828     Если ((OverFlowPools[OverFlowPoolIndex]->IsResourceTypeSupported(InAllocationResourceType)) && (OverFlowPools[OverFlowPoolIndex]->GetPoolAlignment() == PoolAlignment) && (OverFlowPools[OverFlowPoolIndex]->GetPoolSize() >= AlignedSize))
832       Операция — FreePoolsCount++
836   Если ((FreePoolsCount < OverFlowPoolsCount) && (PoolAllocationStatus == ERHIPoolAllocationStatus::Idle))
838     Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Allocating
840     Вызывает CS.Unlock()
842     Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [this, /*DefaultPoolSize, PoolAlignment,*/ InAllocationResourceType]() { PoolAsyncAllocate(DefaultPoolSize, PoolAlignment, InAllocationResourceType); })
847   Иначе
849     Вызывает CS.Unlock()
852   Возвращает bResourceAllocated
854 Иначе
856   Объявляет — FScopeLock Lock(&CS);
858   Вызывает check(PoolAllocationOrder.Num() == Pools.Num())
860   Перебор — for (int32 PoolIndex : PoolAllocationOrder)
862     Объявляет — FRHIMemoryPool* Pool = Pools[PoolIndex];
863     Если (Pool != nullptr && Pool->IsResourceTypeSupported(InAllocationResourceType) && !Pool->IsFull() && Pool->TryAllocate(InSizeInBytes, InAllocationAlignment, InAllocationResourceType, AllocationData))
865       Возвращает true
870   Объявляет — int16 NewPoolIndex = -1;
871   Цикл — for (int32 PoolIndex = 0; PoolIndex < Pools.Num(); PoolIndex++)
873     Если (Pools[PoolIndex] == nullptr)
875       Записывает в NewPoolIndex значение PoolIndex
876       Выходит из ближайшего цикла или switch — break;
880   Объявляет — uint32 AlignedSize = FRHIMemoryPool::GetAlignedSize(InSizeInBytes, PoolAlignment, InAllocationAlignment);
881   Если (NewPoolIndex >= 0)
883     Записывает в Pools[NewPoolIndex] значение CreateNewPool(NewPoolIndex, AlignedSize, InAllocationResourceType)
885   Иначе
887     Записывает в NewPoolIndex значение Pools.Num()
888     Вызывает Pools.Add(CreateNewPool(NewPoolIndex, AlignedSize, InAllocationResourceType))
889     Вызывает PoolAllocationOrder.Add(NewPoolIndex)
892   Возвращает Pools[NewPoolIndex]->TryAllocate(InSizeInBytes, InAllocationAlignment, InAllocationResourceType, AllocationData)
```

<a id="sym-1518639"></a>

## FRHIPoolAllocator::TryAllocateInternal::__anon83fbcf2c0302

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 843 · function

```
FRHIPoolAllocator::TryAllocateInternal::__anon83fbcf2c0302()
```

Лямбда AST · строки 843–845

```
842 Захват лямбды — [this, /*DefaultPoolSize, PoolAlignment,*/ InAllocationResourceType]
844 Вызывает PoolAsyncAllocate(DefaultPoolSize, PoolAlignment, InAllocationResourceType)
```

<a id="sym-1518640"></a>

## FRHIPoolAllocator::PoolAsyncAllocate

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 896 · function

```
void FRHIPoolAllocator::PoolAsyncAllocate(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType)
```

AST · строки 896–919

```
898 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRHIPoolAllocator::PoolAsyncAllocate)
900 Объявляет — uint32 AlignedSize = FRHIMemoryPool::GetAlignedSize(InSizeInBytes, PoolAlignment, InAllocationAlignment);
901 Объявляет — FRHIMemoryPool* NewPool = CreateNewPool(FRHIMemoryPool::InvalidPoolIndex, AlignedSize, InAllocationResourceType);
904 Объявляет — FScopeLock Lock(&CS);
905 Вызывает check(PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
907 Если (PoolAllocationStatus == ERHIPoolAllocationStatus::Allocating)
910   Вызывает OverFlowPools.Add(NewPool)
912 Иначе
914   Операция — delete NewPool
917 Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Idle
```

<a id="sym-1518641"></a>

## FRHIPoolAllocator::DeallocateInternal

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 922 · function

```
void FRHIPoolAllocator::DeallocateInternal(FRHIPoolAllocationData & AllocationData)
```

AST · строки 922–929

```
924 Объявляет — FScopeLock Lock(&CS);
926 Вызывает check(AllocationData.IsAllocated())
927 Вызывает check(AllocationData.GetPoolIndex() < Pools.Num())
928 Вызывает Pools[AllocationData.GetPoolIndex()]->Deallocate(AllocationData)
```

<a id="sym-1518642"></a>

## FRHIPoolAllocator::SortPools

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 932 · function

```
void FRHIPoolAllocator::SortPools()
```

AST · строки 932–958

```
934 Вызывает Algo::Sort(PoolAllocationOrder, [this](uint32 InLHS, uint32 InRHS) { // first allocate from 'fullest' pools when defrag is enabled, otherwise try and allocate from // default sized pools with stable order if (bDefragEnabled) { uint32 LHSUsePoolSize = Pools[InLHS] ? Pools[InLHS]->GetUsedSize() : UINT32_MAX; uint32 RHSUsePoolSize = Pools[InRHS] ? Pools[InRHS]->GetUsedSize() : UINT32_MAX; return LHSUsePoolSize > RHSUsePoolSize; } else { uint32 LHSPoolSize = Pools[InLHS] ? Pools[InLHS]->GetPoolSize() : UINT32_MAX; uint32 RHSPoolSize = Pools[InRHS] ? Pools[InRHS]->GetPoolSize() : UINT32_MAX; if (LHSPoolSize != RHSPoolSize) { return LHSPoolSize < RHSPoolSize; } uint32 LHSPoolIndex = Pools[InLHS] ? Pools[InLHS]->GetPoolIndex() : UINT32_MAX; uint32 RHSPoolIndex = Pools[InRHS] ? Pools[InRHS]->GetPoolIndex() : UINT32_MAX; return LHSPoolIndex < RHSPoolIndex; } })
```

<a id="sym-1518643"></a>

## FRHIPoolAllocator::SortPools::__anon83fbcf2c0402

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 935 · function

```
FRHIPoolAllocator::SortPools::__anon83fbcf2c0402(uint32 InLHS, uint32 InRHS)
```

Лямбда AST · строки 935–957

```
934 Захват лямбды — [this]
938 Если (bDefragEnabled)
940   Объявляет — uint32 LHSUsePoolSize = Pools[InLHS] ? Pools[InLHS]->GetUsedSize() : UINT32_MAX;
941   Объявляет — uint32 RHSUsePoolSize = Pools[InRHS] ? Pools[InRHS]->GetUsedSize() : UINT32_MAX;
942   Возвращает LHSUsePoolSize > RHSUsePoolSize
944 Иначе
946   Объявляет — uint32 LHSPoolSize = Pools[InLHS] ? Pools[InLHS]->GetPoolSize() : UINT32_MAX;
947   Объявляет — uint32 RHSPoolSize = Pools[InRHS] ? Pools[InRHS]->GetPoolSize() : UINT32_MAX;
948   Если (LHSPoolSize != RHSPoolSize)
950     Возвращает LHSPoolSize < RHSPoolSize
953   Объявляет — uint32 LHSPoolIndex = Pools[InLHS] ? Pools[InLHS]->GetPoolIndex() : UINT32_MAX;
954   Объявляет — uint32 RHSPoolIndex = Pools[InRHS] ? Pools[InRHS]->GetPoolIndex() : UINT32_MAX;
955   Возвращает LHSPoolIndex < RHSPoolIndex
```

<a id="sym-1518644"></a>

## FRHIPoolAllocator::Defrag

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 961 · function

```
void FRHIPoolAllocator::Defrag(FRHIContextArray const & Contexts,uint32 InMaxCopySize,uint32 & CurrentCopySize)
```

AST · строки 961–1073

```
964 Если (!bDefragEnabled)
966   Завершает вызов без значения
969 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRHIPoolAllocator::Defrag)
971 Объявляет — FScopeLock Lock(&CS);
973 Объявляет — TArray<FRHIMemoryPool*> SortedTargetPools;
974 Вызывает SortedTargetPools.Reserve(Pools.Num())
975 Объявляет — uint32 MaxPoolsToDefrag = 0;
976 Перебор — for (FRHIMemoryPool* Pool : Pools)
979   Если (Pool && !Pool->IsFull())
981     Вызывает SortedTargetPools.Add(Pool)
985   Объявляет — float Usage = Pool ? (float)Pool->GetUsedSize() / (float)Pool->GetPoolSize() : 1.0f;
986   Если (Usage < GRHIPoolAllocatorDefragSizeFraction)
988     Операция — MaxPoolsToDefrag++
993 Если (MaxPoolsToDefrag == 0 || SortedTargetPools.Num() < 2)
995   Завершает вызов без значения
998 Вызывает Algo::Sort(SortedTargetPools, [](const FRHIMemoryPool* InLHS, const FRHIMemoryPool* InRHS) { return InLHS->GetUsedSize() < InRHS->GetUsedSize(); })
1003 Объявляет — TArray<FRHIMemoryPool*> TargetPools;
1004 Если (GRHIPoolAllocatorDefragMaxPoolsToClear < 0)
1008   Вызывает TargetPools.Reserve(SortedTargetPools.Num())
1009   Цикл — for (int32 PoolIndex = SortedTargetPools.Num() - 1; PoolIndex > 0; --PoolIndex)
1011     Вызывает TargetPools.Add(SortedTargetPools[PoolIndex])
1014   Цикл — for (int32 PoolIndex = 0; PoolIndex < SortedTargetPools.Num() - 1; ++PoolIndex)
1016     Объявляет — FRHIMemoryPool* PoolToClear = SortedTargetPools[PoolIndex];
1017     Вызывает PoolToClear->TryClear(Contexts, this, InMaxCopySize, CurrentCopySize, TargetPools)
1020     Вызывает TargetPools.Pop()
1022     Если (CurrentCopySize >= InMaxCopySize)
1024       Выходит из ближайшего цикла или switch — break;
1028 Иначе
1030   Если (LastDefragPoolIndex >= Pools.Num())
1032     Записывает в LastDefragPoolIndex значение 0
1034   Объявляет — int32 DefraggedPoolCount = 0;
1035   Цикл — for (; LastDefragPoolIndex < Pools.Num(); LastDefragPoolIndex++)
1037     Объявляет — FRHIMemoryPool* PoolToClear = Pools[LastDefragPoolIndex];
1040     Объявляет — float Usage = PoolToClear ? (float)PoolToClear->GetUsedSize() / (float)PoolToClear->GetPoolSize() : 1.0f;
1041     Если (Usage >= GRHIPoolAllocatorDefragSizeFraction)
1043       Переходит к следующей итерации — continue;
1047     Вызывает TargetPools.Empty(SortedTargetPools.Num())
1048     Цикл — for (int32 SortedPoolIndex = SortedTargetPools.Num() - 1; SortedPoolIndex >= 0; --SortedPoolIndex)
1050       Объявляет — FRHIMemoryPool* TargetPool = SortedTargetPools[SortedPoolIndex];
1051       Если (PoolToClear == TargetPool)
1053         Выходит из ближайшего цикла или switch — break;
1055       Вызывает TargetPools.Add(TargetPool)
1059     Если (TargetPools.Num() == 0)
1061       Переходит к следующей итерации — continue;
1064     Вызывает PoolToClear->TryClear(Contexts, this, InMaxCopySize, CurrentCopySize, TargetPools)
1065     Операция — DefraggedPoolCount++
1067     Если (CurrentCopySize >= InMaxCopySize || (DefraggedPoolCount >= GRHIPoolAllocatorDefragMaxPoolsToClear))
1069       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1518645"></a>

## FRHIPoolAllocator::Defrag::__anon83fbcf2c0502

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 999 · function

```
FRHIPoolAllocator::Defrag::__anon83fbcf2c0502(const FRHIMemoryPool* InLHS, const FRHIMemoryPool* InRHS)
```

Лямбда AST · строки 999–1001

```
998 Захват лямбды — []
1000 Возвращает InLHS->GetUsedSize() < InRHS->GetUsedSize()
```

<a id="sym-1518646"></a>

## FRHIPoolAllocator::UpdateMemoryStats

Source/Runtime/RHICore/Private/RHIPoolAllocator.cpp, строка 1076 · function

```
void FRHIPoolAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOMemoryEndFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

AST · строки 1076–1104

```
1078 Объявляет — FScopeLock Lock(&CS);
1080 Записывает в TotalAllocatedBlocks значение 0
1083 Объявляет — uint32 MaxEndFree = 0;
1084 Перебор — for (FRHIMemoryPool* Pool : Pools)
1086   Если (Pool)
1088     Обновляет IOMemoryAllocated операцией += с Pool->GetPoolSize()
1089     Обновляет IOMemoryUsed операцией += с Pool->GetUsedSize() - Pool->GetAlignmentWaste()
1090     Обновляет IOMemoryFree операцией += с Pool->GetFreeSize()
1091     Записывает в MaxEndFree значение FMath::Max(MaxEndFree, (uint32)Pool->GetFreeSize())
1092     Обновляет IOAlignmentWaste операцией += с Pool->GetAlignmentWaste()
1093     Операция — IOAllocatedPageCount++
1094     Если (Pool->IsFull())
1096       Операция — IOFullPageCount++
1099     Обновляет TotalAllocatedBlocks операцией += с Pool->GetAllocatedBlocks()
1103 Обновляет IOMemoryEndFree операцией += с MaxEndFree
```

<a id="sym-1518647"></a>

## TBoundShaderStateHistory::TBoundShaderStateHistory

Source/Runtime/RHICore/Public/BoundShaderStateHistory.h, строка 16 · prototype

```
TBoundShaderStateHistory::TBoundShaderStateHistory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518648"></a>

## TBoundShaderStateHistory::Add

Source/Runtime/RHICore/Public/BoundShaderStateHistory.h, строка 19 · function

```
void TBoundShaderStateHistory::Add(FRHIBoundShaderState * BoundShaderState)
```

AST · строки 19–31

```
21 Если (TThreadSafe && GRHISupportsParallelRHIExecute)
23   Вызывает BoundShaderStateHistoryLock.Lock()
25 Записывает в BoundShaderStates[NextBoundShaderStateIndex] значение BoundShaderState
26 Записывает в NextBoundShaderStateIndex значение (NextBoundShaderStateIndex + 1) % Size
27 Если (TThreadSafe && GRHISupportsParallelRHIExecute)
29   Вызывает BoundShaderStateHistoryLock.Unlock()
```

<a id="sym-1518649"></a>

## TBoundShaderStateHistory::GetLast

Source/Runtime/RHICore/Public/BoundShaderStateHistory.h, строка 33 · function

```
FRHIBoundShaderState * TBoundShaderStateHistory::GetLast()
```

AST · строки 33–39

```
35 Вызывает check(!GRHISupportsParallelRHIExecute)
37 Объявляет — uint32 LastIndex = NextBoundShaderStateIndex == 0 ? Size - 1 : NextBoundShaderStateIndex - 1;
38 Возвращает BoundShaderStates[LastIndex]
```

<a id="sym-1518650"></a>

## TBoundShaderStateHistory::ReleaseRHI

Source/Runtime/RHICore/Public/BoundShaderStateHistory.h, строка 42 · function

```
void TBoundShaderStateHistory::ReleaseRHI()
```

AST · строки 42–56

```
44 Если (TThreadSafe && GRHISupportsParallelRHIExecute)
46   Вызывает BoundShaderStateHistoryLock.Lock()
48 Цикл — for (uint32 Index = 0; Index < Size; Index++)
50   Вызывает BoundShaderStates[Index].SafeRelease()
52 Если (TThreadSafe && GRHISupportsParallelRHIExecute)
54   Вызывает BoundShaderStateHistoryLock.Unlock()
```

<a id="sym-1518651"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RHICore/Public/RHICore.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRHICore,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1518652"></a>

## UE::RHICore::FResolveTextureInfo::FResolveTextureInfo

Source/Runtime/RHICore/Public/RHICore.h, строка 15 · prototype

```
UE::RHICore::FResolveTextureInfo::FResolveTextureInfo()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518653"></a>

## UE::RHICore::FResolveTextureInfo::FResolveTextureInfo

Source/Runtime/RHICore/Public/RHICore.h, строка 17 · function

```
UE::RHICore::FResolveTextureInfo::FResolveTextureInfo(FRHITexture * InSourceTexture,FRHITexture * InDestTexture,uint8 InMipLevel,int32 InArraySlice,FResolveRect InResolveRect)
```

AST · строки 17–27

```
23 Инициализирует — : SourceTexture(InSourceTexture) , DestTexture(InDestTexture) , MipLevel(InMipLevel) , ArraySlice(InArraySlice)
27 Пустое тело функции.
```

<a id="sym-1518654"></a>

## UE::RHICore::ResolveRenderPassTargets

Source/Runtime/RHICore/Public/RHICore.h, строка 36 · prototype

```
void UE::RHICore::ResolveRenderPassTargets(const FRHIRenderPassInfo & Info,TFunction<void (FResolveTextureInfo)> Function)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518454)

<a id="sym-1518655"></a>

## UE::RHICore::AdjustViewInfoDimensionForNarrowing

Source/Runtime/RHICore/Public/RHICore.h, строка 37 · prototype

```
FRHIViewDesc::EDimension UE::RHICore::AdjustViewInfoDimensionForNarrowing(const FRHIViewDesc::FTexture::FViewInfo & ViewInfo,const FRHITextureDesc & TextureDesc)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518456)

<a id="sym-1518656"></a>

## UE::RHICore::AreRayTracingShadersEnabled

Source/Runtime/RHICore/Public/RHICore.h, строка 39 · prototype

```
bool UE::RHICore::AreRayTracingShadersEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518458)

<a id="sym-1518657"></a>

## UE::RHICore::AllowVendorDevice

Source/Runtime/RHICore/Public/RHICore.h, строка 41 · prototype

```
bool UE::RHICore::AllowVendorDevice()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518457)

<a id="sym-1518658"></a>

## UE::RHICore::GetBindlessConfigurationOnStartup

Source/Runtime/RHICore/Public/RHICore.h, строка 44 · prototype

```
ERHIBindlessConfiguration UE::RHICore::GetBindlessConfigurationOnStartup(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518460)

Комментарий исходника

```
Utility for RHIs to load the bindless configuration before ShaderPlatformConfig is initialized.
```

<a id="sym-1518659"></a>

## UE::RHICore::Intel::GPUCrashDumps::IsEnabled

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 19 · prototype

```
bool UE::RHICore::Intel::GPUCrashDumps::IsEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518462)

Комментарий исходника

```
API
```

<a id="sym-1518660"></a>

## UE::RHICore::Intel::GPUCrashDumps::StartupModule

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 24 · prototype

```
void UE::RHICore::Intel::GPUCrashDumps::StartupModule()
```

Комментарий исходника

```

Called on RHICore module startup to load the Intel Extensions library
```

<a id="sym-1518661"></a>

## UE::RHICore::Intel::GPUCrashDumps::InitializeBeforeDeviceCreation

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 29 · prototype

```
void UE::RHICore::Intel::GPUCrashDumps::InitializeBeforeDeviceCreation(uint32 DeviceId)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518464)

Комментарий исходника

```

Called by platform RHIs to activate Intel Breadcrumbs
```

<a id="sym-1518662"></a>

## UE::RHICore::Intel::GPUCrashDumps::OnGPUCrash

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 35 · prototype

```
bool UE::RHICore::Intel::GPUCrashDumps::OnGPUCrash()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518468)

Комментарий исходника

```

Called by platform RHIs when a GPU crash is detected.
Waits for for the processing to finish.
```

<a id="sym-1518663"></a>

## UE::RHICore::Intel::GPUCrashDumps::FMarker::FMarker

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 53 · function

```
UE::RHICore::Intel::GPUCrashDumps::FMarker::FMarker(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 53–65

```
55 Ветка препроцессора — #if INTEL_BREADCRUMBS_USE_BREADCRUMB_PTRS
57   Записывает в Ptr значение Breadcrumb ? Breadcrumb : FRHIBreadcrumbNode::Sentinel
58   Записывает в Size значение sizeof( FRHIBreadcrumbNode* )
59   Ветка препроцессора — #else
61     Объявляет — TCHAR const* NameStr = Breadcrumb ? Breadcrumb->GetTCHAR(Buffer) : RootNodeName;
62     Записывает в Ptr значение NameStr
63     Записывает в Size значение (FCString::Strlen(NameStr) + 1) * sizeof(TCHAR)
```

<a id="sym-1518664"></a>

## UE::RHICore::Intel::GPUCrashDumps::FMarker::operator bool

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 67 · function

```
UE::RHICore::Intel::GPUCrashDumps::FMarker::operator bool() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

Границы Ctags · строки 67–67

```
67 Возвращает Ptr != nullptr
```

<a id="sym-1518665"></a>

## UE::RHICore::Intel::GPUCrashDumps::FMarker::GetPtr

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 69 · function

```
void * UE::RHICore::Intel::GPUCrashDumps::FMarker::GetPtr() const
```

AST · строки 69–69

```
69 Возвращает const_cast<void*>(Ptr)
```

<a id="sym-1518666"></a>

## UE::RHICore::Intel::GPUCrashDumps::FMarker::GetSize

Source/Runtime/RHICore/Public/RHICoreIntelBreadcrumbs.h, строка 70 · function

```
uint32 UE::RHICore::Intel::GPUCrashDumps::FMarker::GetSize() const
```

AST · строки 70–70

```
70 Возвращает Size
```

<a id="sym-1518667"></a>

## UE::RHICore::Nvidia::Aftermath::IsEnabled

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 17 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::IsEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518470)

<a id="sym-1518668"></a>

## UE::RHICore::Nvidia::Aftermath::IsShaderRegistrationEnabled

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 18 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::IsShaderRegistrationEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518471)

<a id="sym-1518669"></a>

## UE::RHICore::Nvidia::Aftermath::IsResourceTrackingEnabled

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 19 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::IsResourceTrackingEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518472)

<a id="sym-1518670"></a>

## UE::RHICore::Nvidia::Aftermath::AreMarkersEnabled

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 20 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::AreMarkersEnabled()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518473)

<a id="sym-1518671"></a>

## UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 25 · prototype

```
void UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518479)

Комментарий исходника

```

Called by platform RHIs to activate Aftermath.
```

<a id="sym-1518672"></a>

## UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 30 · prototype

```
void UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback(FAssociateShadersFunc ShaderAssociateFunc={})
```

[Разбор связанной реализации](symbols-1519.md#sym-1518478)

Комментарий исходника

```

Called by the crash handler to associate shaders after a GPU fault
```

<a id="sym-1518673"></a>

## UE::RHICore::Nvidia::Aftermath::InitializeDevice

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 36 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::InitializeDevice(TFunctionRef<uint32 (uint32 AftermathFeatureFlags)> InitCallback)
```

Комментарий исходника

```

Called by platform RHIs after device creation.
InitCallback should return an Aftermath result value.
```

<a id="sym-1518674"></a>

## UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 46 · prototype

```
FShaderHash UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary(const void * ShaderBinary,uint32 ByteSize,const FStringView & DebugName=nullptr)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518489)

Комментарий исходника

```

Register a new shader binary with Aftermath, must be valid.
Returns the internal shader hash, must be deregistered with DeregisterShaderBinary
```

<a id="sym-1518675"></a>

## UE::RHICore::Nvidia::Aftermath::DeregisterShaderBinary

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 52 · prototype

```
void UE::RHICore::Nvidia::Aftermath::DeregisterShaderBinary(FShaderHash Hash)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518490)

Комментарий исходника

```

Deregister a shader binary from its hash. Will not release it immediately,
but instead enqueue it for later eviction once the GPU work is done.
```

<a id="sym-1518676"></a>

## UE::RHICore::Nvidia::Aftermath::OnGPUCrash

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 65 · prototype

```
bool UE::RHICore::Nvidia::Aftermath::OnGPUCrash(TArray<FCrashResult> & OutResults)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518491)

Комментарий исходника

```

Called by platform RHIs when a GPU crash is detected.
Waits for Aftermath to finish crash dump processing, then returns the result.
```

<a id="sym-1518677"></a>

## UE::RHICore::Nvidia::Aftermath::FMarker::FMarker

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 79 · function

```
UE::RHICore::Nvidia::Aftermath::FMarker::FMarker(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 79–87

```
81 Если (!AreMarkersEnabled())
82   Завершает вызов без значения
86 Записывает в Ptr значение Breadcrumb ? Breadcrumb : FRHIBreadcrumbNode::Sentinel
```

<a id="sym-1518678"></a>

## UE::RHICore::Nvidia::Aftermath::FMarker::operator bool

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 89 · function

```
UE::RHICore::Nvidia::Aftermath::FMarker::operator bool() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

Границы Ctags · строки 89–89

```
89 Возвращает Ptr != nullptr
```

<a id="sym-1518679"></a>

## UE::RHICore::Nvidia::Aftermath::FMarker::GetPtr

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 91 · function

```
void * UE::RHICore::Nvidia::Aftermath::FMarker::GetPtr() const
```

AST · строки 91–91

```
91 Возвращает const_cast<void*>(Ptr)
```

<a id="sym-1518680"></a>

## UE::RHICore::Nvidia::Aftermath::FMarker::GetSize

Source/Runtime/RHICore/Public/RHICoreNvidiaAftermath.h, строка 92 · function

```
uint32 UE::RHICore::Nvidia::Aftermath::FMarker::GetSize() const
```

AST · строки 92–92

```
92 Возвращает Size
```

<a id="sym-1518681"></a>

## UE::RHICore::ValidateStaticUniformBuffer

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 19 · prototype

```
void UE::RHICore::ValidateStaticUniformBuffer(FRHIUniformBuffer * UniformBuffer,FUniformBufferStaticSlot Slot,uint32 ExpectedHash)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518494)

Комментарий исходника

```
Validates that the uniform buffer at the requested static slot.
```

<a id="sym-1518682"></a>

## UE::RHICore::SetupShaderCodeValidationData

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 20 · prototype

```
void UE::RHICore::SetupShaderCodeValidationData(FRHIShader * RHIShader,class FShaderCodeReader & ShaderCodeReader)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518495)

<a id="sym-1518683"></a>

## UE::RHICore::SetupShaderDiagnosticData

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 21 · prototype

```
void UE::RHICore::SetupShaderDiagnosticData(FRHIShader * RHIShader,class FShaderCodeReader & ShaderCodeReader)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518498)

<a id="sym-1518684"></a>

## UE::RHICore::RegisterDiagnosticMessages

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 22 · prototype

```
void UE::RHICore::RegisterDiagnosticMessages(const TArray<FShaderDiagnosticData> & In)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518499)

<a id="sym-1518685"></a>

## UE::RHICore::GetDiagnosticMessage

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 23 · prototype

```
const FString * UE::RHICore::GetDiagnosticMessage(uint32 MessageID)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518500)

<a id="sym-1518686"></a>

## UE::RHICore::DispatchShaderBundleEmulation

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 27 · prototype

```
void UE::RHICore::DispatchShaderBundleEmulation(FRHIComputeCommandList & InRHICmdList,FRHIShaderBundle * ShaderBundle,FRHIBuffer * ArgumentBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518496)

<a id="sym-1518687"></a>

## UE::RHICore::DispatchShaderBundleEmulation

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 35 · prototype

```
void UE::RHICore::DispatchShaderBundleEmulation(FRHICommandList & InRHICmdList,FRHIShaderBundle * ShaderBundle,FRHIBuffer * ArgumentBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518497)

<a id="sym-1518688"></a>

## UE::RHICore::InitStaticUniformBufferSlots

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 44 · function

```
void UE::RHICore::InitStaticUniformBufferSlots(FRHIShaderData * ShaderData)
```

AST · строки 44–62

```
46 Объявляет — TArray<FUniformBufferStaticSlot>& StaticSlots = ShaderData->StaticSlots;
47 Объявляет — const FShaderResourceTable& ShaderResourceTable = ShaderData->GetShaderResourceTable();
49 Вызывает StaticSlots.Reserve(ShaderResourceTable.ResourceTableLayoutHashes.Num())
51 Перебор — for (uint32 LayoutHash : ShaderResourceTable.ResourceTableLayoutHashes)
53   Если (const FShaderParametersMetadata* Metadata = FindUniformBufferStructByLayoutHash(LayoutHash))
55     Вызывает StaticSlots.Add(Metadata->GetLayout().StaticSlot)
57   Иначе
59     Вызывает StaticSlots.Add(MAX_UNIFORM_BUFFER_STATIC_SLOTS)
```

<a id="sym-1518689"></a>

## UE::RHICore::ApplyStaticUniformBuffers

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 65 · function

```
void UE::RHICore::ApplyStaticUniformBuffers(const FRHIShader * Shader,const TArray<FRHIUniformBuffer * > & UniformBuffers,TApplyFunction && ApplyFunction)
```

AST · строки 65–92

```
71 Объявляет — const TArray<uint32>& LayoutHashes = Shader->GetShaderResourceTable().ResourceTableLayoutHashes;
72 Объявляет — const TArray<FUniformBufferStaticSlot>& Slots = Shader->GetStaticSlots();
74 Вызывает checkf(LayoutHashes.Num() == Slots.Num(), TEXT("Shader %s, LayoutHashes %d, Slots %d"), Shader->GetShaderName(), LayoutHashes.Num(), Slots.Num())
77 Цикл — for (int32 BufferIndex = 0; BufferIndex < Slots.Num(); ++BufferIndex)
79   Объявляет — const FUniformBufferStaticSlot Slot = Slots[BufferIndex];
81   Если (IsUniformBufferStaticSlotValid(Slot))
83     Объявляет — FRHIUniformBuffer* Buffer = UniformBuffers[Slot];
84     Вызывает ValidateStaticUniformBuffer(Buffer, Slot, LayoutHashes[BufferIndex])
86     Если (Buffer)
88       Вызывает ApplyFunction(BufferIndex, Buffer)
```

<a id="sym-1518690"></a>

## UE::RHICore::ApplyStaticUniformBuffers

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 95 · function

```
void UE::RHICore::ApplyStaticUniformBuffers(TRHIContext * CommandContext,const TRHIShader * Shader,const TArray<FRHIUniformBuffer * > & UniformBuffers)
```

AST · строки 95–105

```
100 Вызывает ApplyStaticUniformBuffers(Shader, UniformBuffers, [CommandContext, Shader](int32 BufferIndex, FRHIUniformBuffer* Buffer) { CommandContext->RHISetShaderUniformBuffer(Shader, BufferIndex, Buffer); })
```

<a id="sym-1518691"></a>

## UE::RHICore::ApplyStaticUniformBuffers::__anon6b65cd3a0102

Source/Runtime/RHICore/Public/RHICoreShader.h, строка 102 · function

```
UE::RHICore::ApplyStaticUniformBuffers::__anon6b65cd3a0102(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [CommandContext, Shader]
103 Вызывает CommandContext->RHISetShaderUniformBuffer(Shader, BufferIndex, Buffer)
```

<a id="sym-1518692"></a>

## ComputeHash

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 15 · function

```
uint64 ComputeHash(const FRHITextureCreateInfo & InCreateInfo,uint64 HeapOffset)
```

AST · строки 15–22

```
18 Объявляет — FRHITextureCreateInfo NewInfo;
19 Вызывает FPlatformMemory::Memzero(&NewInfo, sizeof(FRHITextureCreateInfo))
20 Записывает в NewInfo значение InCreateInfo
21 Возвращает CityHash64WithSeed((const char*)&NewInfo, sizeof(FRHITextureCreateInfo), HeapOffset)
```

<a id="sym-1518693"></a>

## ComputeHash

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 24 · function

```
uint64 ComputeHash(const FRHITextureCreateInfo & InCreateInfo)
```

AST · строки 24–31

```
27 Объявляет — FRHITextureCreateInfo NewInfo;
28 Вызывает FPlatformMemory::Memzero(&NewInfo, sizeof(FRHITextureCreateInfo))
29 Записывает в NewInfo значение InCreateInfo
30 Возвращает CityHash64((const char*)&NewInfo, sizeof(FRHITextureCreateInfo))
```

<a id="sym-1518694"></a>

## ComputeHash

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 33 · function

```
uint64 ComputeHash(const FRHIBufferCreateInfo & InCreateInfo,uint64 HeapOffset)
```

AST · строки 33–40

```
36 Объявляет — FRHIBufferCreateInfo NewInfo;
37 Вызывает FPlatformMemory::Memzero(&NewInfo, sizeof(NewInfo))
38 Записывает в NewInfo значение InCreateInfo
39 Возвращает CityHash64WithSeed(reinterpret_cast<const char*>(&NewInfo), sizeof(NewInfo), HeapOffset)
```

<a id="sym-1518695"></a>

## ComputeHash

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 42 · function

```
uint64 ComputeHash(const FRHIBufferCreateInfo & InCreateInfo)
```

AST · строки 42–49

```
45 Объявляет — FRHIBufferCreateInfo NewInfo;
46 Вызывает FPlatformMemory::Memzero(&NewInfo, sizeof(NewInfo))
47 Записывает в NewInfo значение InCreateInfo
48 Возвращает CityHash64(reinterpret_cast<const char*>(&NewInfo), sizeof(NewInfo))
```

<a id="sym-1518696"></a>

## FRHITransientResourceStats::FRHITransientResourceStats

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 54 · prototype

```
FRHITransientResourceStats::FRHITransientResourceStats()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518697"></a>

## FRHITransientResourceStats::Add

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 56 · function

```
void FRHITransientResourceStats::Add(const FRHITransientResourceStats & Other)
```

AST · строки 56–62

```
58 Обновляет AllocatedSize операцией += с Other.AllocatedSize
59 Обновляет AllocationCount операцией += с Other.AllocationCount
60 Обновляет DeallocationCount операцией += с Other.DeallocationCount
61 Обновляет CreateCount операцией += с Other.CreateCount
```

<a id="sym-1518698"></a>

## FRHITransientResourceStats::Allocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 64 · function

```
void FRHITransientResourceStats::Allocate(uint64 Size)
```

AST · строки 64–68

```
66 Операция — AllocationCount++
67 Обновляет AllocatedSize операцией += с Size
```

<a id="sym-1518699"></a>

## FRHITransientResourceStats::Deallocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 70 · function

```
void FRHITransientResourceStats::Deallocate(uint64 Size)
```

AST · строки 70–73

```
72 Операция — DeallocationCount++
```

<a id="sym-1518700"></a>

## FRHITransientMemoryStats::FRHITransientMemoryStats

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 92 · prototype

```
FRHITransientMemoryStats::FRHITransientMemoryStats()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518701"></a>

## FRHITransientMemoryStats::Accumulate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 94 · function

```
void FRHITransientMemoryStats::Accumulate(const FRHITransientMemoryStats & Other)
```

AST · строки 94–99

```
96 Вызывает Textures.Add(Other.Textures)
97 Вызывает Buffers.Add(Other.Buffers)
98 Записывает в AliasedSize значение FMath::Max(AliasedSize, Other.AliasedSize)
```

<a id="sym-1518702"></a>

## FRHITransientMemoryStats::AllocateTexture

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 101 · function

```
void FRHITransientMemoryStats::AllocateTexture(uint64 Size)
```

AST · строки 101–106

```
103 Вызывает Textures.Allocate(Size)
104 Обновляет AliasedSizeCurrent операцией += с Size
105 Записывает в AliasedSize значение FMath::Max(AliasedSize, AliasedSizeCurrent)
```

<a id="sym-1518703"></a>

## FRHITransientMemoryStats::DeallocateTexture

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 108 · function

```
void FRHITransientMemoryStats::DeallocateTexture(uint64 Size)
```

AST · строки 108–112

```
110 Вызывает Textures.Deallocate(Size)
111 Обновляет AliasedSizeCurrent операцией -= с Size
```

<a id="sym-1518704"></a>

## FRHITransientMemoryStats::AllocateBuffer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 114 · function

```
void FRHITransientMemoryStats::AllocateBuffer(uint64 Size)
```

AST · строки 114–119

```
116 Вызывает Buffers.Allocate(Size)
117 Обновляет AliasedSizeCurrent операцией += с Size
118 Записывает в AliasedSize значение FMath::Max(AliasedSize, AliasedSizeCurrent)
```

<a id="sym-1518705"></a>

## FRHITransientMemoryStats::DeallocateBuffer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 121 · function

```
void FRHITransientMemoryStats::DeallocateBuffer(uint64 Size)
```

AST · строки 121–125

```
123 Вызывает Buffers.Deallocate(Size)
124 Обновляет AliasedSizeCurrent операцией -= с Size
```

<a id="sym-1518706"></a>

## FRHITransientMemoryStats::Reset

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 127 · function

```
void FRHITransientMemoryStats::Reset()
```

AST · строки 127–132

```
129 Записывает в Textures значение {}
130 Записывает в Buffers значение {}
131 Записывает в AliasedSize значение AliasedSizeCurrent
```

<a id="sym-1518707"></a>

## FRHITransientMemoryStats::Submit

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 134 · prototype

```
void FRHITransientMemoryStats::Submit(uint64 TotalMemoryCapacity)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518510)

<a id="sym-1518708"></a>

## FRHITransientMemoryStats::HasDeallocations

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 136 · function

```
bool FRHITransientMemoryStats::HasDeallocations() const
```

AST · строки 136–136

```
136 Возвращает Textures.DeallocationCount > 0 || Buffers.DeallocationCount > 0
```

<a id="sym-1518709"></a>

## TRHITransientResourceCache::TRHITransientResourceCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 161 · function

```
TRHITransientResourceCache::TRHITransientResourceCache(uint32 InCapacity=kDefaultCapacity,uint32 InGarbageCollectLatency=kDefaultGarbageCollectLatency)
```

AST · строки 161–171

```
164 Инициализирует — : GarbageCollectLatency(InGarbageCollectLatency) , Capacity(InCapacity)
167 Если (Capacity != kInfinity)
169   Вызывает Cache.Reserve(Capacity)
```

<a id="sym-1518710"></a>

## TRHITransientResourceCache::~TRHITransientResourceCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 173 · function

```
TRHITransientResourceCache::~TRHITransientResourceCache()
```

AST · строки 173–184

```
175 Перебор — for (const FCacheItem& Item : Cache)
177   Операция — delete Item.Resource
180 Перебор — for (TransientResourceType* Resource : Allocated)
182   Операция — delete Resource
```

<a id="sym-1518711"></a>

## TRHITransientResourceCache::Acquire

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 187 · function

```
TransientResourceType * TRHITransientResourceCache::Acquire(uint64 Hash,CreateFunctionType CreateFunction)
```

AST · строки 187–208

```
189 Цикл — for (int32 Index = 0; Index < Cache.Num(); ++Index)
191   Объявляет — const FCacheItem& CacheItem = Cache[Index];
193   Если (CacheItem.Hash == Hash)
195     Объявляет — TransientResourceType* Resource = CacheItem.Resource;
196     Вызывает Cache.RemoveAtSwap(Index, EAllowShrinking::No)
197     Вызывает Allocated.Emplace(Resource)
198     Операция — HitCount++
199     Возвращает Resource
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreatePlacedResource)
204 Объявляет — TransientResourceType* Resource = CreateFunction(Hash);
205 Вызывает Allocated.Emplace(Resource)
206 Операция — MissCount++
207 Возвращает Resource
```

<a id="sym-1518712"></a>

## TRHITransientResourceCache::Forfeit

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 211 · function

```
void TRHITransientResourceCache::Forfeit(uint64 CurrentFrameIndex,ReleaseFunctionType ReleaseFunction)
```

AST · строки 211–238

```
213 Объявляет — const int32 FirstForfeitIndex = Algo::Partition(Allocated.GetData(), Allocated.Num(), [](const FRHITransientResource* Resource) { return Resource->IsAcquired(); });
214 Объявляет — const auto ResourcesToForfeit = MakeArrayView(Allocated.GetData() + FirstForfeitIndex, Allocated.Num() - FirstForfeitIndex);
216 Перебор — for (TransientResourceType* Resource : ResourcesToForfeit)
218   Вызывает Cache.Emplace(Resource, Resource->GetHash(), CurrentFrameIndex)
221 Вызывает Allocated.SetNum(FirstForfeitIndex, EAllowShrinking::No)
223 Вызывает Algo::Sort(Cache, [](const FCacheItem& LHS, const FCacheItem& RHS) { return LHS.LastUsedFrame > RHS.LastUsedFrame; })
228 Цикл с условием — while (uint32(Cache.Num()) > Capacity)
230   Если (!TryReleaseItem(CurrentFrameIndex, ReleaseFunction))
232     Выходит из ближайшего цикла или switch — break;
236 Записывает в HitCount значение 0
237 Записывает в MissCount значение 0
```

<a id="sym-1518713"></a>

## TRHITransientResourceCache::Forfeit::__anon82d38e040102

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 213 · function

```
TRHITransientResourceCache::Forfeit::__anon82d38e040102(const FRHITransientResource* Resource)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает Resource->IsAcquired()
```

<a id="sym-1518714"></a>

## TRHITransientResourceCache::Forfeit::__anon82d38e040202

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 224 · function

```
TRHITransientResourceCache::Forfeit::__anon82d38e040202(const FCacheItem& LHS, const FCacheItem& RHS)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — []
225 Возвращает LHS.LastUsedFrame > RHS.LastUsedFrame
```

<a id="sym-1518715"></a>

## TRHITransientResourceCache::Forfeit

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 240 · function

```
void TRHITransientResourceCache::Forfeit(uint64 CurrentFrameIndex)
```

AST · строки 240–243

```
242 Вызывает Forfeit(CurrentFrameIndex, [](TransientResourceType*) {})
```

<a id="sym-1518716"></a>

## TRHITransientResourceCache::Forfeit::__anon82d38e040302

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 242 · function

```
TRHITransientResourceCache::Forfeit::__anon82d38e040302(TransientResourceType*)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Пустое тело функции.
```

<a id="sym-1518717"></a>

## TRHITransientResourceCache::GetAllocated

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 245 · function

```
TConstArrayView<TransientResourceType * > TRHITransientResourceCache::GetAllocated() const
```

AST · строки 245–245

```
245 Возвращает Allocated
```

<a id="sym-1518718"></a>

## TRHITransientResourceCache::GetAllocatedCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 247 · function

```
uint32 TRHITransientResourceCache::GetAllocatedCount() const
```

Возвращает результат Allocated.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает Allocated.Num()
```

<a id="sym-1518719"></a>

## TRHITransientResourceCache::GetSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 249 · function

```
uint32 TRHITransientResourceCache::GetSize() const
```

Возвращает результат Cache.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает Cache.Num()
```

<a id="sym-1518720"></a>

## TRHITransientResourceCache::GetCapacity

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 251 · function

```
uint32 TRHITransientResourceCache::GetCapacity() const
```

AST · строки 251–251

```
251 Возвращает Capacity
```

<a id="sym-1518721"></a>

## TRHITransientResourceCache::GetHitCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 253 · function

```
uint32 TRHITransientResourceCache::GetHitCount() const
```

AST · строки 253–253

```
253 Возвращает HitCount
```

<a id="sym-1518722"></a>

## TRHITransientResourceCache::GetMissCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 255 · function

```
uint32 TRHITransientResourceCache::GetMissCount() const
```

AST · строки 255–255

```
255 Возвращает MissCount
```

<a id="sym-1518723"></a>

## TRHITransientResourceCache::GetHitPercentage

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 257 · function

```
float TRHITransientResourceCache::GetHitPercentage() const
```

AST · строки 257–257

```
257 Возвращает (float)HitCount / (float)(HitCount + MissCount)
```

<a id="sym-1518724"></a>

## TRHITransientResourceCache::TryReleaseItem

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 261 · function

```
bool TRHITransientResourceCache::TryReleaseItem(uint64 CurrentFrameIndex,ReleaseFunctionType ReleaseFunction)
```

AST · строки 261–274

```
263 Объявляет — const FCacheItem& Item = Cache.Top();
265 Если (Item.LastUsedFrame + GarbageCollectLatency <= CurrentFrameIndex)
267   Вызывает ReleaseFunction(Item.Resource)
268   Операция — delete Item.Resource
269   Вызывает Cache.Pop()
270   Возвращает true
273 Возвращает false
```

<a id="sym-1518725"></a>

## TRHITransientResourceCache::FCacheItem::FCacheItem

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 278 · function

```
TRHITransientResourceCache::FCacheItem::FCacheItem(TransientResourceType * InResource,uint64 InHash,uint64 InLastUsedFrame)
```

AST · строки 278–282

```
279 Инициализирует — : Resource(InResource) , Hash(InHash) , LastUsedFrame(InLastUsedFrame)
282 Пустое тело функции.
```

<a id="sym-1518726"></a>

## IRHITransientMemoryCache::~IRHITransientMemoryCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 303 · prototype

```
IRHITransientMemoryCache::~IRHITransientMemoryCache()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518727"></a>

## IRHITransientMemoryCache::GarbageCollect

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 305 · prototype

```
void IRHITransientMemoryCache::GarbageCollect()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518728"></a>

## FRHITransientHeapAllocator::FAliasingOverlap::FAliasingOverlap

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 321 · prototype

```
FRHITransientHeapAllocator::FAliasingOverlap::FAliasingOverlap()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518729"></a>

## FRHITransientHeapAllocator::FAliasingOverlap::FAliasingOverlap

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 322 · function

```
FRHITransientHeapAllocator::FAliasingOverlap::FAliasingOverlap(FRHITransientResource * InResource,uint32 InAcquireFence)
```

AST · строки 322–325

```
323 Инициализирует — : Resource(InResource) , AcquireFence(InAcquireFence)
325 Пустое тело функции.
```

<a id="sym-1518730"></a>

## FRHITransientHeapAllocator::FRHITransientHeapAllocator

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 331 · prototype

```
FRHITransientHeapAllocator::FRHITransientHeapAllocator(uint64 Capacity,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518511)

<a id="sym-1518731"></a>

## FRHITransientHeapAllocator::Allocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 333 · prototype

```
FRHITransientHeapAllocation FRHITransientHeapAllocator::Allocate(const FRHITransientAllocationFences & Fences,uint64 Size,uint32 Alignment,TArray<FAliasingOverlap> & OutAliasingOverlaps)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518512)

<a id="sym-1518732"></a>

## FRHITransientHeapAllocator::Deallocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 335 · prototype

```
void FRHITransientHeapAllocator::Deallocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518514)

<a id="sym-1518733"></a>

## FRHITransientHeapAllocator::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 337 · prototype

```
void FRHITransientHeapAllocator::Flush()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518515)

<a id="sym-1518734"></a>

## FRHITransientHeapAllocator::SetGpuVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 339 · function

```
void FRHITransientHeapAllocator::SetGpuVirtualAddress(uint64 InGpuVirtualAddress)
```

Выполняет присваивание GpuVirtualAddress из InGpuVirtualAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в GpuVirtualAddress значение InGpuVirtualAddress
```

<a id="sym-1518735"></a>

## FRHITransientHeapAllocator::GetGpuVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 344 · function

```
uint64 FRHITransientHeapAllocator::GetGpuVirtualAddress() const
```

AST · строки 344–344

```
344 Возвращает GpuVirtualAddress
```

<a id="sym-1518736"></a>

## FRHITransientHeapAllocator::GetCapacity

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 345 · function

```
uint64 FRHITransientHeapAllocator::GetCapacity() const
```

AST · строки 345–345

```
345 Возвращает Capacity
```

<a id="sym-1518737"></a>

## FRHITransientHeapAllocator::GetUsedSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 346 · function

```
uint64 FRHITransientHeapAllocator::GetUsedSize() const
```

AST · строки 346–346

```
346 Возвращает UsedSize
```

<a id="sym-1518738"></a>

## FRHITransientHeapAllocator::GetFreeSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 347 · function

```
uint64 FRHITransientHeapAllocator::GetFreeSize() const
```

AST · строки 347–347

```
347 Возвращает Capacity - UsedSize
```

<a id="sym-1518739"></a>

## FRHITransientHeapAllocator::GetAlignmentWaste

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 348 · function

```
uint64 FRHITransientHeapAllocator::GetAlignmentWaste() const
```

AST · строки 348–348

```
348 Возвращает AlignmentWaste
```

<a id="sym-1518740"></a>

## FRHITransientHeapAllocator::GetAllocationCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 349 · function

```
uint32 FRHITransientHeapAllocator::GetAllocationCount() const
```

AST · строки 349–349

```
349 Возвращает AllocationCount
```

<a id="sym-1518741"></a>

## FRHITransientHeapAllocator::IsFull

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 351 · function

```
bool FRHITransientHeapAllocator::IsFull() const
```

Результат определяет оператор == для левого операнда UsedSize и правого операнда Capacity.

AST · строки 351–351

```
351 Возвращает UsedSize == Capacity
```

<a id="sym-1518742"></a>

## FRHITransientHeapAllocator::IsEmpty

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 352 · function

```
bool FRHITransientHeapAllocator::IsEmpty() const
```

Результат определяет оператор == для левого операнда UsedSize и правого операнда 0.

AST · строки 352–352

```
352 Возвращает UsedSize == 0
```

<a id="sym-1518743"></a>

## FRHITransientHeapAllocator::FRange::GetStart

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 367 · function

```
uint64 FRHITransientHeapAllocator::FRange::GetStart() const
```

AST · строки 367–367

```
367 Возвращает Offset
```

<a id="sym-1518744"></a>

## FRHITransientHeapAllocator::FRange::GetEnd

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 368 · function

```
uint64 FRHITransientHeapAllocator::FRange::GetEnd() const
```

AST · строки 368–368

```
368 Возвращает Size + Offset
```

<a id="sym-1518745"></a>

## FRHITransientHeapAllocator::GetFirstFreeRangeHandle

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 371 · function

```
FRangeHandle FRHITransientHeapAllocator::GetFirstFreeRangeHandle()
```

AST · строки 371–374

```
373 Возвращает Ranges[HeadHandle].NextFreeHandle
```

<a id="sym-1518746"></a>

## FRHITransientHeapAllocator::CreateRange

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 376 · function

```
FRangeHandle FRHITransientHeapAllocator::CreateRange()
```

AST · строки 376–384

```
378 Если (!RangeFreeList.IsEmpty())
380   Возвращает RangeFreeList.Pop()
382 Вызывает Ranges.Emplace()
383 Возвращает FRangeHandle(Ranges.Num() - 1)
```

<a id="sym-1518747"></a>

## FRHITransientHeapAllocator::InsertRange

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 386 · function

```
FRangeHandle FRHITransientHeapAllocator::InsertRange(FRangeHandle PreviousHandle,FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint64 Offset,uint64 Size)
```

AST · строки 386–401

```
388 Объявляет — FRangeHandle Handle = CreateRange();
390 Объявляет — FRange& CurrentRange = Ranges[Handle];
391 Записывает в CurrentRange.Resource значение Resource
392 Записывает в CurrentRange.Fences значение Fences
393 Записывает в CurrentRange.Offset значение Offset
394 Записывает в CurrentRange.Size значение Size
396 Объявляет — FRange& PreviousRange = Ranges[PreviousHandle];
397 Записывает в CurrentRange.NextFreeHandle значение PreviousRange.NextFreeHandle
398 Записывает в PreviousRange.NextFreeHandle значение Handle
400 Возвращает Handle
```

<a id="sym-1518748"></a>

## FRHITransientHeapAllocator::RemoveRange

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 403 · function

```
FRangeHandle FRHITransientHeapAllocator::RemoveRange(FRangeHandle PreviousHandle,FRangeHandle CurrentHandle)
```

AST · строки 403–417

```
405 Объявляет — FRange& PreviousRange = Ranges[PreviousHandle];
406 Объявляет — FRange& CurrentRange = Ranges[CurrentHandle];
408 Объявляет — FRangeHandle NextCurrentHandle = CurrentRange.NextFreeHandle;
410 Вызывает check(PreviousRange.NextFreeHandle == CurrentHandle)
411 Записывает в PreviousRange.NextFreeHandle значение CurrentRange.NextFreeHandle
412 Записывает в CurrentRange.NextFreeHandle значение InvalidRangeHandle
413 Записывает в CurrentRange.Resource значение nullptr
415 Вызывает RangeFreeList.Add(CurrentHandle)
416 Возвращает NextCurrentHandle
```

<a id="sym-1518749"></a>

## FRHITransientHeapAllocator::Validate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 426 · prototype

```
void FRHITransientHeapAllocator::Validate()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518516)

<a id="sym-1518750"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 460 · prototype

```
ENUM_CLASS_FLAGS(ERHITransientHeapFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1518751"></a>

## FRHITransientHeap::FResourceInitializer::FResourceInitializer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 489 · function

```
FRHITransientHeap::FResourceInitializer::FResourceInitializer(const FRHITransientHeapAllocation & InAllocation,uint64 InHash)
```

AST · строки 489–493

```
490 Инициализирует — : Heap(*InAllocation.Heap) , Allocation(InAllocation) , Hash(InHash)
493 Пустое тело функции.
```

<a id="sym-1518752"></a>

## FRHITransientHeap::FRHITransientHeap

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 508 · function

```
FRHITransientHeap::FRHITransientHeap(const FInitializer & InInitializer)
```

AST · строки 508–516

```
509 Инициализирует — : Initializer(InInitializer) , Allocator(InInitializer.Size, InInitializer.Alignment) , AlignmentLog2(FPlatformMath::CeilLogTwo64(InInitializer.Alignment)) , Textures(InInitializer.TextureCacheSize) , Buffers(InInitializer.BufferCacheSize)
515 Вызывает check(1ull << AlignmentLog2 == InInitializer.Alignment)
```

<a id="sym-1518753"></a>

## FRHITransientHeap::~FRHITransientHeap

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 518 · prototype

```
FRHITransientHeap::~FRHITransientHeap()
```

Явное объявление · строки 518–518

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518754"></a>

## FRHITransientHeap::CreateTexture

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 520 · prototype

```
FRHITransientTexture * FRHITransientHeap::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 CurrentAllocatorCycle,uint64 TextureSize,uint32 TextureAlignment,FCreateTextureFunction CreateTextureFunction)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518517)

<a id="sym-1518755"></a>

## FRHITransientHeap::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 529 · prototype

```
void FRHITransientHeap::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518519)

<a id="sym-1518756"></a>

## FRHITransientHeap::CreateBuffer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 531 · prototype

```
FRHITransientBuffer * FRHITransientHeap::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 CurrentAllocatorCycle,uint64 BufferSize,uint32 BufferAlignment,FCreateBufferFunction CreateBufferFunction)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518520)

<a id="sym-1518757"></a>

## FRHITransientHeap::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 540 · prototype

```
void FRHITransientHeap::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518522)

<a id="sym-1518758"></a>

## FRHITransientHeap::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 542 · prototype

```
void FRHITransientHeap::Flush(uint64 CurrentAllocatorCycle,FRHITransientMemoryStats & OutMemoryStats,FRHITransientAllocationStats * OutAllocationStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518525)

<a id="sym-1518759"></a>

## FRHITransientHeap::GetInitializer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 544 · function

```
const FInitializer & FRHITransientHeap::GetInitializer() const
```

Границы Ctags · строки 544–544

```
544 Возвращает Initializer
```

<a id="sym-1518760"></a>

## FRHITransientHeap::GetCapacity

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 546 · function

```
uint64 FRHITransientHeap::GetCapacity() const
```

Возвращает результат Allocator.GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает Allocator.GetCapacity()
```

<a id="sym-1518761"></a>

## FRHITransientHeap::GetGPUVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 548 · function

```
uint64 FRHITransientHeap::GetGPUVirtualAddress() const
```

Возвращает результат Allocator.GetGpuVirtualAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает Allocator.GetGpuVirtualAddress()
```

<a id="sym-1518762"></a>

## FRHITransientHeap::GetLastUsedGarbageCollectCycle

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 550 · function

```
uint64 FRHITransientHeap::GetLastUsedGarbageCollectCycle() const
```

AST · строки 550–550

```
550 Возвращает LastUsedGarbageCollectCycle
```

<a id="sym-1518763"></a>

## FRHITransientHeap::GetCommitSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 552 · function

```
uint64 FRHITransientHeap::GetCommitSize() const
```

AST · строки 552–552

```
552 Возвращает CommitSize
```

<a id="sym-1518764"></a>

## FRHITransientHeap::IsEmpty

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 554 · function

```
bool FRHITransientHeap::IsEmpty() const
```

Возвращает результат Allocator.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–554

```
554 Возвращает Allocator.IsEmpty()
```

<a id="sym-1518765"></a>

## FRHITransientHeap::IsFull

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 556 · function

```
bool FRHITransientHeap::IsFull() const
```

Возвращает результат Allocator.IsFull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает Allocator.IsFull()
```

<a id="sym-1518766"></a>

## FRHITransientHeap::IsCommitRequired

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 558 · function

```
bool FRHITransientHeap::IsCommitRequired() const
```

Результат определяет оператор > для левого операнда CommitSize и правого операнда 0.

AST · строки 558–558

```
558 Возвращает CommitSize > 0
```

<a id="sym-1518767"></a>

## FRHITransientHeap::IsAllocationSupported

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 560 · function

```
bool FRHITransientHeap::IsAllocationSupported(uint64 Size,ERHITransientHeapFlags Flags) const
```

AST · строки 560–563

```
562 Возвращает Size <= Allocator.GetFreeSize() && EnumHasAnyFlags(Initializer.Flags, Flags)
```

<a id="sym-1518768"></a>

## FRHITransientHeap::SetGpuVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 566 · function

```
void FRHITransientHeap::SetGpuVirtualAddress(uint64 InBaseGPUVirtualAddress)
```

Передаёт управление Allocator.SetGpuVirtualAddress с аргументами InBaseGPUVirtualAddress. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает Allocator.SetGpuVirtualAddress(InBaseGPUVirtualAddress)
```

<a id="sym-1518769"></a>

## FRHITransientHeap::AllocateMemoryInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 572 · prototype

```
void FRHITransientHeap::AllocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientHeapAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518523)

<a id="sym-1518770"></a>

## FRHITransientHeap::DeallocateMemoryInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 573 · prototype

```
void FRHITransientHeap::DeallocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518524)

<a id="sym-1518771"></a>

## FRHITransientHeapCache::FInitializer::CreateDefault

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 608 · prototype

```
FInitializer FRHITransientHeapCache::FInitializer::CreateDefault()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518527)

Комментарий исходника

```
Creates a default initializer using common RHI CVars.
```

<a id="sym-1518772"></a>

## FRHITransientHeapCache::FRHITransientHeapCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 637 · function

```
FRHITransientHeapCache::FRHITransientHeapCache(const FInitializer & InInitializer)
```

AST · строки 637–639

```
638 Инициализирует — : Initializer(InInitializer)
639 Пустое тело функции.
```

<a id="sym-1518773"></a>

## FRHITransientHeapCache::~FRHITransientHeapCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 641 · prototype

```
FRHITransientHeapCache::~FRHITransientHeapCache()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518528)

<a id="sym-1518774"></a>

## FRHITransientHeapCache::Acquire

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 643 · prototype

```
FRHITransientHeap * FRHITransientHeapCache::Acquire(uint64 FirstAllocationSize,ERHITransientHeapFlags FirstAllocationHeapFlags)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518529)

<a id="sym-1518775"></a>

## FRHITransientHeapCache::Forfeit

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 645 · prototype

```
void FRHITransientHeapCache::Forfeit(TConstArrayView<FRHITransientHeap * > Heaps)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518530)

<a id="sym-1518776"></a>

## FRHITransientHeapCache::GarbageCollect

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 647 · prototype

```
void FRHITransientHeapCache::GarbageCollect()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518531)

<a id="sym-1518777"></a>

## FRHITransientHeapCache::GetInitializer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 649 · function

```
const FInitializer & FRHITransientHeapCache::GetInitializer() const
```

Границы Ctags · строки 649–649

```
649 Возвращает Initializer
```

<a id="sym-1518778"></a>

## FRHITransientHeapCache::GetGarbageCollectCycle

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 651 · function

```
uint64 FRHITransientHeapCache::GetGarbageCollectCycle() const
```

AST · строки 651–651

```
651 Возвращает GarbageCollectCycle
```

<a id="sym-1518779"></a>

## FRHITransientHeapCache::GetHeapSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 653 · function

```
uint64 FRHITransientHeapCache::GetHeapSize(uint64 RequestedHeapSize) const
```

AST · строки 653–656

```
655 Возвращает FMath::Max(FMath::RoundUpToPowerOfTwo64(RequestedHeapSize), Initializer.MinimumHeapSize)
```

<a id="sym-1518780"></a>

## FRHITransientHeapCache::CreateHeap

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 663 · prototype

```
FRHITransientHeap * FRHITransientHeapCache::CreateHeap(const FRHITransientHeap::FInitializer & Initializer)
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518781"></a>

## FRHITransientResourceHeapAllocator::FRHITransientResourceHeapAllocator

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 682 · prototype

```
FRHITransientResourceHeapAllocator::FRHITransientResourceHeapAllocator(FRHITransientHeapCache & InHeapCache)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518532)

<a id="sym-1518782"></a>

## FRHITransientResourceHeapAllocator::~FRHITransientResourceHeapAllocator

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 683 · prototype

```
FRHITransientResourceHeapAllocator::~FRHITransientResourceHeapAllocator()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518533)

<a id="sym-1518783"></a>

## FRHITransientResourceHeapAllocator::SetCreateMode

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 686 · prototype

```
void FRHITransientResourceHeapAllocator::SetCreateMode(ERHITransientResourceCreateMode InCreateMode)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518538)

Комментарий исходника

```
Sets the create mode for allocations.
```

<a id="sym-1518784"></a>

## FRHITransientResourceHeapAllocator::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 689 · prototype

```
void FRHITransientResourceHeapAllocator::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518536)

Комментарий исходника

```
Deallocates a texture from its parent heap. Provide the current platform fence value used to update the heap.
```

<a id="sym-1518785"></a>

## FRHITransientResourceHeapAllocator::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 692 · prototype

```
void FRHITransientResourceHeapAllocator::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518537)

Комментарий исходника

```
Deallocates a buffer from its parent heap. Provide the current platform fence value used to update the heap.
```

<a id="sym-1518786"></a>

## FRHITransientResourceHeapAllocator::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 695 · prototype

```
void FRHITransientResourceHeapAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutAllocationStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518539)

Комментарий исходника

```
Called to flush any active allocations prior to rendering.
```

<a id="sym-1518787"></a>

## FRHITransientResourceHeapAllocator::GetHeaps

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 698 · function

```
TConstArrayView<FRHITransientHeap * > FRHITransientResourceHeapAllocator::GetHeaps() const
```

AST · строки 698–698

```
698 Возвращает Heaps
```

<a id="sym-1518788"></a>

## FRHITransientResourceHeapAllocator::CreateTransientResource

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 703 · function

```
TransientResourceType * FRHITransientResourceHeapAllocator::CreateTransientResource(LambdaType && Lambda,uint64 Hash,uint64 Size,const ResourceCreateInfo & CreateInfo)
```

AST · строки 703–716

```
705 Объявляет — TransientResourceType* Resource;
706 Если (CreateMode == ERHITransientResourceCreateMode::Inline)
708   Объявляет — typename TransientResourceType::FResourceTaskResult TaskResult = Lambda();
709   Записывает в Resource значение new TransientResourceType(TaskResult.Resource.GetReference(), TaskResult.GpuVirtualAddress, Hash, Size, ERHITransientAllocationType::Heap, CreateInfo)
711 Иначе
713   Записывает в Resource значение new TransientResourceType(UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Lambda), LowLevelTasks::ETaskPriority::High), Hash, Size, ERHITransientAllocationType::Heap, CreateInfo)
715 Возвращает Resource
```

<a id="sym-1518789"></a>

## FRHITransientResourceHeapAllocator::CreateTextureInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 724 · prototype

```
FRHITransientTexture * FRHITransientResourceHeapAllocator::CreateTextureInternal(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint64 TextureSize,uint32 TextureAlignment,FRHITransientHeap::FCreateTextureFunction CreateTextureFunction)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518534)

Комментарий исходника

```
Allocates a texture on a heap at a specific offset, returning a cached RHI transient texture pointer, or null
 if the allocation failed. TextureSize and TextureAlignment are platform specific and must be derived from the
 texture create info and passed in, along with a platform-specific texture creation function if no cached resource
 if found.
```

<a id="sym-1518790"></a>

## FRHITransientResourceHeapAllocator::CreateBufferInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 737 · prototype

```
FRHITransientBuffer * FRHITransientResourceHeapAllocator::CreateBufferInternal(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,uint32 BufferSize,uint32 BufferAlignment,FRHITransientHeap::FCreateBufferFunction CreateBufferFunction)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518535)

Комментарий исходника

```
Allocates a buffer on a heap at a specific offset, returning a cached RHI transient buffer pointer, or null
 if the allocation failed. BufferSize and BufferAlignment are platform specific and must be derived from the
 buffer create info and passed in, along with a platform-specific buffer creation function if no cached resource
 if found.
```

<a id="sym-1518791"></a>

## FRHITransientResourceHeapAllocator::IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 751 · prototype

```
FRHITransientResourceHeapAllocator::IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(TSet<FRHITransientResource * > ActiveResources)
```

[Одноимённые определения макроса](macros.md#macro-626)

Употребления имени в той же области · [строка 682](symbols-1519.md#sym-1518534) · [строка 732](symbols-1519.md#sym-1518535) · [строка 748](symbols-1519.md#sym-1518536) · [строка 763](symbols-1519.md#sym-1518537)

<a id="sym-1518792"></a>

## FRHITransientPageSpanAllocator::FRHITransientPageSpanAllocator

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 765 · function

```
FRHITransientPageSpanAllocator::FRHITransientPageSpanAllocator(uint32 InPageCount,uint32 InPageSize)
```

AST · строки 765–771

```
766 Инициализирует — : MaxSpanCount(InPageCount + 2) , MaxPageCount(InPageCount) , PageSize(InPageSize)
770 Вызывает Init()
```

<a id="sym-1518793"></a>

## FRHITransientPageSpanAllocator::Reset

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 773 · prototype

```
void FRHITransientPageSpanAllocator::Reset()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518542)

<a id="sym-1518794"></a>

## FRHITransientPageSpanAllocator::Allocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 775 · prototype

```
bool FRHITransientPageSpanAllocator::Allocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint32 PageCount,uint32 & NumPagesAllocated,uint32 & OutSpanIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518543)

<a id="sym-1518795"></a>

## FRHITransientPageSpanAllocator::Deallocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 777 · prototype

```
void FRHITransientPageSpanAllocator::Deallocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint32 SpanIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518544)

<a id="sym-1518796"></a>

## FRHITransientPageSpanAllocator::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 779 · prototype

```
void FRHITransientPageSpanAllocator::Flush()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518547)

<a id="sym-1518797"></a>

## FRHITransientPageSpanAllocator::GetSpanArray

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 782 · function

```
void FRHITransientPageSpanAllocator::GetSpanArray(uint32 SpanIndex,SpanArrayType & OutPageSpans) const
```

AST · строки 782–790

```
784 Вызывает check(SpanIndex != InvalidIndex)
785 Тело цикла — do
787   Вызывает OutPageSpans.Emplace(PageSpans[SpanIndex])
788   Записывает в SpanIndex значение PageSpans[SpanIndex].NextSpanIndex
785 Условие продолжения — (SpanIndex != InvalidIndex)
```

<a id="sym-1518798"></a>

## FRHITransientPageSpanAllocator::GetAllocationCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 792 · function

```
uint32 FRHITransientPageSpanAllocator::GetAllocationCount() const
```

AST · строки 792–792

```
792 Возвращает AllocationCount
```

<a id="sym-1518799"></a>

## FRHITransientPageSpanAllocator::GetFreePageCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 794 · function

```
uint32 FRHITransientPageSpanAllocator::GetFreePageCount() const
```

AST · строки 794–794

```
794 Возвращает FreePageCount
```

<a id="sym-1518800"></a>

## FRHITransientPageSpanAllocator::GetUsedSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 796 · function

```
uint64 FRHITransientPageSpanAllocator::GetUsedSize() const
```

AST · строки 796–796

```
796 Возвращает (MaxPageCount - FreePageCount) * PageSize
```

<a id="sym-1518801"></a>

## FRHITransientPageSpanAllocator::GetFreeSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 798 · function

```
uint64 FRHITransientPageSpanAllocator::GetFreeSize() const
```

AST · строки 798–798

```
798 Возвращает FreePageCount * PageSize
```

<a id="sym-1518802"></a>

## FRHITransientPageSpanAllocator::GetAllocationPageCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 800 · prototype

```
uint32 FRHITransientPageSpanAllocator::GetAllocationPageCount(uint32 SpanIndex) const
```

[Разбор связанной реализации](symbols-1519.md#sym-1518551)

<a id="sym-1518803"></a>

## FRHITransientPageSpanAllocator::GetMaxSpanCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 802 · function

```
uint32 FRHITransientPageSpanAllocator::GetMaxSpanCount() const
```

AST · строки 802–802

```
802 Возвращает MaxSpanCount
```

<a id="sym-1518804"></a>

## FRHITransientPageSpanAllocator::GetPageSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 804 · function

```
uint32 FRHITransientPageSpanAllocator::GetPageSize() const
```

AST · строки 804–804

```
804 Возвращает PageSize
```

<a id="sym-1518805"></a>

## FRHITransientPageSpanAllocator::GetCapacity

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 806 · function

```
uint64 FRHITransientPageSpanAllocator::GetCapacity() const
```

AST · строки 806–806

```
806 Возвращает MaxPageCount * PageSize
```

<a id="sym-1518806"></a>

## FRHITransientPageSpanAllocator::IsFull

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 808 · function

```
bool FRHITransientPageSpanAllocator::IsFull() const
```

Результат определяет оператор == для левого операнда FreePageCount и правого операнда 0.

AST · строки 808–808

```
808 Возвращает FreePageCount == 0
```

<a id="sym-1518807"></a>

## FRHITransientPageSpanAllocator::IsEmpty

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 810 · function

```
bool FRHITransientPageSpanAllocator::IsEmpty() const
```

Результат определяет оператор == для левого операнда AllocationCount и правого операнда 0.

AST · строки 810–810

```
810 Возвращает AllocationCount == 0
```

<a id="sym-1518808"></a>

## FRHITransientPageSpanAllocator::FPageSpan::IsLinked

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 819 · function

```
const bool FRHITransientPageSpanAllocator::FPageSpan::IsLinked()
```

AST · строки 819–819

```
819 Возвращает (NextSpanIndex != InvalidIndex || PrevSpanIndex != InvalidIndex)
```

<a id="sym-1518809"></a>

## FRHITransientPageSpanAllocator::Init

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 828 · prototype

```
void FRHITransientPageSpanAllocator::Init()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518541)

<a id="sym-1518810"></a>

## FRHITransientPageSpanAllocator::SplitSpan

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 831 · prototype

```
void FRHITransientPageSpanAllocator::SplitSpan(uint32 SpanIndex,uint32 PageCount)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518545)

Комментарий исходника

```
Splits a span into two, so that the original span has PageCount pages and the new span contains the remaining ones
```

<a id="sym-1518811"></a>

## FRHITransientPageSpanAllocator::MergeSpans

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 834 · prototype

```
void FRHITransientPageSpanAllocator::MergeSpans(uint32 SpanIndex0,uint32 SpanIndex1)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518546)

Комментарий исходника

```
Merges two spans. They must be adjacent and in the same list
```

<a id="sym-1518812"></a>

## FRHITransientPageSpanAllocator::InsertAfter

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 837 · prototype

```
void FRHITransientPageSpanAllocator::InsertAfter(uint32 InsertPosition,uint32 InsertSpanIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518548)

Комментарий исходника

```
Inserts a span after an existing span. The span to insert must be unlinked
```

<a id="sym-1518813"></a>

## FRHITransientPageSpanAllocator::InsertBefore

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 840 · prototype

```
void FRHITransientPageSpanAllocator::InsertBefore(uint32 InsertPosition,uint32 InsertSpanIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518549)

Комментарий исходника

```
Inserts a span after an existing span. The span to insert must be unlinked
```

<a id="sym-1518814"></a>

## FRHITransientPageSpanAllocator::Unlink

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 843 · prototype

```
void FRHITransientPageSpanAllocator::Unlink(uint32 SpanIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518550)

Комментарий исходника

```
Removes a span from its list, reconnecting neighbouring list elements
```

<a id="sym-1518815"></a>

## FRHITransientPageSpanAllocator::AllocSpan

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 846 · function

```
int FRHITransientPageSpanAllocator::AllocSpan()
```

AST · строки 846–852

```
848 Вызывает check(UnusedSpanListCount > 0)
849 Объявляет — uint32 SpanIndex = UnusedSpanList[UnusedSpanListCount - 1];
850 Операция — UnusedSpanListCount--
851 Возвращает SpanIndex
```

<a id="sym-1518816"></a>

## FRHITransientPageSpanAllocator::ReleaseSpan

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 855 · function

```
void FRHITransientPageSpanAllocator::ReleaseSpan(uint32 SpanIndex)
```

AST · строки 855–861

```
857 Вызывает check(!PageSpans[SpanIndex].IsLinked())
858 Записывает в UnusedSpanList[UnusedSpanListCount] значение SpanIndex
859 Операция — UnusedSpanListCount++
860 Вызывает check(UnusedSpanListCount <= MaxPageCount)
```

<a id="sym-1518817"></a>

## FRHITransientPageSpanAllocator::Validate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 863 · prototype

```
void FRHITransientPageSpanAllocator::Validate()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518552)

<a id="sym-1518818"></a>

## FRHITransientPageSpanAllocator::GetFirstSpanIndex

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 865 · function

```
uint32 FRHITransientPageSpanAllocator::GetFirstSpanIndex() const
```

AST · строки 865–868

```
867 Возвращает PageSpans[FreeSpanListHeadIndex].NextSpanIndex
```

<a id="sym-1518819"></a>

## FRHITransientPagePool::FRHITransientPagePool

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 895 · function

```
FRHITransientPagePool::FRHITransientPagePool(const FInitializer & InInitializer)
```

AST · строки 895–898

```
896 Инициализирует — : Initializer(InInitializer) , Allocator(Initializer.PageCount, Initializer.PageSize)
898 Пустое тело функции.
```

<a id="sym-1518820"></a>

## FRHITransientPagePool::~FRHITransientPagePool

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 900 · prototype

```
FRHITransientPagePool::~FRHITransientPagePool()
```

Явное объявление · строки 900–900

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518821"></a>

## FRHITransientPagePool::FAllocationContext::FAllocationContext

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 904 · function

```
FRHITransientPagePool::FAllocationContext::FAllocationContext(FRHITransientResource & InResource,const FRHITransientAllocationFences & InFences,uint32 InPageSize)
```

AST · строки 904–916

```
905 Инициализирует — : Resource(InResource) , Allocations(InResource.GetPageAllocation().PoolAllocations) , Spans(InResource.GetPageAllocation().Spans) , AllocationsBefore(Allocations) , GpuVirtualAddress(Resource.GetGpuVirtualAddress()) , Size(Align(Resource.GetSize(), InPageSize)) , Fences(InFences) , PagesRemaining(Size / InPageSize)
914 Вызывает Allocations.Reset()
915 Вызывает Spans.Reset()
```

<a id="sym-1518822"></a>

## FRHITransientPagePool::FAllocationContext::IsComplete

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 918 · function

```
bool FRHITransientPagePool::FAllocationContext::IsComplete() const
```

Результат определяет оператор == для левого операнда PagesRemaining и правого операнда 0.

AST · строки 918–918

```
918 Возвращает PagesRemaining == 0
```

<a id="sym-1518823"></a>

## FRHITransientPagePool::Allocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 937 · prototype

```
void FRHITransientPagePool::Allocate(FAllocationContext & AllocationContext)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518553)

<a id="sym-1518824"></a>

## FRHITransientPagePool::Deallocate

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 939 · function

```
void FRHITransientPagePool::Deallocate(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences,uint32 SpanIndex)
```

Передаёт управление Allocator.Deallocate с аргументами Resource, Fences, SpanIndex. Сам вызов записан как отдельная инструкция.

AST · строки 939–942

```
941 Вызывает Allocator.Deallocate(Resource, Fences, SpanIndex)
```

<a id="sym-1518825"></a>

## FRHITransientPagePool::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 944 · prototype

```
void FRHITransientPagePool::Flush(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518554)

<a id="sym-1518826"></a>

## FRHITransientPagePool::GetLastUsedGarbageCollectCycle

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 946 · function

```
uint64 FRHITransientPagePool::GetLastUsedGarbageCollectCycle() const
```

AST · строки 946–946

```
946 Возвращает LastUsedGarbageCollectCycle
```

<a id="sym-1518827"></a>

## FRHITransientPagePool::IsEmpty

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 948 · function

```
bool FRHITransientPagePool::IsEmpty() const
```

Возвращает результат Allocator.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–948

```
948 Возвращает Allocator.IsEmpty()
```

<a id="sym-1518828"></a>

## FRHITransientPagePool::IsFull

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 950 · function

```
bool FRHITransientPagePool::IsFull() const
```

Возвращает результат Allocator.IsFull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–950

```
950 Возвращает Allocator.IsFull()
```

<a id="sym-1518829"></a>

## FRHITransientPagePool::GetCapacity

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 952 · function

```
uint64 FRHITransientPagePool::GetCapacity() const
```

Возвращает результат Allocator.GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–952

```
952 Возвращает Allocator.GetCapacity()
```

<a id="sym-1518830"></a>

## FRHITransientPagePool::GetGpuVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 954 · function

```
uint64 FRHITransientPagePool::GetGpuVirtualAddress() const
```

AST · строки 954–954

```
954 Возвращает GpuVirtualAddress
```

<a id="sym-1518831"></a>

## FRHITransientPagePool::FPageMapRequest::FPageMapRequest

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 958 · prototype

```
FRHITransientPagePool::FPageMapRequest::FPageMapRequest()
```

Явное объявление · строки 958–958

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1518832"></a>

## FRHITransientPagePool::FPageMapRequest::FPageMapRequest

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 960 · function

```
FRHITransientPagePool::FPageMapRequest::FPageMapRequest(uint64 InDestinationAddress,uint64 InSourcePagePoolAddress,uint32 InSourcePageCount,uint32 InPageSpanOffset,uint32 InPageSpanCount)
```

AST · строки 960–971

```
966 Инициализирует — : DestinationAddress(InDestinationAddress) , SourcePagePoolAddress(InSourcePagePoolAddress) , SourcePageCount(InSourcePageCount) , PageSpanOffset(InPageSpanOffset) , PageSpanCount(InPageSpanCount)
971 Пустое тело функции.
```

<a id="sym-1518833"></a>

## FRHITransientPagePool::SetGpuVirtualAddress

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 983 · function

```
void FRHITransientPagePool::SetGpuVirtualAddress(uint64 InGpuVirtualAddress)
```

AST · строки 983–987

```
985 Вызывает check(InGpuVirtualAddress != 0)
986 Записывает в GpuVirtualAddress значение InGpuVirtualAddress
```

<a id="sym-1518834"></a>

## FRHITransientPagePool::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 993 · prototype

```
void FRHITransientPagePool::Flush(FRHICommandListImmediate & RHICmdList,TArray<FPageMapRequest> && InPageMapRequests,TArray<FRHITransientPageSpan> && InPageSpans)
```

Явное объявление · строки 993–993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518835"></a>

## FRHITransientPagePoolCache::FInitializer::CreateDefault

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1018 · prototype

```
FInitializer FRHITransientPagePoolCache::FInitializer::CreateDefault()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518555)

Комментарий исходника

```
Creates a default initializer using common RHI CVars.
```

<a id="sym-1518836"></a>

## FRHITransientPagePoolCache::FRHITransientPagePoolCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1041 · function

```
FRHITransientPagePoolCache::FRHITransientPagePoolCache(const FInitializer & InInitializer)
```

AST · строки 1041–1043

```
1042 Инициализирует — : Initializer(InInitializer)
1043 Пустое тело функции.
```

<a id="sym-1518837"></a>

## FRHITransientPagePoolCache::FRHITransientPagePoolCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1045 · prototype

```
FRHITransientPagePoolCache::FRHITransientPagePoolCache(const FRHITransientPagePoolCache &)
```

Явное объявление · строки 1045–1045

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518838"></a>

## FRHITransientPagePoolCache::~FRHITransientPagePoolCache

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1047 · prototype

```
FRHITransientPagePoolCache::~FRHITransientPagePoolCache()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518556)

<a id="sym-1518839"></a>

## FRHITransientPagePoolCache::Acquire

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1050 · prototype

```
FRHITransientPagePool * FRHITransientPagePoolCache::Acquire()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518557)

Комментарий исходника

```
Called by the transient allocator to acquire a page pool from the cache.
```

<a id="sym-1518840"></a>

## FRHITransientPagePoolCache::GetFastPagePool

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1053 · prototype

```
FRHITransientPagePool * FRHITransientPagePoolCache::GetFastPagePool()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518558)

Комментарий исходника

```
Called by the transient allocator to return the fast page pool if it exists.
```

<a id="sym-1518841"></a>

## FRHITransientPagePoolCache::Forfeit

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1056 · prototype

```
void FRHITransientPagePoolCache::Forfeit(TConstArrayView<FRHITransientPagePool * > PagePools)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518559)

Комментарий исходника

```
Called by the transient allocator to forfeit all acquired heaps back to the cache.
```

<a id="sym-1518842"></a>

## FRHITransientPagePoolCache::GarbageCollect

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1058 · prototype

```
void FRHITransientPagePoolCache::GarbageCollect()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518560)

<a id="sym-1518843"></a>

## FRHITransientPagePoolCache::CreateFastPagePool

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1067 · function

```
FRHITransientPagePool * FRHITransientPagePoolCache::CreateFastPagePool()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1067–1067

```
1067 Возвращает nullptr
```

<a id="sym-1518844"></a>

## FRHITransientPagePoolCache::CreatePagePool

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1070 · prototype

```
FRHITransientPagePool * FRHITransientPagePoolCache::CreatePagePool(const FRHITransientPagePool::FInitializer & Initializer)
```

Явное объявление · строки 1070–1070

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518845"></a>

## FRHITransientResourcePageAllocator::FRHITransientResourcePageAllocator

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1091 · function

```
FRHITransientResourcePageAllocator::FRHITransientResourcePageAllocator(FRHITransientPagePoolCache & InPagePoolCache)
```

AST · строки 1091–1098

```
1092 Инициализирует — : PagePoolCache(InPagePoolCache) , Textures(InPagePoolCache.Initializer.TextureCacheSize, ResourceCacheGarbageCollectionLatency) , Buffers(InPagePoolCache.Initializer.BufferCacheSize, ResourceCacheGarbageCollectionLatency) , PageSize(PagePoolCache.Initializer.PageSize)
1097 Записывает в FastPagePool значение PagePoolCache.GetFastPagePool()
```

<a id="sym-1518846"></a>

## FRHITransientResourcePageAllocator::CreateTexture

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1100 · prototype

```
FRHITransientTexture * FRHITransientResourcePageAllocator::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518561)

<a id="sym-1518847"></a>

## FRHITransientResourcePageAllocator::CreateBuffer

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1101 · prototype

```
FRHITransientBuffer * FRHITransientResourcePageAllocator::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518563)

<a id="sym-1518848"></a>

## FRHITransientResourcePageAllocator::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1102 · prototype

```
void FRHITransientResourcePageAllocator::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518567)

<a id="sym-1518849"></a>

## FRHITransientResourcePageAllocator::DeallocateMemory

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1103 · prototype

```
void FRHITransientResourcePageAllocator::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518568)

<a id="sym-1518850"></a>

## FRHITransientResourcePageAllocator::Flush

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1104 · prototype

```
void FRHITransientResourcePageAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutAllocationStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518569)

<a id="sym-1518851"></a>

## FRHITransientResourcePageAllocator::GetPageSize

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1106 · function

```
uint32 FRHITransientResourcePageAllocator::GetPageSize() const
```

AST · строки 1106–1106

```
1106 Возвращает PageSize
```

<a id="sym-1518852"></a>

## FRHITransientResourcePageAllocator::GetPagePoolCount

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1108 · function

```
uint32 FRHITransientResourcePageAllocator::GetPagePoolCount() const
```

Возвращает результат PagePools.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1108

```
1108 Возвращает PagePools.Num()
```

<a id="sym-1518853"></a>

## FRHITransientResourcePageAllocator::AllocateMemoryInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1117 · prototype

```
void FRHITransientResourcePageAllocator::AllocateMemoryInternal(FRHITransientResource * Resource,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences,bool bFastPoolRequested,float FastPoolPercentageRequested)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518565)

<a id="sym-1518854"></a>

## FRHITransientResourcePageAllocator::DeallocateMemoryInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1118 · prototype

```
void FRHITransientResourcePageAllocator::DeallocateMemoryInternal(FRHITransientResource * Resource,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518566)

<a id="sym-1518855"></a>

## FRHITransientResourcePageAllocator::CreateTextureInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1123 · prototype

```
FRHITransientTexture * FRHITransientResourcePageAllocator::CreateTextureInternal(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,uint64 Hash)
```

Явное объявление · строки 1123–1123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518856"></a>

## FRHITransientResourcePageAllocator::CreateBufferInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1128 · prototype

```
FRHITransientBuffer * FRHITransientResourcePageAllocator::CreateBufferInternal(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,uint64 Hash)
```

Явное объявление · строки 1128–1128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518857"></a>

## FRHITransientResourcePageAllocator::ReleaseTextureInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1133 · prototype

```
void FRHITransientResourcePageAllocator::ReleaseTextureInternal(FRHITransientTexture * Texture)
```

Явное объявление · строки 1133–1133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518858"></a>

## FRHITransientResourcePageAllocator::ReleaseBufferInternal

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1134 · prototype

```
void FRHITransientResourcePageAllocator::ReleaseBufferInternal(FRHITransientBuffer * Buffer)
```

Явное объявление · строки 1134–1134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518859"></a>

## FRHITransientResourcePageAllocator::EnumeratePageSpans

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1139 · function

```
void FRHITransientResourcePageAllocator::EnumeratePageSpans(const FRHITransientResource * Resource,FunctionType Function) const
```

AST · строки 1139–1150

```
1141 Объявляет — const FRHITransientPageAllocation& PageAllocation = Resource->GetPageAllocation();
1143 Перебор — for (const FRHITransientPagePoolAllocation& PoolAllocation : PageAllocation.PoolAllocations)
1145   Цикл — for (uint32 Index = PoolAllocation.SpanOffsetMin; Index < PoolAllocation.SpanOffsetMax; ++Index)
1147     Вызывает Function(PoolAllocation.Pool, PageAllocation.Spans[Index])
```

<a id="sym-1518860"></a>

## FRHITransientResourcePageAllocator::IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG

Source/Runtime/RHICore/Public/RHICoreTransientResourceAllocator.h, строка 1166 · prototype

```
FRHITransientResourcePageAllocator::IF_RHICORE_TRANSIENT_ALLOCATOR_DEBUG(TSet<FRHITransientResource * > ActiveResources)
```

[Одноимённые определения макроса](macros.md#macro-626)

Употребления имени в той же области · [строка 1419](symbols-1519.md#sym-1518561) · [строка 1438](symbols-1519.md#sym-1518563)

<a id="sym-1518861"></a>

## FRHIDescriptorAllocatorRange::FRHIDescriptorAllocatorRange

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 13 · function

```
FRHIDescriptorAllocatorRange::FRHIDescriptorAllocatorRange(uint32 InFirst,uint32 InLast)
```

AST · строки 13–13

```
13 Инициализирует — : First(InFirst), Last(InLast)
13 Пустое тело функции.
```

<a id="sym-1518862"></a>

## FRHIDescriptorAllocation::FRHIDescriptorAllocation

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 20 · function

```
FRHIDescriptorAllocation::FRHIDescriptorAllocation(uint32 InStartIndex,uint32 InCount)
```

AST · строки 20–24

```
21 Инициализирует — : StartIndex(InStartIndex) , Count(InCount)
23 Пустое тело функции.
```

<a id="sym-1518863"></a>

## FRHIDescriptorAllocator::FRHIDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 33 · prototype

```
FRHIDescriptorAllocator::FRHIDescriptorAllocator()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518576)

<a id="sym-1518864"></a>

## FRHIDescriptorAllocator::FRHIDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 34 · prototype

```
FRHIDescriptorAllocator::FRHIDescriptorAllocator(uint32 InNumDescriptors,TConstArrayView<TStatId> InStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518577)

<a id="sym-1518865"></a>

## FRHIDescriptorAllocator::~FRHIDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 35 · prototype

```
FRHIDescriptorAllocator::~FRHIDescriptorAllocator()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518578)

<a id="sym-1518866"></a>

## FRHIDescriptorAllocator::Init

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 37 · prototype

```
void FRHIDescriptorAllocator::Init(uint32 InNumDescriptors,TConstArrayView<TStatId> InStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518579)

<a id="sym-1518867"></a>

## FRHIDescriptorAllocator::Shutdown

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 38 · prototype

```
void FRHIDescriptorAllocator::Shutdown()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518580)

<a id="sym-1518868"></a>

## FRHIDescriptorAllocator::ResizeGrowAndAllocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 40 · prototype

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::ResizeGrowAndAllocate(uint32 NewCapacity,uint32 NumAllocations)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518581)

<a id="sym-1518869"></a>

## FRHIDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 42 · prototype

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518582)

<a id="sym-1518870"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 43 · prototype

```
void FRHIDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518586)

<a id="sym-1518871"></a>

## FRHIDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 45 · prototype

```
FRHIDescriptorHandle FRHIDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518583)

<a id="sym-1518872"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 46 · prototype

```
void FRHIDescriptorAllocator::Free(TConstArrayView<FRHIDescriptorHandle> InHandles)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518587)

<a id="sym-1518873"></a>

## FRHIDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 47 · prototype

```
void FRHIDescriptorAllocator::Free(FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518588)

<a id="sym-1518874"></a>

## FRHIDescriptorAllocator::GetAllocatedRange

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 50 · prototype

```
bool FRHIDescriptorAllocator::GetAllocatedRange(FRHIDescriptorAllocatorRange & OutRange)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518589)

Комментарий исходника

```
Get the range of allocated descriptors. Useful for determining the smallest range to copy between heaps.
```

<a id="sym-1518875"></a>

## FRHIDescriptorAllocator::GetCapacity

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 52 · function

```
uint32 FRHIDescriptorAllocator::GetCapacity() const
```

AST · строки 52–52

```
52 Возвращает Capacity
```

<a id="sym-1518876"></a>

## FRHIDescriptorAllocator::AllocateInternal

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 56 · prototype

```
TOptional<FRHIDescriptorAllocation> FRHIDescriptorAllocator::AllocateInternal(uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518584)

<a id="sym-1518877"></a>

## FRHIDescriptorAllocator::FreeInternal

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 57 · prototype

```
void FRHIDescriptorAllocator::FreeInternal(FRHIDescriptorAllocation Allocation)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518585)

<a id="sym-1518878"></a>

## FRHIDescriptorAllocator::RecordAlloc

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 59 · function

```
void FRHIDescriptorAllocator::RecordAlloc(uint32 Count)
```

AST · строки 59–67

```
61 Ветка препроцессора — #if STATS
62   Перебор — for (TStatId Stat : Stats)
64     Вызывает INC_DWORD_STAT_BY_FName(Stat.GetName(), Count)
```

<a id="sym-1518879"></a>

## FRHIDescriptorAllocator::RecordFree

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 69 · function

```
void FRHIDescriptorAllocator::RecordFree(uint32 Count)
```

AST · строки 69–77

```
71 Ветка препроцессора — #if STATS
72   Перебор — for (TStatId Stat : Stats)
74     Вызывает DEC_DWORD_STAT_BY_FName(Stat.GetName(), Count)
```

<a id="sym-1518880"></a>

## FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 103 · prototype

```
FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator()
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518881"></a>

## FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 104 · prototype

```
FRHIHeapDescriptorAllocator::FRHIHeapDescriptorAllocator(ERHIDescriptorTypeMask InTypeMask,uint32 InDescriptorCount,TConstArrayView<TStatId> InStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518590)

<a id="sym-1518882"></a>

## FRHIHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 106 · prototype

```
FRHIDescriptorHandle FRHIHeapDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518591)

<a id="sym-1518883"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 107 · prototype

```
void FRHIHeapDescriptorAllocator::Free(TConstArrayView<FRHIDescriptorHandle> InHandles)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518592)

<a id="sym-1518884"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 108 · prototype

```
void FRHIHeapDescriptorAllocator::Free(FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518593)

<a id="sym-1518885"></a>

## FRHIHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 110 · prototype

```
TOptional<FRHIDescriptorAllocation> FRHIHeapDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518594)

<a id="sym-1518886"></a>

## FRHIHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 111 · prototype

```
void FRHIHeapDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518595)

<a id="sym-1518887"></a>

## FRHIHeapDescriptorAllocator::GetTypeMask

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 117 · function

```
ERHIDescriptorTypeMask FRHIHeapDescriptorAllocator::GetTypeMask() const
```

AST · строки 117–120

```
119 Возвращает TypeMask
```

<a id="sym-1518888"></a>

## FRHIHeapDescriptorAllocator::HandlesAllocation

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 122 · function

```
bool FRHIHeapDescriptorAllocator::HandlesAllocation(ERHIDescriptorType InType) const
```

AST · строки 122–125

```
124 Возвращает EnumHasAnyFlags(GetTypeMask(), RHIDescriptorTypeMaskFromType(InType))
```

<a id="sym-1518889"></a>

## FRHIHeapDescriptorAllocator::HandlesAllocations

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 127 · function

```
bool FRHIHeapDescriptorAllocator::HandlesAllocations(ERHIDescriptorTypeMask InTypeMask) const
```

AST · строки 127–130

```
129 Возвращает EnumHasAllFlags(GetTypeMask(), InTypeMask)
```

<a id="sym-1518890"></a>

## FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 139 · prototype

```
FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator()
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1518891"></a>

## FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 140 · prototype

```
FRHIOffsetHeapDescriptorAllocator::FRHIOffsetHeapDescriptorAllocator(ERHIDescriptorTypeMask InTypeMask,uint32 InDescriptorCount,uint32 InHeapOffset,TConstArrayView<TStatId> InStats)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518596)

<a id="sym-1518892"></a>

## FRHIOffsetHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 142 · prototype

```
FRHIDescriptorHandle FRHIOffsetHeapDescriptorAllocator::Allocate(ERHIDescriptorType InType)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518597)

<a id="sym-1518893"></a>

## FRHIOffsetHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 143 · prototype

```
void FRHIOffsetHeapDescriptorAllocator::Free(FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518598)

<a id="sym-1518894"></a>

## FRHIOffsetHeapDescriptorAllocator::Allocate

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 145 · prototype

```
TOptional<FRHIDescriptorAllocation> FRHIOffsetHeapDescriptorAllocator::Allocate(uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518599)

<a id="sym-1518895"></a>

## FRHIOffsetHeapDescriptorAllocator::Free

Source/Runtime/RHICore/Public/RHIDescriptorAllocator.h, строка 146 · prototype

```
void FRHIOffsetHeapDescriptorAllocator::Free(FRHIDescriptorAllocation Allocation)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518600)

<a id="sym-1518896"></a>

## FRHIDiagnosticBuffer::GetShaderDiagnosticMessages

Source/Runtime/RHICore/Public/RHIDiagnosticBuffer.h, строка 50 · prototype

```
FString FRHIDiagnosticBuffer::GetShaderDiagnosticMessages(uint32 DeviceIndex,uint32 QueueIndex,const TCHAR * QueueName)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518601)

Комментарий исходника

```
Log the GPU progress of the given queue to the Error log if breadcrumb data is available
```

<a id="sym-1518897"></a>

## FRHIPoolAllocationData::Reset

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 63 · prototype

```
void FRHIPoolAllocationData::Reset()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518602)

Комментарий исходника

```
Reset to unknown state
```

<a id="sym-1518898"></a>

## FRHIPoolAllocationData::InitAsHead

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 66 · prototype

```
void FRHIPoolAllocationData::InitAsHead(int16 InPoolIndex)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518603)

Комментарий исходника

```
Initialize options
```

<a id="sym-1518899"></a>

## FRHIPoolAllocationData::InitAsFree

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 67 · prototype

```
void FRHIPoolAllocationData::InitAsFree(int16 InPoolIndex,uint32 InSize,uint32 InAlignment,uint32 InOffset)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518604)

<a id="sym-1518900"></a>

## FRHIPoolAllocationData::InitAsAllocated

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 68 · prototype

```
void FRHIPoolAllocationData::InitAsAllocated(uint32 InSize,uint32 InPoolAlignment,uint32 InAllocationAlignment,FRHIPoolAllocationData * InFree)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518605)

<a id="sym-1518901"></a>

## FRHIPoolAllocationData::MoveFrom

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 69 · prototype

```
void FRHIPoolAllocationData::MoveFrom(FRHIPoolAllocationData & InAllocated,bool InLocked)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518606)

<a id="sym-1518902"></a>

## FRHIPoolAllocationData::MarkFree

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 72 · prototype

```
void FRHIPoolAllocationData::MarkFree(uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518607)

Комментарий исходника

```
Free block operation (TODO: make internal)
```

<a id="sym-1518903"></a>

## FRHIPoolAllocationData::AddAlias

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 75 · prototype

```
void FRHIPoolAllocationData::AddAlias(FRHIPoolAllocationData * InOther)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518612)

Комментарий исходника

```
Alias operations (NOTE: currently not accessed when pool lock is taken, needs to be fixed)
```

<a id="sym-1518904"></a>

## FRHIPoolAllocationData::RemoveAlias

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 76 · prototype

```
void FRHIPoolAllocationData::RemoveAlias()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518613)

<a id="sym-1518905"></a>

## FRHIPoolAllocationData::GetFirstAlias

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 77 · function

```
FRHIPoolAllocationData * FRHIPoolAllocationData::GetFirstAlias() const
```

AST · строки 77–77

```
77 Возвращает AliasAllocation
```

<a id="sym-1518906"></a>

## FRHIPoolAllocationData::IsHead

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 80 · function

```
bool FRHIPoolAllocationData::IsHead() const
```

AST · строки 80–80

```
80 Возвращает GetAllocationType() == EAllocationType::Head
```

<a id="sym-1518907"></a>

## FRHIPoolAllocationData::IsFree

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 81 · function

```
bool FRHIPoolAllocationData::IsFree() const
```

AST · строки 81–81

```
81 Возвращает GetAllocationType() == EAllocationType::Free
```

<a id="sym-1518908"></a>

## FRHIPoolAllocationData::IsAllocated

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 82 · function

```
bool FRHIPoolAllocationData::IsAllocated() const
```

AST · строки 82–82

```
82 Возвращает GetAllocationType() == EAllocationType::Allocated
```

<a id="sym-1518909"></a>

## FRHIPoolAllocationData::GetSize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 85 · function

```
uint32 FRHIPoolAllocationData::GetSize() const
```

AST · строки 85–85

```
85 Возвращает Size
```

<a id="sym-1518910"></a>

## FRHIPoolAllocationData::GetAlignment

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 86 · function

```
uint32 FRHIPoolAllocationData::GetAlignment() const
```

AST · строки 86–86

```
86 Возвращает Alignment
```

<a id="sym-1518911"></a>

## FRHIPoolAllocationData::GetOffset

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 87 · function

```
uint32 FRHIPoolAllocationData::GetOffset() const
```

AST · строки 87–87

```
87 Возвращает Offset
```

<a id="sym-1518912"></a>

## FRHIPoolAllocationData::GetPoolIndex

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 88 · function

```
int16 FRHIPoolAllocationData::GetPoolIndex() const
```

AST · строки 88–88

```
88 Возвращает PoolIndex
```

<a id="sym-1518913"></a>

## FRHIPoolAllocationData::GetNext

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 91 · function

```
FRHIPoolAllocationData * FRHIPoolAllocationData::GetNext() const
```

AST · строки 91–91

```
91 Возвращает NextAllocation
```

<a id="sym-1518914"></a>

## FRHIPoolAllocationData::GetPrev

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 92 · function

```
FRHIPoolAllocationData * FRHIPoolAllocationData::GetPrev() const
```

AST · строки 92–92

```
92 Возвращает PreviousAllocation
```

<a id="sym-1518915"></a>

## FRHIPoolAllocationData::SetOwner

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 95 · function

```
void FRHIPoolAllocationData::SetOwner(FRHIPoolResource * InOwner)
```

AST · строки 95–95

```
95 Вызывает check(Owner == nullptr)
95 Записывает в Owner значение InOwner
```

<a id="sym-1518916"></a>

## FRHIPoolAllocationData::GetOwner

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 96 · function

```
FRHIPoolResource * FRHIPoolAllocationData::GetOwner() const
```

AST · строки 96–96

```
96 Возвращает Owner
```

<a id="sym-1518917"></a>

## FRHIPoolAllocationData::IsLocked

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 99 · function

```
bool FRHIPoolAllocationData::IsLocked() const
```

AST · строки 99–99

```
99 Возвращает (Locked == 1)
```

<a id="sym-1518918"></a>

## FRHIPoolAllocationData::Unlock

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 100 · function

```
void FRHIPoolAllocationData::Unlock()
```

AST · строки 100–100

```
100 Вызывает check(Locked == 1)
100 Записывает в Locked значение 0
```

<a id="sym-1518919"></a>

## FRHIPoolAllocationData::Lock

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 107 · function

```
void FRHIPoolAllocationData::Lock()
```

AST · строки 107–107

```
107 Вызывает check(Locked == 0)
107 Записывает в Locked значение 1
```

<a id="sym-1518920"></a>

## FRHIPoolAllocationData::Merge

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 109 · prototype

```
void FRHIPoolAllocationData::Merge(FRHIPoolAllocationData * InOther)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518608)

<a id="sym-1518921"></a>

## FRHIPoolAllocationData::RemoveFromLinkedList

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 112 · prototype

```
void FRHIPoolAllocationData::RemoveFromLinkedList()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518609)

Комментарий исходника

```
Linked list operation
```

<a id="sym-1518922"></a>

## FRHIPoolAllocationData::AddBefore

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 113 · prototype

```
void FRHIPoolAllocationData::AddBefore(FRHIPoolAllocationData * InOther)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518610)

<a id="sym-1518923"></a>

## FRHIPoolAllocationData::AddAfter

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 114 · prototype

```
void FRHIPoolAllocationData::AddAfter(FRHIPoolAllocationData * InOther)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518611)

<a id="sym-1518924"></a>

## FRHIPoolAllocationData::GetAllocationType

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 123 · function

```
EAllocationType FRHIPoolAllocationData::GetAllocationType() const
```

AST · строки 123–123

```
123 Возвращает (EAllocationType) Type
```

<a id="sym-1518925"></a>

## FRHIPoolAllocationData::SetAllocationType

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 124 · function

```
void FRHIPoolAllocationData::SetAllocationType(EAllocationType InType)
```

AST · строки 124–124

```
124 Записывает в Type значение (uint32)InType
```

<a id="sym-1518926"></a>

## FRHIMemoryPool::FRHIMemoryPool

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 167 · prototype

```
FRHIMemoryPool::FRHIMemoryPool(int16 InPoolIndex,uint64 InPoolSize,uint32 InPoolAlignment,ERHIPoolResourceTypes InSupportedResourceTypes,EFreeListOrder InFreeListOrder)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518618)

Комментарий исходника

```
Constructor
```

<a id="sym-1518927"></a>

## FRHIMemoryPool::~FRHIMemoryPool

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 168 · prototype

```
FRHIMemoryPool::~FRHIMemoryPool()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518619)

<a id="sym-1518928"></a>

## FRHIMemoryPool::Init

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 171 · prototype

```
void FRHIMemoryPool::Init()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518620)

Комментарий исходника

```
Setup/Shutdown
```

<a id="sym-1518929"></a>

## FRHIMemoryPool::Destroy

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 172 · prototype

```
void FRHIMemoryPool::Destroy()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518622)

<a id="sym-1518930"></a>

## FRHIMemoryPool::InitFreeBlocks

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 173 · prototype

```
void FRHIMemoryPool::InitFreeBlocks()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518621)

<a id="sym-1518931"></a>

## FRHIMemoryPool::TryAllocate

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 176 · prototype

```
bool FRHIMemoryPool::TryAllocate(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType,FRHIPoolAllocationData & AllocationData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518623)

Комментарий исходника

```
AllocationData functions: allocate, free, move, ...
```

<a id="sym-1518932"></a>

## FRHIMemoryPool::Deallocate

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 177 · prototype

```
void FRHIMemoryPool::Deallocate(FRHIPoolAllocationData & AllocationData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518624)

<a id="sym-1518933"></a>

## FRHIMemoryPool::TryClear

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 180 · prototype

```
void FRHIMemoryPool::TryClear(FRHIContextArray const & Contexts,FRHIPoolAllocator * InAllocator,uint32 InMaxCopySize,uint32 & CopySize,const TArray<FRHIMemoryPool * > & InTargetPools)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518625)

Комментарий исходника

```
Bookkeeping and clearing
```

<a id="sym-1518934"></a>

## FRHIMemoryPool::GetPoolIndex

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 183 · function

```
int16 FRHIMemoryPool::GetPoolIndex() const
```

AST · строки 183–183

```
183 Возвращает PoolIndex
```

<a id="sym-1518935"></a>

## FRHIMemoryPool::GetPoolSize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 184 · function

```
uint64 FRHIMemoryPool::GetPoolSize() const
```

AST · строки 184–184

```
184 Возвращает PoolSize
```

<a id="sym-1518936"></a>

## FRHIMemoryPool::GetFreeSize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 185 · function

```
uint64 FRHIMemoryPool::GetFreeSize() const
```

AST · строки 185–185

```
185 Возвращает FreeSize
```

<a id="sym-1518937"></a>

## FRHIMemoryPool::GetUsedSize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 186 · function

```
uint64 FRHIMemoryPool::GetUsedSize() const
```

AST · строки 186–186

```
186 Возвращает (PoolSize - FreeSize)
```

<a id="sym-1518938"></a>

## FRHIMemoryPool::GetPoolAlignment

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 187 · function

```
uint32 FRHIMemoryPool::GetPoolAlignment() const
```

AST · строки 187–187

```
187 Возвращает PoolAlignment
```

<a id="sym-1518939"></a>

## FRHIMemoryPool::GetAlignmentWaste

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 188 · function

```
uint32 FRHIMemoryPool::GetAlignmentWaste() const
```

AST · строки 188–188

```
188 Возвращает AligmnentWaste
```

<a id="sym-1518940"></a>

## FRHIMemoryPool::GetAllocatedBlocks

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 189 · function

```
uint32 FRHIMemoryPool::GetAllocatedBlocks() const
```

AST · строки 189–189

```
189 Возвращает AllocatedBlocks
```

<a id="sym-1518941"></a>

## FRHIMemoryPool::GetSupportedResourceTypes

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 190 · function

```
ERHIPoolResourceTypes FRHIMemoryPool::GetSupportedResourceTypes() const
```

AST · строки 190–190

```
190 Возвращает SupportedResourceTypes
```

<a id="sym-1518942"></a>

## FRHIMemoryPool::IsResourceTypeSupported

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 191 · function

```
bool FRHIMemoryPool::IsResourceTypeSupported(ERHIPoolResourceTypes InType) const
```

Возвращает результат EnumHasAnyFlags с аргументами SupportedResourceTypes, InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает EnumHasAnyFlags(SupportedResourceTypes, InType)
```

<a id="sym-1518943"></a>

## FRHIMemoryPool::IsEmpty

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 192 · function

```
bool FRHIMemoryPool::IsEmpty() const
```

AST · строки 192–192

```
192 Возвращает GetUsedSize() == 0
```

<a id="sym-1518944"></a>

## FRHIMemoryPool::IsFull

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 193 · function

```
bool FRHIMemoryPool::IsFull() const
```

Результат определяет оператор == для левого операнда FreeSize и правого операнда 0.

AST · строки 193–193

```
193 Возвращает FreeSize == 0
```

<a id="sym-1518945"></a>

## FRHIMemoryPool::SetPoolIndex

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 196 · function

```
void FRHIMemoryPool::SetPoolIndex(int16 InPoolIndex)
```

Выполняет присваивание PoolIndex из InPoolIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в PoolIndex значение InPoolIndex
```

<a id="sym-1518946"></a>

## FRHIMemoryPool::GetAlignedSize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 199 · prototype

```
uint32 FRHIMemoryPool::GetAlignedSize(uint32 InSizeInBytes,uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518616)

Комментарий исходника

```
Static public helper functions
```

<a id="sym-1518947"></a>

## FRHIMemoryPool::GetAlignedOffset

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 200 · prototype

```
uint32 FRHIMemoryPool::GetAlignedOffset(uint32 InOffset,uint32 InPoolAlignment,uint32 InAllocationAlignment)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518617)

<a id="sym-1518948"></a>

## FRHIMemoryPool::FindFreeBlock

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 205 · prototype

```
int32 FRHIMemoryPool::FindFreeBlock(uint32 InSizeInBytes,uint32 InAllocationAlignment) const
```

[Разбор связанной реализации](symbols-1519.md#sym-1518626)

Комментарий исходника

```
Free block management helper function
```

<a id="sym-1518949"></a>

## FRHIMemoryPool::AddToFreeBlocks

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 206 · prototype

```
FRHIPoolAllocationData * FRHIMemoryPool::AddToFreeBlocks(FRHIPoolAllocationData * InFreeBlock)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518629)

<a id="sym-1518950"></a>

## FRHIMemoryPool::RemoveFromFreeBlocks

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 207 · prototype

```
void FRHIMemoryPool::RemoveFromFreeBlocks(FRHIPoolAllocationData * InFreeBlock)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518628)

<a id="sym-1518951"></a>

## FRHIMemoryPool::GetNewAllocationData

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 210 · prototype

```
FRHIPoolAllocationData * FRHIMemoryPool::GetNewAllocationData()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518630)

Комментарий исходника

```
Get/Release allocation data blocks
```

<a id="sym-1518952"></a>

## FRHIMemoryPool::ReleaseAllocationData

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 211 · prototype

```
void FRHIMemoryPool::ReleaseAllocationData(FRHIPoolAllocationData * InData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518631)

<a id="sym-1518953"></a>

## FRHIMemoryPool::Validate

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 214 · prototype

```
void FRHIMemoryPool::Validate()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518632)

Комментарий исходника

```
Validate the linked list data - slow
```

<a id="sym-1518954"></a>

## FRHIPoolAllocator::FRHIPoolAllocator

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 251 · prototype

```
FRHIPoolAllocator::FRHIPoolAllocator(uint64 InDefaultPoolSize,uint32 InPoolAlignment,uint32 InMaxAllocationSize,FRHIMemoryPool::EFreeListOrder InFreeListOrder,bool InDefragEnabled,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518633)

Комментарий исходника

```
Constructor
```

<a id="sym-1518955"></a>

## FRHIPoolAllocator::~FRHIPoolAllocator

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 252 · prototype

```
FRHIPoolAllocator::~FRHIPoolAllocator()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518634)

<a id="sym-1518956"></a>

## FRHIPoolAllocator::Initialize

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 255 · prototype

```
void FRHIPoolAllocator::Initialize(ERHIPoolResourceTypes InAllocationResourceType)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518635)

Комментарий исходника

```
Setup/Shutdown
```

<a id="sym-1518957"></a>

## FRHIPoolAllocator::Destroy

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 256 · prototype

```
void FRHIPoolAllocator::Destroy()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518637)

<a id="sym-1518958"></a>

## FRHIPoolAllocator::Defrag

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 259 · prototype

```
void FRHIPoolAllocator::Defrag(FRHIContextArray const & Contexts,uint32 InMaxCopySize,uint32 & CurrentCopySize)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518644)

Комментарий исходника

```
Defrag & cleanup operation
```

<a id="sym-1518959"></a>

## FRHIPoolAllocator::UpdateMemoryStats

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 262 · prototype

```
void FRHIPoolAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOMemoryEndFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518646)

Комментарий исходника

```
Stats
```

<a id="sym-1518960"></a>

## FRHIPoolAllocator::TryAllocateInternal

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 267 · prototype

```
bool FRHIPoolAllocator::TryAllocateInternal(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType,FRHIPoolAllocationData & AllocationData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518638)

Комментарий исходника

```
Supported allocator operations
```

<a id="sym-1518961"></a>

## FRHIPoolAllocator::DeallocateInternal

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 268 · prototype

```
void FRHIPoolAllocator::DeallocateInternal(FRHIPoolAllocationData & AllocationData)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518641)

<a id="sym-1518962"></a>

## FRHIPoolAllocator::SortPools

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 270 · prototype

```
void FRHIPoolAllocator::SortPools()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518642)

<a id="sym-1518963"></a>

## FRHIPoolAllocator::PoolAsyncAllocate

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 272 · prototype

```
void FRHIPoolAllocator::PoolAsyncAllocate(uint32 InSizeInBytes,uint32 InAllocationAlignment,ERHIPoolResourceTypes InAllocationResourceType)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518640)

<a id="sym-1518964"></a>

## FRHIPoolAllocator::CreateNewPool

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 275 · prototype

```
FRHIMemoryPool * FRHIPoolAllocator::CreateNewPool(int16 InPoolIndex,uint32 InMinimumAllocationSize,ERHIPoolResourceTypes InAllocationResourceType)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518965"></a>

## FRHIPoolAllocator::HandleDefragRequest

Source/Runtime/RHICore/Public/RHIPoolAllocator.h, строка 279 · prototype

```
bool FRHIPoolAllocator::HandleDefragRequest(FRHIContextArray const & Contexts,FRHIPoolAllocationData * InSourceBlock,FRHIPoolAllocationData & InTmpTargetBlock)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1518966"></a>

## GetEngineCrypto

Source/Runtime/RSA/Private/RSA.cpp, строка 9 · function

```
IEngineCrypto * GetEngineCrypto()
```

AST · строки 9–14

```
11 Объявляет — static TArray<IEngineCrypto*> Features = IModularFeatures::Get().GetModularFeatureImplementations<IEngineCrypto>(IEngineCrypto::GetFeatureName());
12 Вызывает checkf(Features.Num() > 0, TEXT("RSA functionality was used but no modular feature was registered to provide it. Please make sure your project has the PlatformCrypto plugin enabled!"))
13 Возвращает Features[0]
```

<a id="sym-1518967"></a>

## FRSA::CreateKey

Source/Runtime/RSA/Private/RSA.cpp, строка 16 · function

```
FRSAKeyHandle FRSA::CreateKey(const TArray<uint8> & InPublicExponent,const TArray<uint8> & InPrivateExponent,const TArray<uint8> & InModulus)
```

AST · строки 16–24

```
18 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
20   Возвращает EngineCrypto->CreateRSAKey(InPublicExponent, InPrivateExponent, InModulus)
23 Возвращает nullptr
```

<a id="sym-1518968"></a>

## FRSA::DestroyKey

Source/Runtime/RSA/Private/RSA.cpp, строка 26 · function

```
void FRSA::DestroyKey(const FRSAKeyHandle InKey)
```

AST · строки 26–32

```
28 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
30   Вызывает EngineCrypto->DestroyRSAKey(InKey)
```

<a id="sym-1518969"></a>

## FRSA::GetKeySize

Source/Runtime/RSA/Private/RSA.cpp, строка 34 · function

```
int32 FRSA::GetKeySize(const FRSAKeyHandle InKey)
```

AST · строки 34–42

```
36 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
38   Возвращает EngineCrypto->GetKeySize(InKey)
41 Возвращает 0
```

<a id="sym-1518970"></a>

## FRSA::GetMaxDataSize

Source/Runtime/RSA/Private/RSA.cpp, строка 44 · function

```
int32 FRSA::GetMaxDataSize(const FRSAKeyHandle InKey)
```

AST · строки 44–52

```
46 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
48   Возвращает EngineCrypto->GetMaxDataSize(InKey)
51 Возвращает 0
```

<a id="sym-1518971"></a>

## FRSA::EncryptPublic

Source/Runtime/RSA/Private/RSA.cpp, строка 54 · function

```
int32 FRSA::EncryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

AST · строки 54–62

```
56 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
58   Возвращает EngineCrypto->EncryptPublic(InSource, OutDestination, InKey)
61 Возвращает -1
```

<a id="sym-1518972"></a>

## FRSA::EncryptPrivate

Source/Runtime/RSA/Private/RSA.cpp, строка 64 · function

```
int32 FRSA::EncryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

AST · строки 64–72

```
66 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
68   Возвращает EngineCrypto->EncryptPrivate(InSource, OutDestination, InKey)
71 Возвращает -1
```

<a id="sym-1518973"></a>

## FRSA::DecryptPublic

Source/Runtime/RSA/Private/RSA.cpp, строка 74 · function

```
int32 FRSA::DecryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

AST · строки 74–82

```
76 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
78   Возвращает EngineCrypto->DecryptPublic(InSource, OutDestination, InKey)
81 Возвращает -1
```

<a id="sym-1518974"></a>

## FRSA::DecryptPrivate

Source/Runtime/RSA/Private/RSA.cpp, строка 84 · function

```
int32 FRSA::DecryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

AST · строки 84–92

```
86 Если (IEngineCrypto* EngineCrypto = GetEngineCrypto())
88   Возвращает EngineCrypto->DecryptPrivate(InSource, OutDestination, InKey)
91 Возвращает -1
```

<a id="sym-1518975"></a>

## IMPLEMENT_MODULE

Source/Runtime/RSA/Private/RSA.cpp, строка 94 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RSA)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1518976"></a>

## FRSA::CreateKey

Source/Runtime/RSA/Public/RSA.h, строка 16 · prototype

```
FRSAKeyHandle FRSA::CreateKey(const TArray<uint8> & InPublicExponent,const TArray<uint8> & InPrivateExponent,const TArray<uint8> & InModulus)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518967)

Комментарий исходника

```
Create a new RSA public/private key from the supplied exponents and modulus binary data. Each of these arrays should contain a single little endian
large integer value
```

<a id="sym-1518977"></a>

## FRSA::DestroyKey

Source/Runtime/RSA/Public/RSA.h, строка 21 · prototype

```
void FRSA::DestroyKey(const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518968)

Комментарий исходника

```
Destroy the supplied key
```

<a id="sym-1518978"></a>

## FRSA::GetKeySize

Source/Runtime/RSA/Public/RSA.h, строка 26 · prototype

```
int32 FRSA::GetKeySize(const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518969)

Комментарий исходника

```
Returns the size in bytes of the supplied key
```

<a id="sym-1518979"></a>

## FRSA::GetMaxDataSize

Source/Runtime/RSA/Public/RSA.h, строка 31 · prototype

```
int32 FRSA::GetMaxDataSize(const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518970)

Комментарий исходника

```
Returns the maximum number of bytes that can be encrypted in a single payload
```

<a id="sym-1518980"></a>

## FRSA::EncryptPublic

Source/Runtime/RSA/Public/RSA.h, строка 36 · prototype

```
int32 FRSA::EncryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518971)

Комментарий исходника

```
Encrypt the supplied byte data using the given public key
```

<a id="sym-1518981"></a>

## FRSA::EncryptPrivate

Source/Runtime/RSA/Public/RSA.h, строка 41 · prototype

```
int32 FRSA::EncryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518972)

Комментарий исходника

```
Encrypt the supplied byte data using the given private key
```

<a id="sym-1518982"></a>

## FRSA::DecryptPublic

Source/Runtime/RSA/Public/RSA.h, строка 46 · prototype

```
int32 FRSA::DecryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518973)

Комментарий исходника

```
Decrypt the supplied byte data using the given public key
```

<a id="sym-1518983"></a>

## FRSA::DecryptPrivate

Source/Runtime/RSA/Public/RSA.h, строка 51 · prototype

```
int32 FRSA::DecryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,const FRSAKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518974)

Комментарий исходника

```
Decrypt the supplied byte data using the given private key
```

<a id="sym-1518984"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRadAudioDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1518985"></a>

## RadAudioDecoder::Container

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 38 · function

```
RadAContainer * RadAudioDecoder::Container()
```

AST · строки 38–41

```
40 Возвращает (RadAContainer*)(this + 1)
```

<a id="sym-1518986"></a>

## FRadAudioInfo::FRadAudioInfo

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 45 · function

```
FRadAudioInfo::FRadAudioInfo()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1518987"></a>

## FRadAudioInfo::~FRadAudioInfo

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 49 · function

```
FRadAudioInfo::~FRadAudioInfo()
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1518988"></a>

## FRadAudioInfo::PrepareToLoop

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 54 · function

```
void FRadAudioInfo::PrepareToLoop()
```

AST · строки 54–59

```
56 Ветка препроцессора — #if WITH_RAD_AUDIO
57   Вызывает RadANotifySeek(Decoder->Container())
```

<a id="sym-1518989"></a>

## FRadAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 61 · function

```
uint32 FRadAudioInfo::GetMaxFrameSizeSamples() const
```

AST · строки 61–64

```
63 Возвращает RadADecodeBlock_MaxOutputFrames
```

<a id="sym-1518990"></a>

## FRadAudioInfo::SeekToTime

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 66 · function

```
void FRadAudioInfo::SeekToTime(const float SeekTimeSeconds)
```

AST · строки 66–85

```
69 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeaderFromContainer(Decoder->Container());
70 Если (FileHeader->seek_table_entry_count == 0)
72   Вызывает Super::SeekToTime(SeekTimeSeconds)
73   Вызывает RadANotifySeek(Decoder->Container())
74   Завершает вызов без значения
78 Объявляет — uint32 SeekTimeFrames = 0;
79 Если (SeekTimeSeconds > 0)
81   Записывает в SeekTimeFrames значение (uint32)(SeekTimeSeconds * RadASampleRateFromEnum(FileHeader->sample_rate))
84 Вызывает SeekToFrame(SeekTimeFrames)
```

<a id="sym-1518991"></a>

## FRadAudioInfo::SeekToFrame

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 87 · function

```
void FRadAudioInfo::SeekToFrame(uint32 InSeekTimeFrames)
```

AST · строки 87–184

```
90 Объявляет — RadAContainer* Container = Decoder->Container();
91 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeaderFromContainer(Container);
92 Если (FileHeader->seek_table_entry_count == 0)
94   Вызывает Super::SeekToFrame(InSeekTimeFrames)
95   Вызывает RadANotifySeek(Container)
96   Завершает вызов без значения
99 Если (InSeekTimeFrames >= FileHeader->frame_count)
101   Записывает в InSeekTimeFrames значение FileHeader->frame_count - 1
105 Записывает в this->CurrentSampleCount значение InSeekTimeFrames * NumChannels
107 Объявляет — size_t FrameAtLocation = 0;
108 Объявляет — size_t OffsetToBlockS = RadASeekTableLookup( Container, InSeekTimeFrames, &FrameAtLocation, nullptr);
114 Вызывает RadANotifySeek(Container)
116 Если (OffsetToBlockS > TNumericLimits<int32>::Max())
118   Вызывает UE_LOGF(LogRadAudioDecoder, Error, "Seek block destination passed frame count caps but offset exceeds int32 limits (got: %zu", OffsetToBlockS)
119   Завершает вызов без значения
121 Объявляет — int32 OffsetToBlock = (int32)OffsetToBlockS;
125 Записывает в Decoder->ConsumeFrameCount значение InSeekTimeFrames - (int32)FrameAtLocation
128 Записывает в Decoder->OutputReservoirValidFrames значение 0
129 Записывает в Decoder->OutputReservoirReadFrames значение 0
134 Если (StreamingSoundWaveData == nullptr)
137   Записывает в this->SrcBufferOffset значение OffsetToBlock
139 Иначе
141   Объявляет — const uint32 TotalStreamingChunks = StreamingSoundWaveData->GetNumChunks();
142   Объявляет — uint32 RemnOffset = OffsetToBlock;
144   Объявляет — bool bFoundBlock = false;
146   Объявляет — uint64 TotalChunkSizesExamined = 0;
149   Цикл — for (uint32 BlockIndex = 0; BlockIndex < TotalStreamingChunks; ++BlockIndex)
151     Объявляет — const uint32 SizeOfChunk = StreamingSoundWaveData->GetSizeOfChunk(BlockIndex);
152     Обновляет TotalChunkSizesExamined операцией += с SizeOfChunk
154     Если (SizeOfChunk > RemnOffset)
160       Если (this->CurrentChunkIndex != BlockIndex || this->SrcBufferData == nullptr)
164         Записывает в this->StreamSeekBlockIndex значение BlockIndex
165         Записывает в this->StreamSeekBlockOffset значение RemnOffset
167       Иначе
170         Записывает в this->SrcBufferOffset значение RemnOffset
172       Записывает в bFoundBlock значение true
173       Выходит из ближайшего цикла или switch — break;
176     Обновляет RemnOffset операцией -= с SizeOfChunk
179   Если (bFoundBlock == false)
181     Вызывает UE_LOGF(LogRadAudioDecoder, Error, "Unable to find seek chunk for offset %u: ChunkCount: %d Total Chunk Size: %llu", OffsetToBlock, TotalStreamingChunks, TotalChunkSizesExamined)
```

<a id="sym-1518992"></a>

## FRadAudioInfo::ParseHeader

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 188 · function

```
bool FRadAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 188–237

```
190 Записывает в SrcBufferData значение InSrcBufferData
191 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
192 Записывает в SrcBufferOffset значение 0
193 Записывает в CurrentSampleCount значение 0
195 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(InSrcBufferData, InSrcBufferDataSize);
196 Если (FileHeader == nullptr)
198   Возвращает false
201 Если (FPlatformMath::MultiplyAndCheckForOverflow<uint32>(FileHeader->frame_count, FileHeader->channels, TrueSampleCount) == false)
203   Возвращает false
206 Записывает в NumChannels значение FileHeader->channels
209 Объявляет — uint32 SeekTableSize = FileHeader->seek_table_entry_count * sizeof(uint16);
210 Если (sizeof(RadAFileHeader) + SeekTableSize > InSrcBufferDataSize)
212   Возвращает false
216 Записывает в AudioDataOffset значение RadAGetBytesToOpen(FileHeader)
219 Если (AudioDataOffset > InSrcBufferDataSize)
221   Возвращает false
225 Если (QualityInfo)
227   Записывает в QualityInfo->SampleRate значение RadASampleRateFromEnum(FileHeader->sample_rate)
228   Записывает в QualityInfo->NumChannels значение FileHeader->channels
229   Записывает в QualityInfo->SampleDataSize значение FileHeader->frame_count * QualityInfo->NumChannels * sizeof(int16)
230   Если (QualityInfo->SampleRate)
232     Записывает в QualityInfo->Duration значение (float)FileHeader->frame_count / QualityInfo->SampleRate
236 Возвращает true
```

<a id="sym-1518993"></a>

## FRadAudioInfo::CreateDecoder

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 241 · function

```
bool FRadAudioInfo::CreateDecoder()
```

AST · строки 241–283

```
243 Вызывает check(SrcBufferOffset == 0)
245 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(SrcBufferData, SrcBufferDataSize);
246 Если (FileHeader == nullptr)
248   Возвращает false
251 Объявляет — uint32 DecoderMemoryNeeded = 0;
252 Если (RadAGetMemoryNeededToOpen(SrcBufferData, SrcBufferDataSize, &DecoderMemoryNeeded) != 0)
254   Вызывает UE_LOGF(LogRadAudioDecoder, Error, "Invalid/insufficient data in FRadAudioInfo::CreateDecoder - bad buffer passed / bad cook? Size = %d", SrcBufferDataSize)
255   Если (SrcBufferDataSize > 8)
257     Вызывает UE_LOGF(LogRadAudioDecoder, Error, "First 8 bytes: 0x%llx", *(uint64*)SrcBufferData)
259   Возвращает false
262 Объявляет — uint32 TotalMemory = DecoderMemoryNeeded + sizeof(RadAudioDecoder);
267 Вызывает RawMemory.SetNumZeroed(TotalMemory)
268 Записывает в Decoder значение (RadAudioDecoder*)RawMemory.GetData()
271 Объявляет — RadAContainer* Container = Decoder->Container();
273 Если (RadAOpenDecoder(SrcBufferData, SrcBufferDataSize, Container, DecoderMemoryNeeded) == 0)
275   Вызывает UE_LOGF(LogRadAudioDecoder, Error, "Failed to open decoder, likely corrupted data.")
276   Вызывает RawMemory.Empty()
277   Возвращает false
281 Записывает в SrcBufferOffset значение RadAGetBytesToOpen(FileHeader)
282 Возвращает true
```

<a id="sym-1518994"></a>

## FRadAudioInfo::GetFrameSize

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 287 · function

```
int32 FRadAudioInfo::GetFrameSize()
```

AST · строки 287–304

```
289 Объявляет — uint32 BufferSizeNeeded = 0;
290 Объявляет — RadAExamineBlockResult Result = RadAExamineBlock(Decoder->Container(), SrcBufferData + SrcBufferOffset, SrcBufferDataSize - SrcBufferOffset, &BufferSizeNeeded);
292 Если (Result != RadAExamineBlockResult::Valid || BufferSizeNeeded > INT_MAX)
296   Записывает в bErrorStateLatch значение true
300   Возвращает 0
303 Возвращает (int32)BufferSizeNeeded
```

<a id="sym-1518995"></a>

## FRadAudioInfo::Decode

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 308 · function

```
FDecodeResult FRadAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

AST · строки 308–485

```
310 Объявляет — uint32 RemnOutputFrames = OutputPCMDataSize / SampleStride;
311 Объявляет — uint32 RemnCompressedDataSize = CompressedDataSize;
312 Объявляет — const uint8* CompressedDataEnd = CompressedData + CompressedDataSize;
316 Объявляет — TArray<float> DeinterleavedDecodeBuffer;
324 Цикл с условием — while (RemnOutputFrames)
327   Если (Decoder->OutputReservoirReadFrames < Decoder->OutputReservoirValidFrames)
329     Объявляет — uint32 AvailableFrames = Decoder->OutputReservoirValidFrames - Decoder->OutputReservoirReadFrames;
330     Объявляет — uint32 CopyFrames = FMath::Min(AvailableFrames, RemnOutputFrames);
332     Объявляет — uint32 CopyByteCount = SampleStride * CopyFrames;
333     Объявляет — uint32 CopyOffset = SampleStride * Decoder->OutputReservoirReadFrames;
334     Вызывает FMemory::Memcpy(OutPCMData, OutputReservoir.GetData() + CopyOffset, CopyByteCount)
336     Обновляет Decoder->OutputReservoirReadFrames операцией += с CopyFrames
337     Обновляет RemnOutputFrames операцией -= с CopyFrames
338     Обновляет OutPCMData операцией += с CopyByteCount
340     Если (RemnOutputFrames == 0)
343       Выходит из ближайшего цикла или switch — break;
347   Если (RemnCompressedDataSize == 0)
350     Выходит из ближайшего цикла или switch — break;
353   Объявляет — uint32 CompressedBytesNeeded = 0;
354   Объявляет — RadAExamineBlockResult BlockResult = RadAExamineBlock(Decoder->Container(), CompressedData, RemnCompressedDataSize, &CompressedBytesNeeded);
356   Если (BlockResult != RadAExamineBlockResult::Valid)
359     Вызывает UE_LOGF(LogRadAudioDecoder, Warning, "Invalid block in FRadAudioInfo::Decode: Result = %d, RemnSize = %d", EnumToUnderlyingType(BlockResult), RemnCompressedDataSize)
360     Если (RemnCompressedDataSize >= 8)
362       Вызывает UE_LOGF(LogRadAudioDecoder, Warning, "First 8 bytes of buffer: 0x%02x 0x%02x 0x%02x 0x%02x:0x%02x 0x%02x 0x%02x 0x%02x", CompressedData[0], CompressedData[1], CompressedData[2], CompressedData[3], CompressedData[4], CompressedData[5], CompressedData[6], CompressedData[7])
365     Выходит из ближайшего цикла или switch — break;
371   Если (DeinterleavedDecodeBuffer.Num() == 0)
373     Вызывает DeinterleavedDecodeBuffer.AddUninitialized(RadADecodeBlock_MaxOutputFrames * NumChannels)
376   Объявляет — size_t CompressedDataConsumed = 0;
377   Объявляет — int16 DecodeResult = RadADecodeBlock(Decoder->Container(), CompressedData, RemnCompressedDataSize, DeinterleavedDecodeBuffer.GetData(), RadADecodeBlock_MaxOutputFrames, &CompressedDataConsumed);
378   Если (DecodeResult == RadADecodeBlock_Error)
380     Вызывает UE_LOGF(LogRadAudioDecoder, Error, "Failed to decode block that passed validation checks, corrupted buffer?")
381     Записывает в bErrorStateLatch значение true
382     Возвращает FDecodeResult()
384   Иначе
384     Если (DecodeResult == RadADecodeBlock_Done)
387       Выходит из ближайшего цикла или switch — break;
390   Обновляет CompressedData операцией += с CompressedDataConsumed
391   Обновляет RemnCompressedDataSize операцией -= с CompressedDataConsumed
394   Объявляет — int16 DecodeResultOffset = 0;
397   Если (Decoder->ConsumeFrameCount)
399     Объявляет — int16 ConsumedThisTime = DecodeResult;
400     Если (Decoder->ConsumeFrameCount < DecodeResult)
402       Записывает в ConsumedThisTime значение (int16)Decoder->ConsumeFrameCount
405     Если (ConsumedThisTime)
407       Записывает в DecodeResultOffset значение ConsumedThisTime
408       Обновляет DecodeResult операцией -= с ConsumedThisTime
410     Обновляет Decoder->ConsumeFrameCount операцией -= с ConsumedThisTime
414   Если (DecodeResult == 0)
416     Переходит к следующей итерации — continue;
420   Объявляет — int16* InterleaveDestination = (int16_t*)OutPCMData;
421   Если (RemnOutputFrames < RadADecodeBlock_MaxOutputFrames)
424     Если (OutputReservoir.Num() == 0)
426       Вызывает OutputReservoir.AddUninitialized(RadADecodeBlock_MaxOutputFrames * SampleStride)
428     Записывает в InterleaveDestination значение (int16*)OutputReservoir.GetData()
434   Ветка препроцессора — #ifdef RADA_HAS_INTERLEAVING
435     Объявляет — const float* DeinterleavedSources[RADA_MAX_CHANNELS];
436     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
438       Записывает в DeinterleavedSources[ChannelIdx] значение DeinterleavedDecodeBuffer.GetData() + RadADecodeBlock_MaxOutputFrames * ChannelIdx + DecodeResultOffset
440     Вызывает RadAInterleave(InterleaveDestination, DeinterleavedSources, NumChannels, DecodeResult)
442     Ветка препроцессора — #else
443       Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
445         Объявляет — const float* InBuffer = DeinterleavedDecodeBuffer.GetData() + RadADecodeBlock_MaxOutputFrames*ChannelIdx + DecodeResultOffset;
447         Цикл — for (int32 SampleIdx = 0; SampleIdx < DecodeResult; SampleIdx++)
449           Объявляет — float InBufferFloat = InBuffer[SampleIdx] * 32768.0f;
450           Если (InBufferFloat > 32767)
452             Записывает в InBufferFloat значение 32767
454           Иначе
454             Если (InBufferFloat < -32768)
456               Записывает в InBufferFloat значение -32768
459           Записывает в InterleaveDestination[ChannelIdx + (SampleIdx * NumChannels)] значение (int16)InBufferFloat
464   Если (InterleaveDestination == (int16*)OutputReservoir.GetData())
466     Записывает в Decoder->OutputReservoirValidFrames значение DecodeResult
467     Записывает в Decoder->OutputReservoirReadFrames значение 0
470   Иначе
473     Обновляет RemnOutputFrames операцией -= с DecodeResult
474     Обновляет OutPCMData операцией += с DecodeResult*SampleStride
480 Объявляет — FDecodeResult Result;
481 Записывает в Result.NumPcmBytesProduced значение OutputPCMDataSize - (RemnOutputFrames * SampleStride)
482 Записывает в Result.NumAudioFramesProduced значение Result.NumPcmBytesProduced / SampleStride
483 Записывает в Result.NumCompressedBytesConsumed значение CompressedDataSize - RemnCompressedDataSize
484 Возвращает Result
```

<a id="sym-1518996"></a>

## FRadAudioInfo::HasError

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 487 · function

```
bool FRadAudioInfo::HasError() const
```

AST · строки 487–490

```
489 Возвращает bErrorStateLatch || Super::HasError()
```

<a id="sym-1518997"></a>

## FRadAudioDecoderModule::StartupModule

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 497 · function

```
void FRadAudioDecoderModule::StartupModule()
```

AST · строки 497–500

```
499 Записывает в Factory значение MakeUnique<FSimpleAudioInfoFactory>([] { return new FRadAudioInfo(); }, Audio::NAME_RADA)
```

<a id="sym-1518998"></a>

## FRadAudioDecoderModule::StartupModule::__anon719137730102

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 499 · function

```
FRadAudioDecoderModule::StartupModule::__anon719137730102
```

Лямбда AST · строки 499–499

```
499 Захват лямбды — []
499 Возвращает new FRadAudioInfo()
```

<a id="sym-1518999"></a>

## FRadAudioDecoderModule::ShutdownModule

Source/Runtime/RadAudioCodec/Module/Private/RadAudioInfo.cpp, строка 502 · function

```
void FRadAudioDecoderModule::ShutdownModule()
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-1519000"></a>

## FRadAudioInfo::FRadAudioInfo

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 15 · prototype

```
FRadAudioInfo::FRadAudioInfo()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518986)


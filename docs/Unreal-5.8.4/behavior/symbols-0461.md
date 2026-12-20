# Записи 460001–461000

[По модулям](README.md) · [Предыдущий том](symbols-0460.md) · [Следующий том](symbols-0462.md)

<a id="sym-460001"></a>

## UE::MediaViewer::Private::FTextureSampleCache::IsValid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 296 · function

```
bool UE::MediaViewer::Private::FTextureSampleCache::IsValid() const
```

Возвращает результат TextureWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает TextureWeak.IsValid()
```

<a id="sym-460002"></a>

## UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 301 · function

```
const FLinearColor * UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor(const FIntPoint & InPixelCoordinates,uint8 InMipLevel,const TOptional<FTimespan> & InTime)
```

AST с фрагментами · строки 301–370

```
303 Если (!CVarMediaViewerEnableColorPicker.GetValueOnAnyThread())
305   Возвращает nullptr
308 Объявляет — UTexture* Texture = TextureWeak.Get();
310 Если (!Texture || !SampleResource)
312   Возвращает nullptr
319 Если (SampleResource->ShouldSample(InPixelCoordinates, InMipLevel, InTime))
322   Если (!RenderTarget)
324     Записывает в RenderTarget значение FMediaViewerUtils::CreateRenderTarget( FIntPoint(SampleRTSize, SampleRTSize), /* Transparent */ true, SampleRTFormat )
336   Если (RenderTarget && SampleResource->TryReservePump())
338     Вызывает ENQUEUE_RENDER_COMMAND(MediaViewerSamplePixel) ( [ResourceWeak = SampleResource.ToWeakPtr(), SourceWeak = TWeakObjectPtr<UTexture>(Texture), IntermediateWeak = TWeakObjectPtr<UTextureRenderTarget2D>(RenderTarget), InPixelCoordinates, InMipLevel, InTime] (FRHICommandListImmediate& RHICmdList) { TSharedPtr<FMediaViewerTextureSampleResource> Resource = ResourceWeak.Pin(); if (!Resource.IsValid()) { return; } ON_SCOPE_EXIT { Resource->ReleasePumpReservation_RenderThread(); }; UTexture* Source = SourceWeak.Get(); UTextureRenderTarget2D* Intermediate = IntermediateWeak.Get(); if (!Source || !Intermediate) { return; } Resource->Pump_RenderThread(RHICmdList, Source, Intermediate, InPixelCoordinates, InMipLevel, InTime); } )
369 Возвращает SampleResource->TryGetCachedColor()
```

<a id="sym-460003"></a>

## UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor::__anon615643000302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 345 · function

```
UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor::__anon615643000302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 345–364

```
340 Захват лямбды — [ResourceWeak = SampleResource.ToWeakPtr(), SourceWeak = TWeakObjectPtr<UTexture>(Texture), IntermediateWeak = TWeakObjectPtr<UTextureRenderTarget2D>(RenderTarget), InPixelCoordinates, InMipLevel, InTime]
346 Объявляет — TSharedPtr<FMediaViewerTextureSampleResource> Resource = ResourceWeak.Pin();
348 Если (!Resource.IsValid())
350   Завершает вызов без значения
353 Операция — ON_SCOPE_EXIT { Resource->ReleasePumpReservation_RenderThread(); }
355 Объявляет — UTexture* Source = SourceWeak.Get();
356 Объявляет — UTextureRenderTarget2D* Intermediate = IntermediateWeak.Get();
358 Если (!Source || !Intermediate)
360   Завершает вызов без значения
363 Вызывает Resource->Pump_RenderThread(RHICmdList, Source, Intermediate, InPixelCoordinates, InMipLevel, InTime)
```

<a id="sym-460004"></a>

## UE::MediaViewer::Private::FTextureSampleCache::MarkDirty

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 372 · function

```
void UE::MediaViewer::Private::FTextureSampleCache::MarkDirty()
```

AST · строки 372–378

```
374 Если (SampleResource)
376   Вызывает SampleResource->MarkDirty()
```

<a id="sym-460005"></a>

## UE::MediaViewer::Private::FTextureSampleCache::Invalidate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 380 · function

```
void UE::MediaViewer::Private::FTextureSampleCache::Invalidate()
```

AST · строки 380–400

```
382 Если (!SampleResource)
384   Завершает вызов без значения
387 Вызывает SampleResource->Invalidate()
391 Вызывает ENQUEUE_RENDER_COMMAND(MediaViewerCancelReadback)( [ResourceWeak = SampleResource.ToWeakPtr()](FRHICommandListImmediate&) { if (const TSharedPtr<FMediaViewerTextureSampleResource> Resource = ResourceWeak.Pin()) { Resource->CancelInFlight_RenderThread(); } } )
```

<a id="sym-460006"></a>

## UE::MediaViewer::Private::FTextureSampleCache::Invalidate::__anon615643000402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 393 · function

```
UE::MediaViewer::Private::FTextureSampleCache::Invalidate::__anon615643000402(FRHICommandListImmediate&)
```

Лямбда AST · строки 393–398

```
392 Захват лямбды — [ResourceWeak = SampleResource.ToWeakPtr()]
394 Если (const TSharedPtr<FMediaViewerTextureSampleResource> Resource = ResourceWeak.Pin())
396   Вызывает Resource->CancelInFlight_RenderThread()
```

<a id="sym-460007"></a>

## UE::MediaViewer::Private::FTextureSampleCache::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 402 · function

```
FString UE::MediaViewer::Private::FTextureSampleCache::GetReferencerName() const
```

AST · строки 402–406

```
404 Объявляет — static const FString ReferencerName = TEXT("FTextureSampleCache");
405 Возвращает ReferencerName
```

<a id="sym-460008"></a>

## UE::MediaViewer::Private::FTextureSampleCache::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 408 · function

```
void UE::MediaViewer::Private::FTextureSampleCache::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 408–414

```
410 Если (RenderTarget)
412   Вызывает InCollector.AddReferencedObject(RenderTarget)
```

<a id="sym-460009"></a>

## UE::MediaViewer::Private::FTextureSampleCache::UE_NONCOPYABLE

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 39 · prototype

```
UE::MediaViewer::Private::FTextureSampleCache::UE_NONCOPYABLE(FTextureSampleCache)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-460010"></a>

## UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 46 · prototype

```
UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache(TNotNull<UTexture * > InTexture,EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0460.md#sym-459997)

Комментарий исходника

```
Constructs a cache that samples colors from the given texture.
@param InTexture     Source texture; held weakly, sampling no-ops once it's GC'd.
@param InPixelFormat Reserved; currently unused (path normalizes through RTF_RGBA16f).
```

<a id="sym-460011"></a>

## UE::MediaViewer::Private::FTextureSampleCache::IsValid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 52 · prototype

```
bool UE::MediaViewer::Private::FTextureSampleCache::IsValid() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460001)

Комментарий исходника

```
Returns true if the source texture is still alive.
```

<a id="sym-460012"></a>

## UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 69 · prototype

```
const FLinearColor * UE::MediaViewer::Private::FTextureSampleCache::GetPixelColor(const FIntPoint & InPixelCoordinates,uint8 InMipLevel=0,const TOptional<FTimespan> & InTime={})
```

[Разбор связанной реализации](symbols-0461.md#sym-460002)

Комментарий исходника

```
Returns the last sampled color, kicking a new readback if coordinates,
mip level, or media time differ from the cached sample. Non-blocking.
Out-of-bounds coordinates are clamped on the render thread.

@param InPixelCoordinates Coordinates in mip 0 space. Internally shifted
                          to the target mip's dimensions before sampling.
@param InMipLevel         Mip to sample. Clamped to the source's mip range;
                          the picker tracks the viewer's displayed mip so
                          visibility-provider sources sample fresh data.
@param InTime             Optional media time; forces a new sample on frame
                          changes at the same pixel for time-varying sources.
@return Pointer to the last published color, or nullptr if no sample has
        completed yet. Valid until the next call on this cache.
```

<a id="sym-460013"></a>

## UE::MediaViewer::Private::FTextureSampleCache::MarkDirty

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 72 · prototype

```
void UE::MediaViewer::Private::FTextureSampleCache::MarkDirty()
```

[Разбор связанной реализации](symbols-0461.md#sym-460004)

Комментарий исходника

```
Forces the next GetPixelColor to kick a fresh readback even if coords/time match.
```

<a id="sym-460014"></a>

## UE::MediaViewer::Private::FTextureSampleCache::Invalidate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 80 · prototype

```
void UE::MediaViewer::Private::FTextureSampleCache::Invalidate()
```

[Разбор связанной реализации](symbols-0461.md#sym-460005)

Комментарий исходника

```
Clears the cached sample and discards the result of any in-flight readback
so it cannot republish a stale color. The submitted GPU work itself is not
aborted; it completes and writes into the staging texture, which is then
reused by the next EnqueueCopy.
```

<a id="sym-460015"></a>

## UE::MediaViewer::Private::FTextureSampleCache::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 83 · prototype

```
FString UE::MediaViewer::Private::FTextureSampleCache::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460007)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-460016"></a>

## UE::MediaViewer::Private::FTextureSampleCache::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.h, строка 84 · prototype

```
void UE::MediaViewer::Private::FTextureSampleCache::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0461.md#sym-460008)

<a id="sym-460017"></a>

## UE::MediaViewer::Private::FViewportImageViewer::FViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 22 · function

```
UE::MediaViewer::Private::FViewportImageViewer::FViewportImageViewer(const FMediaImageViewerInfo & InImageInfo)
```

AST · строки 22–28

```
23 Инициализирует — : FMediaImageViewer(InImageInfo) , RenderState(ERenderState::NotRendered) , bResizeTargetToViewport(false)
27 Обновляет DrawEffects операцией |= с ESlateDrawEffect::InvertAlpha | ESlateDrawEffect::PreMultipliedAlpha | ESlateDrawEffect::NoGamma
```

<a id="sym-460018"></a>

## UE::MediaViewer::Private::FViewportImageViewer::~FViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 30 · function

```
UE::MediaViewer::Private::FViewportImageViewer::~FViewportImageViewer()
```

AST · строки 30–34

```
31 Пустое тело функции.
```

<a id="sym-460019"></a>

## UE::MediaViewer::Private::FViewportImageViewer::IsValid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 36 · function

```
bool UE::MediaViewer::Private::FViewportImageViewer::IsValid() const
```

AST · строки 36–39

```
38 Возвращает FMediaImageViewer::IsValid() && !!GetViewport()
```

<a id="sym-460020"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 41 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FViewportImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 41–82

```
43 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
45   Возвращает {}
48 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
50   Вызывает SampleCache->Invalidate()
51   Возвращает {}
54 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
56   Вызывает SampleCache->Invalidate()
57   Возвращает {}
60 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
62 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
64   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
67 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
69   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
72 Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords))
74   Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
75   Вызывает PixelColorVariant.Set<FLinearColor>(*PixelColor)
76   Записывает в PixelColorVariant.Get<FLinearColor>().A значение 1.f - PixelColorVariant.Get<FLinearColor>().A
78   Возвращает PixelColorVariant
81 Возвращает {}
```

<a id="sym-460021"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 84 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FViewportImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 84–90

```
86 Возвращает MakeShared<FStructOnScope>( FViewportImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FViewportImageViewerSettings&>(ViewportSettings)) )
```

<a id="sym-460022"></a>

## UE::MediaViewer::Private::FViewportImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 92 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 92–100

```
94 Если (RenderState == ERenderState::NotRendered || ViewportSettings.bRealTime)
96   Вызывает RequestRender(/* Update render target size */ true)
99 Вызывает FMediaImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-460023"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 102 · function

```
FString UE::MediaViewer::Private::FViewportImageViewer::GetReferencerName() const
```

AST · строки 102–106

```
104 Объявляет — static const FString ReferencerName = TEXT("FViewportImageViewer");
105 Возвращает ReferencerName
```

<a id="sym-460024"></a>

## UE::MediaViewer::Private::FViewportImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 108 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 108–116

```
110 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
112 Вызывает InCollector.AddPropertyReferencesWithStructARO( FViewportImageViewerSettings::StaticStruct(), &ViewportSettings )
```

<a id="sym-460025"></a>

## UE::MediaViewer::Private::FViewportImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 118 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 118–126

```
120 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
122 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
124   Вызывает OnMirrored()
```

<a id="sym-460026"></a>

## UE::MediaViewer::Private::FViewportImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 128 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::OnMirrored()
```

AST · строки 128–134

```
130 Если (SampleCache.IsValid())
132   Вызывает SampleCache->Invalidate()
```

<a id="sym-460027"></a>

## UE::MediaViewer::Private::FViewportImageViewer::CreateBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 136 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::CreateBrush()
```

AST · строки 136–153

```
138 Объявляет — FViewport* Viewport = GetViewport();
140 Если (!Viewport)
142   Завершает вызов без значения
145 Записывает в ImageInfo.Size значение Viewport->GetSizeXY()
147 Объявляет — UTextureRenderTarget2D* RenderTarget = FMediaViewerUtils::CreateRenderTarget(ImageInfo.Size, /* Transparent */ false);
148 Записывает в ViewportSettings.RenderTarget значение RenderTarget
150 Записывает в Brush значение MakeShared<FSlateImageBrush>(RenderTarget, FVector2D(RenderTarget->GetSurfaceWidth(), RenderTarget->GetSurfaceDepth()))
152 Записывает в SampleCache значение MakeShared<FTextureSampleCache>(RenderTarget, RenderTarget->GetFormat())
```

<a id="sym-460028"></a>

## UE::MediaViewer::Private::FViewportImageViewer::RenderViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 155 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::RenderViewport(TNotNull<FViewport * > InViewport,TNotNull<UTextureRenderTarget2D * > InRenderTarget,FRenderComplete InRenderComplete,bool bResizeTargetToViewport)
```

AST · строки 155–221

```
158 Если (bResizeTargetToViewport)
160   Объявляет — const FIntPoint ViewportSize = InViewport->GetSizeXY();
162   Если (ViewportSize.X != InRenderTarget->GetSurfaceWidth() || ViewportSize.Y != InRenderTarget->GetSurfaceHeight())
165     Вызывает InRenderTarget->ResizeTarget(ViewportSize.X, ViewportSize.Y)
169 Вызывает ENQUEUE_RENDER_COMMAND(CopyViewportRenderTarget)( [Viewport = InViewport, RenderTarget = InRenderTarget, InRenderComplete](FRHICommandListImmediate& InRHICmdList) { FTextureRenderTargetResource* RenderTargetResource = RenderTarget->GetRenderTargetResource(); if (!RenderTargetResource) { InRenderComplete.ExecuteIfBound(false); return; } FRDGBuilder GraphBuilder(InRHICmdList); FRDGTexture* InputTexture = Viewport->GetRenderTargetTexture(GraphBuilder); if (!InputTexture) { InRenderComplete.ExecuteIfBound(false); return; } constexpr int32 MinDimension = 3; if (InputTexture->Desc.Extent.X < MinDimension || InputTexture->Desc.Extent.Y < MinDimension) { InRenderComplete.ExecuteIfBound(false); return; } FRDGTexture* OutputTexture = RenderTargetResource->GetRenderTargetTexture(GraphBuilder); if (!OutputTexture) { InRenderComplete.ExecuteIfBound(false); return; } if (OutputTexture->Desc.Extent.X < MinDimension || OutputTexture->Desc.Extent.Y < MinDimension) { InRenderComplete.ExecuteIfBound(false); return; } const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); AddDrawTexturePass(GraphBuilder, GlobalShaderMap, InputTexture, OutputTexture, FRDGDrawTextureInfo()); GraphBuilder.Execute(); InRenderComplete.ExecuteIfBound(true); } )
```

<a id="sym-460029"></a>

## UE::MediaViewer::Private::FViewportImageViewer::RenderViewport::__anon77a40b4e0102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 171 · function

```
UE::MediaViewer::Private::FViewportImageViewer::RenderViewport::__anon77a40b4e0102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 171–219

```
170 Захват лямбды — [Viewport = InViewport, RenderTarget = InRenderTarget, InRenderComplete]
172 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTarget->GetRenderTargetResource();
174 Если (!RenderTargetResource)
176   Вызывает InRenderComplete.ExecuteIfBound(false)
177   Завершает вызов без значения
180 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
182 Объявляет — FRDGTexture* InputTexture = Viewport->GetRenderTargetTexture(GraphBuilder);
184 Если (!InputTexture)
186   Вызывает InRenderComplete.ExecuteIfBound(false)
187   Завершает вызов без значения
190 Объявляет — constexpr int32 MinDimension = 3;
192 Если (InputTexture->Desc.Extent.X < MinDimension || InputTexture->Desc.Extent.Y < MinDimension)
194   Вызывает InRenderComplete.ExecuteIfBound(false)
195   Завершает вызов без значения
198 Объявляет — FRDGTexture* OutputTexture = RenderTargetResource->GetRenderTargetTexture(GraphBuilder);
200 Если (!OutputTexture)
202   Вызывает InRenderComplete.ExecuteIfBound(false)
203   Завершает вызов без значения
206 Если (OutputTexture->Desc.Extent.X < MinDimension || OutputTexture->Desc.Extent.Y < MinDimension)
208   Вызывает InRenderComplete.ExecuteIfBound(false)
209   Завершает вызов без значения
212 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
214 Вызывает AddDrawTexturePass(GraphBuilder, GlobalShaderMap, InputTexture, OutputTexture, FRDGDrawTextureInfo())
216 Вызывает GraphBuilder.Execute()
218 Вызывает InRenderComplete.ExecuteIfBound(true)
```

<a id="sym-460030"></a>

## UE::MediaViewer::Private::FViewportImageViewer::RequestRender

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 223 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::RequestRender(bool bInResizeTargetToViewport)
```

AST · строки 223–236

```
225 Записывает в bInvalidatedMipTexture значение true
226 Записывает в RenderState значение ERenderState::Invalidated
227 Записывает в bResizeTargetToViewport значение bResizeTargetToViewport || bInResizeTargetToViewport
229 Если (!OnEndFrameRTHandle.IsValid())
231   Записывает в OnEndFrameRTHandle значение FCoreDelegates::OnEndFrameRT.AddSP( this, &FViewportImageViewer::ConditionallyRequestRender )
```

<a id="sym-460031"></a>

## UE::MediaViewer::Private::FViewportImageViewer::ConditionallyRequestRender

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 238 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::ConditionallyRequestRender()
```

AST · строки 238–263

```
240 Если (RenderState == ERenderState::RenderQueued)
242   Завершает вызов без значения
245 Объявляет — FViewport* Viewport = GetViewport();
247 Если (!Viewport || !::IsValid(ViewportSettings.RenderTarget))
249   Завершает вызов без значения
252 Записывает в ImageInfo.Size значение Viewport->GetSizeXY()
254 Вызывает RenderViewport( TNotNull<FViewport*>(Viewport), TNotNull<UTextureRenderTarget2D*>(ViewportSettings.RenderTarget), FRenderComplete::CreateSP(this, &FViewportImageViewer::OnRenderComplete), bResizeTargetToViewport )
261 Записывает в RenderState значение ERenderState::RenderQueued
262 Записывает в bResizeTargetToViewport значение false
```

<a id="sym-460032"></a>

## UE::MediaViewer::Private::FViewportImageViewer::OnRenderComplete

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.cpp, строка 265 · function

```
void UE::MediaViewer::Private::FViewportImageViewer::OnRenderComplete(bool bInSuccess)
```

AST · строки 265–271

```
267 Если (bInSuccess && SampleCache.IsValid())
269   Вызывает SampleCache->MarkDirty()
```

<a id="sym-460033"></a>

## UE::MediaViewer::Private::FViewportImageViewer::FViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 38 · prototype

```
UE::MediaViewer::Private::FViewportImageViewer::FViewportImageViewer(const FMediaImageViewerInfo & InImageInfo)
```

[Разбор связанной реализации](symbols-0461.md#sym-460017)

<a id="sym-460034"></a>

## UE::MediaViewer::Private::FViewportImageViewer::IsValid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 43 · prototype

```
bool UE::MediaViewer::Private::FViewportImageViewer::IsValid() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460019)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-460035"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 44 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FViewportImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460020)

<a id="sym-460036"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 45 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FViewportImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460021)

<a id="sym-460037"></a>

## UE::MediaViewer::Private::FViewportImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 46 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0461.md#sym-460026)

<a id="sym-460038"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 50 · prototype

```
FString UE::MediaViewer::Private::FViewportImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460023)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-460039"></a>

## UE::MediaViewer::Private::FViewportImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 51 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0461.md#sym-460024)

<a id="sym-460040"></a>

## UE::MediaViewer::Private::FViewportImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 55 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0461.md#sym-460025)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-460041"></a>

## UE::MediaViewer::Private::FViewportImageViewer::RenderViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 66 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::RenderViewport(TNotNull<FViewport * > InViewport,TNotNull<UTextureRenderTarget2D * > InRenderTarget,FRenderComplete InRenderComplete,bool bResizeTargetToViewport=true)
```

[Разбор связанной реализации](symbols-0461.md#sym-460028)

<a id="sym-460042"></a>

## UE::MediaViewer::Private::FViewportImageViewer::GetViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 75 · prototype

```
FViewport * UE::MediaViewer::Private::FViewportImageViewer::GetViewport() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-460043"></a>

## UE::MediaViewer::Private::FViewportImageViewer::CreateBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 77 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::CreateBrush()
```

[Разбор связанной реализации](symbols-0461.md#sym-460027)

<a id="sym-460044"></a>

## UE::MediaViewer::Private::FViewportImageViewer::RequestRender

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 79 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::RequestRender(bool bInResizeTargetToViewport)
```

[Разбор связанной реализации](symbols-0461.md#sym-460030)

<a id="sym-460045"></a>

## UE::MediaViewer::Private::FViewportImageViewer::ConditionallyRequestRender

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 81 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::ConditionallyRequestRender()
```

[Разбор связанной реализации](symbols-0461.md#sym-460031)

<a id="sym-460046"></a>

## UE::MediaViewer::Private::FViewportImageViewer::OnRenderComplete

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 83 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::OnRenderComplete(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0461.md#sym-460032)

<a id="sym-460047"></a>

## UE::MediaViewer::Private::FViewportImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ViewportImageViewer.h, строка 86 · prototype

```
void UE::MediaViewer::Private::FViewportImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0461.md#sym-460022)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-460048"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.cpp, строка 17 · function

```
UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

AST · строки 17–20

```
18 Инициализирует — : FLevelEditorViewportGroup(InLibrary, FGuid::NewGuid())
19 Пустое тело функции.
```

<a id="sym-460049"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.cpp, строка 22 · function

```
UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGuid)
```

AST · строки 22–32

```
24 Инициализирует — : FMediaViewerLibraryDynamicGroup( InLibrary, InGuid, LOCTEXT("LevelEditorViewports", "Editor Viewports"), LOCTEXT("LevelEditorViewportsTooltip", "The viewports available in the Level Editor."), FGenerateItems::CreateStatic(&FLevelEditorViewportGroup::GetLevelEditorViewportItems) )
31 Пустое тело функции.
```

<a id="sym-460050"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::GetLevelEditorViewportItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.cpp, строка 34 · function

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FLevelEditorViewportGroup::GetLevelEditorViewportItems()
```

AST · строки 34–93

```
36 Объявляет — TArray<TSharedRef<FMediaViewerLibraryItem>> LevelEditorViewportItems;
38 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor");
40 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
42 Если (!LevelEditor.IsValid())
44   Возвращает LevelEditorViewportItems
47 Объявляет — TMap<int32, TArray<TSharedPtr<SLevelViewport>>> Viewports = LevelEditor->GetViewportsByTab();
49 Объявляет — TSet<FGuid> AddedViewportIds;
50 Вызывает AddedViewportIds.Reserve(Viewports.Num())
52 Перебор — for (const TPair<int32, TArray<TSharedPtr<SLevelViewport>>>& ViewportTabPair : Viewports)
54   Цикл — for (int32 Index = 0; Index < ViewportTabPair.Value.Num(); ++Index)
56     Объявляет — TSharedPtr<FSceneViewport> ActiveViewport = ViewportTabPair.Value[Index]->GetSharedActiveViewport();
58     Если (!ActiveViewport.IsValid())
60       Переходит к следующей итерации — continue;
63     Объявляет — const FIntPoint Size = ActiveViewport->GetSize();
65     Если (Size.X < 2 || Size.Y < 2)
67       Переходит к следующей итерации — continue;
70     Объявляет — const FString ConfigKey = FString::FromInt(ViewportTabPair.Key) + TEXT("_") + ViewportTabPair.Value[Index]->GetConfigKey().ToString();
72     Объявляет — const FGuid ViewportId = FLevelEditorViewportImageViewer::FItem::GetIdForViewport( ConfigKey, /* Create id if invalid */ false );
77     Объявляет — bool bAlreadyInSet = false;
78     Вызывает AddedViewportIds.Add(ViewportId, &bAlreadyInSet)
80     Если (bAlreadyInSet)
82       Переходит к следующей итерации — continue;
85     Если (ViewportId.IsValid())
87       Вызывает LevelEditorViewportItems.Add(MakeShared<FLevelEditorViewportImageViewer::FItem>(ViewportId, ConfigKey))
92 Возвращает LevelEditorViewportItems
```

<a id="sym-460051"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.h, строка 15 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460048)

<a id="sym-460052"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.h, строка 16 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportGroup::FLevelEditorViewportGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460049)

<a id="sym-460053"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::~FLevelEditorViewportGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.h, строка 18 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportGroup::~FLevelEditorViewportGroup()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460054"></a>

## UE::MediaViewer::Private::FLevelEditorViewportGroup::GetLevelEditorViewportItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/LevelEditorViewportGroup.h, строка 21 · prototype

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FLevelEditorViewportGroup::GetLevelEditorViewportItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460050)

<a id="sym-460055"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.cpp, строка 16 · function

```
UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

AST · строки 16–19

```
17 Инициализирует — : FMediaTextureGroup(InLibrary, FGuid::NewGuid())
18 Пустое тело функции.
```

<a id="sym-460056"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.cpp, строка 21 · function

```
UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGuid)
```

AST · строки 21–31

```
23 Инициализирует — : FMediaViewerLibraryDynamicGroup( InLibrary, InGuid, LOCTEXT("MediaTextures", "Media Textures"), LOCTEXT("MediaTexturesTooltip", "The available media textures."), FGenerateItems::CreateStatic(&FMediaTextureGroup::GetMediaTextureItems) )
30 Пустое тело функции.
```

<a id="sym-460057"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::GetMediaTextureItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.cpp, строка 33 · function

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FMediaTextureGroup::GetMediaTextureItems()
```

AST · строки 33–65

```
35 Объявляет — TArray<TSharedRef<FMediaViewerLibraryItem>> MediaTextureItems;
37 Объявляет — TSharedRef<FMediaTextureImageViewer::FFactory> Factory = MakeShared<FMediaTextureImageViewer::FFactory>();
39 Перебор — for (UMediaTexture* MediaTexture : TObjectRange<UMediaTexture>())
41   Если (MediaTexture->IsTemplate())
43     Переходит к следующей итерации — continue;
46   Если (MediaTexture->HasAssetUserDataOfClass(UMediaViewerUserData::StaticClass()))
48     Переходит к следующей итерации — continue;
51   Объявляет — constexpr int32 MinimumSize = 3;
53   Если (MediaTexture->GetSurfaceWidth() < MinimumSize || MediaTexture->GetSurfaceHeight() < MinimumSize)
55     Переходит к следующей итерации — continue;
58   Если (TSharedPtr<FMediaViewerLibraryItem> NewItem = Factory->CreateLibraryItem(TNotNull<UMediaTexture*>(MediaTexture)))
60     Вызывает MediaTextureItems.Add(NewItem.ToSharedRef())
64 Возвращает MediaTextureItems
```

<a id="sym-460058"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.h, строка 15 · prototype

```
UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460055)

<a id="sym-460059"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.h, строка 16 · prototype

```
UE::MediaViewer::Private::FMediaTextureGroup::FMediaTextureGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460056)

<a id="sym-460060"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::~FMediaTextureGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.h, строка 18 · prototype

```
UE::MediaViewer::Private::FMediaTextureGroup::~FMediaTextureGroup()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460061"></a>

## UE::MediaViewer::Private::FMediaTextureGroup::GetMediaTextureItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTextureGroup.h, строка 21 · prototype

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FMediaTextureGroup::GetMediaTextureItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460057)

<a id="sym-460062"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.cpp, строка 19 · function

```
UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

AST · строки 19–22

```
20 Инициализирует — : FMediaTrackGroup(InLibrary, FGuid::NewGuid())
21 Пустое тело функции.
```

<a id="sym-460063"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.cpp, строка 24 · function

```
UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGuid)
```

AST · строки 24–34

```
26 Инициализирует — : FMediaViewerLibraryDynamicGroup( InLibrary, InGuid, LOCTEXT("MediaTracks", "Media Tracks"), LOCTEXT("MediaTracksTooltip", "The media textures from media tracks."), FGenerateItems::CreateStatic(&FMediaTrackGroup::GetMediaTrackItems) )
33 Пустое тело функции.
```

<a id="sym-460064"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::GetMediaTrackItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.cpp, строка 36 · function

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FMediaTrackGroup::GetMediaTrackItems()
```

AST · строки 36–66

```
38 Объявляет — TArray<TSharedRef<FMediaViewerLibraryItem>> MediaTrackItems;
40 Объявляет — TSharedRef<FMediaTextureImageViewer::FFactory> Factory = MakeShared<FMediaTextureImageViewer::FFactory>();
42 Перебор — for (UMovieSceneMediaSection* MediaSection : TObjectRange<UMovieSceneMediaSection>())
44   Если (MediaSection->IsTemplate() || !MediaSection->MediaTexture)
46     Переходит к следующей итерации — continue;
49   Если (TSharedPtr<FMediaViewerLibraryItem> NewItem = Factory->CreateLibraryItem(TNotNull<UMediaTexture*>(MediaSection->MediaTexture)))
51     Если (UMovieSceneMediaTrack* MediaTrack = Cast<UMovieSceneMediaTrack>(MediaSection->GetOuter()))
53       Объявляет — const FText DisplayName = MediaTrack->GetDisplayName();
55       Если (!DisplayName.IsEmpty())
57         Записывает в NewItem->Name значение DisplayName
61     Вызывает MediaTrackItems.Add(NewItem.ToSharedRef())
65 Возвращает MediaTrackItems
```

<a id="sym-460065"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.h, строка 15 · prototype

```
UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460062)

<a id="sym-460066"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.h, строка 16 · prototype

```
UE::MediaViewer::Private::FMediaTrackGroup::FMediaTrackGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460063)

<a id="sym-460067"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::~FMediaTrackGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.h, строка 18 · prototype

```
UE::MediaViewer::Private::FMediaTrackGroup::~FMediaTrackGroup()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460068"></a>

## UE::MediaViewer::Private::FMediaTrackGroup::GetMediaTrackItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaTrackGroup.h, строка 21 · prototype

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FMediaTrackGroup::GetMediaTrackItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460064)

<a id="sym-460069"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetDefaultGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 23 · function

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetDefaultGroupId() const
```

Границы Ctags · строки 23–26

```
25 Возвращает DefaultGroupId
```

<a id="sym-460070"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetHistoryGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 28 · function

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetHistoryGroupId() const
```

Границы Ctags · строки 28–31

```
30 Возвращает HistoryGroupId
```

<a id="sym-460071"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetSnapshotsGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 33 · function

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetSnapshotsGroupId() const
```

Границы Ctags · строки 33–36

```
35 Возвращает SnapshotGroupId
```

<a id="sym-460072"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::FMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 38 · function

```
UE::MediaViewer::Private::FMediaViewerLibrary::FMediaViewerLibrary()
```

AST · строки 38–63

```
40 Вызывает Groups.Add(MakeShared<FMediaViewerLibraryGroup>( GetDefaultGroupId(), LOCTEXT("DefaultGroup", "Pinned"), LOCTEXT("DefaultGroupTooltip", "Pinned items."), /* Dynamic */ false ))
47 Вызывает Groups.Add(MakeShared<FMediaViewerLibraryGroup>( GetSnapshotsGroupId(), LOCTEXT("Snapshots", "Snapshots"), LOCTEXT("SnapshotsTooltip", "Snapshots taken with the Media Viewer tool."), /* Dynamic */ false ))
54 Вызывает Groups.Add(MakeShared<FMediaViewerLibraryGroup>( GetHistoryGroupId(), LOCTEXT("History", "History"), FText::Format( LOCTEXT("HistoryTooltip", "Up to the last {0} viewed items."), FText::AsNumber(UE::MediaViewer::Private::MaxHistoryEntries) ), /* Dynamic */ false ))
```

<a id="sym-460073"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 65 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropGroup(const FGuid & InGroupId) const
```

AST · строки 65–70

```
67 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InGroupId);
69 Возвращает Group.IsValid() && !Group->IsDynamic()
```

<a id="sym-460074"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 72 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropItem(const FGroupItem & InItem) const
```

AST · строки 72–77

```
74 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InItem.GroupId);
76 Возвращает Group.IsValid() && !Group->IsDynamic()
```

<a id="sym-460075"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetGroups

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 79 · function

```
const TArray<TSharedRef<const FMediaViewerLibraryGroup>> & UE::MediaViewer::Private::FMediaViewerLibrary::GetGroups() const
```

Границы Ctags · строки 79–82

```
81 Возвращает reinterpret_cast<const TArray<TSharedRef<const FMediaViewerLibraryGroup>>&>(Groups)
```

<a id="sym-460076"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 84 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddGroup(const TSharedRef<FMediaViewerLibraryGroup> & InNewGroup)
```

AST · строки 84–105

```
86 Если (GetGroup(InNewGroup->GetId()).IsValid())
88   Возвращает false
91 Вызывает Groups.Add(InNewGroup)
93 Если (InNewGroup->IsDynamic())
95   Вызывает StaticCastSharedRef<FMediaViewerLibraryDynamicGroup>(InNewGroup)->GetOnItemsUpdated().AddSP( this, &FMediaViewerLibrary::OnChanged, EChangeType::GroupItemsChanged )
102 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::GroupAdded)
104 Возвращает true
```

<a id="sym-460077"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 107 · function

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::GetGroup(const FGuid & InGroupId) const
```

AST · строки 107–118

```
109 Перебор — for (const TSharedRef<FMediaViewerLibraryGroup>& Group : Groups)
111   Если (Group->GetId() == InGroupId)
113     Возвращает Group
117 Возвращает nullptr
```

<a id="sym-460078"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::EmptyGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 120 · function

```
int32 UE::MediaViewer::Private::FMediaViewerLibrary::EmptyGroup(const FGuid & InGroupId)
```

AST · строки 120–134

```
122 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InGroupId);
124 Если (!Group.IsValid())
126   Возвращает 0
129 Объявляет — const int32 Count = Group->Empty();
131 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemRemoved)
133 Возвращает Count
```

<a id="sym-460079"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 136 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveGroup(const FGuid & InGroupIdToRemove) const
```

AST · строки 136–146

```
138 Если (InGroupIdToRemove == GetDefaultGroupId() || InGroupIdToRemove == GetHistoryGroupId() || InGroupIdToRemove == GetSnapshotsGroupId())
140   Возвращает false
143 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InGroupIdToRemove);
145 Возвращает Group.IsValid() && !Group->IsDynamic()
```

<a id="sym-460080"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 148 · function

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::RemoveGroup(const FGuid & InGroupIdToRemove)
```

AST · строки 148–183

```
150 Если (!CanRemoveGroup(InGroupIdToRemove))
152   Возвращает nullptr
155 Объявляет — int32 GroupToRemoveIndex = INDEX_NONE;
157 Цикл — for (int32 Index = 0; Index < Groups.Num(); ++Index)
159   Если (Groups[Index]->GetId() == InGroupIdToRemove)
161     Записывает в GroupToRemoveIndex значение Index
162     Выходит из ближайшего цикла или switch — break;
166 Если (GroupToRemoveIndex == INDEX_NONE)
168   Возвращает nullptr
171 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> GroupToRemove = Groups[GroupToRemoveIndex];
173 Если (GroupToRemove->IsDynamic())
175   Вызывает StaticCastSharedPtr<FMediaViewerLibraryDynamicGroup>(GroupToRemove)->GetOnItemsUpdated().RemoveAll(this)
178 Вызывает Groups.RemoveAt(GroupToRemoveIndex)
180 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::GroupRemoved)
182 Возвращает GroupToRemove
```

<a id="sym-460081"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::FindItemByValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 185 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::FindItemByValue(FName InItemType,const FString & InStringValue) const
```

AST · строки 185–198

```
187 Перебор — for (const TPair<FGuid, TSharedRef<FMediaViewerLibraryItem>>& ItemPair : Items)
189   Объявляет — const TSharedRef<FMediaViewerLibraryItem>& Item = ItemPair.Value;
191   Если (Item->GetItemType() == InItemType && Item->GetStringValue() == InStringValue)
193     Возвращает Item
197 Возвращает nullptr
```

<a id="sym-460082"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 200 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::GetItem(const FGuid & InItemId) const
```

AST · строки 200–208

```
202 Если (const TSharedRef<FMediaViewerLibraryItem>* ItemPtr = Items.Find(InItemId))
204   Возвращает *ItemPtr
207 Возвращает nullptr
```

<a id="sym-460083"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetItemGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 210 · function

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::GetItemGroup(const FGuid & InItemId) const
```

AST · строки 210–226

```
212 Перебор — for (const TSharedRef<FMediaViewerLibraryGroup>& Group : Groups)
214   Если (Group->GetId() == GetHistoryGroupId() || Group->GetId() == GetSnapshotsGroupId())
216     Переходит к следующей итерации — continue;
219   Если (Group->ContainsItem(InItemId))
221     Возвращает Group
225 Возвращает nullptr
```

<a id="sym-460084"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 228 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem)
```

AST · строки 228–239

```
230 Объявляет — const FGuid& ItemId = InNewItem->GetId();
232 Если (!Items.Contains(ItemId))
234   Вызывает Items.Add(ItemId, InNewItem)
235   Возвращает true
238 Возвращает false
```

<a id="sym-460085"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 241 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItemToGroup(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,TOptional<FGuid> InTargetGroupId,int32 InIndex)
```

AST · строки 241–270

```
244 Объявляет — const FGuid& ItemId = InNewItem->GetId();
246 Если (InTargetGroupId != HistoryGroupId && GetItemGroup(InNewItem->GetId()).IsValid())
248   Возвращает false
251 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> TargetGroup = GetGroup(InTargetGroupId.Get(GetDefaultGroupId()));
253 Если (!TargetGroup.IsValid() || TargetGroup->IsDynamic())
255   Возвращает false
258 Если (TargetGroup->ContainsItem(ItemId))
260   Возвращает false
263 Вызывает Items.Add(ItemId, InNewItem)
265 Вызывает TargetGroup->AddItem(ItemId, InIndex)
267 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
269 Возвращает true
```

<a id="sym-460086"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 272 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItemBelowItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,const FGroupItem & InTargetItem)
```

AST · строки 272–307

```
274 Объявляет — const FGuid& ItemId = InNewItem->GetId();
276 Если (ItemId == InTargetItem.ItemId)
278   Возвращает false
281 Если (GetItemGroup(InNewItem->GetId()).IsValid())
283   Возвращает false
286 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> TargetGroup = GetGroup(InTargetItem.GroupId);
288 Если (!TargetGroup.IsValid() || TargetGroup->IsDynamic())
290   Возвращает false
293 Объявляет — const int32 TargetIndex = TargetGroup->FindItemIndex(InTargetItem.ItemId);
295 Если (TargetIndex == INDEX_NONE)
297   Возвращает false
300 Вызывает Items.Add(ItemId, InNewItem)
302 Вызывает TargetGroup->AddItem(ItemId, TargetIndex + 1)
304 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
306 Возвращает true
```

<a id="sym-460087"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 309 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemToGroup(const FGroupItem & InItemToMove,const FGuid & InTargetGroupId,int32 InIndex)
```

AST · строки 309–338

```
311 Если (InItemToMove.GroupId == InTargetGroupId)
313   Возвращает false
316 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> TargetGroup = GetGroup(InTargetGroupId);
318 Если (!TargetGroup.IsValid() || TargetGroup->IsDynamic())
320   Возвращает false
323 Если (TargetGroup->ContainsItem(InItemToMove.ItemId))
325   Возвращает false
328 Если (TSharedPtr<FMediaViewerLibraryGroup> CurrentGroup = GetGroup(InItemToMove.GroupId))
330   Вызывает CurrentGroup->RemoveItem(InItemToMove.ItemId)
333 Вызывает TargetGroup->AddItem(InItemToMove.ItemId, InIndex)
335 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
337 Возвращает true
```

<a id="sym-460088"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemWithinGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 340 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemWithinGroup(const FGroupItem & InItemToMove,int32 InIndex)
```

AST · строки 340–373

```
342 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InItemToMove.GroupId);
344 Если (!Group.IsValid() || Group->IsDynamic())
346   Возвращает false
349 Если (InIndex < 0 || InIndex > Group->GetItems().Num())
351   Возвращает false
354 Объявляет — const int32 ItemIndex = Group->FindItemIndex(InItemToMove.ItemId);
356 Если (ItemIndex == INDEX_NONE || ItemIndex == InIndex)
358   Возвращает false
361 Если (ItemIndex < InIndex)
364   Операция — --InIndex
367 Вызывает Group->RemoveItem(InItemToMove.ItemId)
368 Вызывает Group->AddItem(InItemToMove.ItemId, InIndex)
370 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
372 Возвращает true
```

<a id="sym-460089"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 375 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemBelowItem(const FGroupItem & InItemToMove,const FGroupItem & InTargetItem)
```

AST · строки 375–415

```
377 Если (InItemToMove.ItemId == InTargetItem.ItemId)
379   Возвращает false
382 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> SourceGroup = GetGroup(InItemToMove.GroupId);
384 Если (!SourceGroup.IsValid() || SourceGroup->IsDynamic())
386   Возвращает false
389 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> TargetGroup = GetGroup(InTargetItem.GroupId);
391 Если (!TargetGroup.IsValid() || TargetGroup->IsDynamic())
393   Возвращает false
396 Объявляет — const int32 TargetIndex = TargetGroup->FindItemIndex(InTargetItem.ItemId);
398 Если (TargetIndex == INDEX_NONE)
400   Возвращает false
403 Если (InItemToMove.GroupId == InTargetItem.GroupId)
405   Возвращает MoveItemWithinGroup(InItemToMove, TargetIndex + 1)
408 Вызывает SourceGroup->RemoveItem(InItemToMove.ItemId)
410 Вызывает TargetGroup->AddItem(InItemToMove.ItemId, TargetIndex + 1)
412 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
414 Возвращает true
```

<a id="sym-460090"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 417 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItemFromGroup(const FGroupItem & InItemToRemove) const
```

AST · строки 417–422

```
419 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InItemToRemove.GroupId);
421 Возвращает Group.IsValid() && !Group->IsDynamic() && Group->ContainsItem(InItemToRemove.ItemId)
```

<a id="sym-460091"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 424 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItemFromGroup(const FGroupItem & InItemToRemove)
```

AST · строки 424–440

```
426 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InItemToRemove.GroupId);
428 Если (!Group.IsValid() || Group->IsDynamic())
430   Возвращает false
433 Если (!Group->RemoveItem(InItemToRemove.ItemId))
435   Возвращает false
438 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemGroupChanged)
439 Возвращает true
```

<a id="sym-460092"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 442 · function

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItem(const FGuid & InItemIdToRemove) const
```

AST · строки 442–465

```
444 Объявляет — const TSharedRef<FMediaViewerLibraryItem>* ItemPtr = Items.Find(InItemIdToRemove);
446 Если (!ItemPtr)
448   Возвращает false
451 Перебор — for (const TSharedRef<FMediaViewerLibraryGroup>& Group : Groups)
453   Если (!Group->IsDynamic())
455     Переходит к следующей итерации — continue;
458   Если (Group->ContainsItem(InItemIdToRemove))
460     Возвращает false
464 Возвращает true
```

<a id="sym-460093"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 467 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItem(const FGuid & InItemIdToRemove)
```

AST · строки 467–491

```
469 Если (!CanRemoveItem(InItemIdToRemove))
471   Возвращает nullptr
474 Объявляет — TSharedRef<FMediaViewerLibraryItem> ItemToRemove = Items[InItemIdToRemove];
476 Перебор — for (const TSharedRef<FMediaViewerLibraryGroup>& Group : Groups)
478   Если (Group->IsDynamic())
480     Переходит к следующей итерации — continue;
483   Вызывает Group->RemoveItem(InItemIdToRemove)
486 Вызывает Items.Remove(InItemIdToRemove)
488 Вызывает OnChanged(FMediaViewerLibrary::EChangeType::ItemRemoved)
490 Возвращает ItemToRemove
```

<a id="sym-460094"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetOnChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 493 · function

```
IMediaViewerLibrary::FOnChanged::RegistrationType & UE::MediaViewer::Private::FMediaViewerLibrary::GetOnChanged()
```

Границы Ctags · строки 493–496

```
495 Возвращает OnChangedDelegate
```

<a id="sym-460095"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveInvalidGroupItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 498 · function

```
void UE::MediaViewer::Private::FMediaViewerLibrary::RemoveInvalidGroupItems(const FGuid & InGroup)
```

AST · строки 498–518

```
500 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = GetGroup(InGroup);
502 Если (!Group.IsValid())
504   Завершает вызов без значения
507 Объявляет — const TArray<FGuid>& GroupItems = Group->GetItems();
509 Цикл — for (int32 Index = GroupItems.Num() - 1; Index >= 0; --Index)
511   Объявляет — TSharedPtr<FMediaViewerLibraryItem> Item = GetItem(GroupItems[Index]);
513   Если (!Item.IsValid())
515     Вызывает Group->RemoveItemAt(Index)
```

<a id="sym-460096"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::OnChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.cpp, строка 520 · function

```
void UE::MediaViewer::Private::FMediaViewerLibrary::OnChanged(FMediaViewerLibrary::EChangeType InChangeType)
```

AST · строки 520–523

```
522 Вызывает OnChangedDelegate.Broadcast(SharedThis(this), InChangeType)
```

<a id="sym-460097"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::FMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 28 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibrary::FMediaViewerLibrary()
```

[Разбор связанной реализации](symbols-0461.md#sym-460072)

<a id="sym-460098"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::~FMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 30 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibrary::~FMediaViewerLibrary()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460099"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 32 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropGroup(const FGuid & InGroupId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460073)

<a id="sym-460100"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 34 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanDragDropItem(const FGroupItem & InItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460074)

<a id="sym-460101"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetDefaultGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 37 · prototype

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetDefaultGroupId() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460069)

Комментарий исходника

```
~ Begin FMediaViewerLibrary
```

<a id="sym-460102"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetHistoryGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 38 · prototype

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetHistoryGroupId() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460070)

<a id="sym-460103"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetSnapshotsGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 39 · prototype

```
const FGuid & UE::MediaViewer::Private::FMediaViewerLibrary::GetSnapshotsGroupId() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460071)

<a id="sym-460104"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetGroups

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 40 · prototype

```
const TArray<TSharedRef<const FMediaViewerLibraryGroup>> & UE::MediaViewer::Private::FMediaViewerLibrary::GetGroups() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460075)

<a id="sym-460105"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 41 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddGroup(const TSharedRef<FMediaViewerLibraryGroup> & InNewGroup)
```

[Разбор связанной реализации](symbols-0461.md#sym-460076)

<a id="sym-460106"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 42 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::GetGroup(const FGuid & InGroupIdToRemove) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460077)

<a id="sym-460107"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::EmptyGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 43 · prototype

```
int32 UE::MediaViewer::Private::FMediaViewerLibrary::EmptyGroup(const FGuid & InGroupId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460078)

<a id="sym-460108"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveInvalidGroupItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 44 · prototype

```
void UE::MediaViewer::Private::FMediaViewerLibrary::RemoveInvalidGroupItems(const FGuid & InGroup)
```

[Разбор связанной реализации](symbols-0461.md#sym-460095)

<a id="sym-460109"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 45 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveGroup(const FGuid & InGroupIdToRemove) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460079)

<a id="sym-460110"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 46 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::RemoveGroup(const FGuid & InGroupIdToRemove)
```

[Разбор связанной реализации](symbols-0461.md#sym-460080)

<a id="sym-460111"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::FindItemByValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 47 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::FindItemByValue(FName InItemType,const FString & InStringValue) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460081)

<a id="sym-460112"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 48 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::GetItem(const FGuid & InItemId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460082)

<a id="sym-460113"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetItemGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 49 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::Private::FMediaViewerLibrary::GetItemGroup(const FGuid & InItemId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460083)

<a id="sym-460114"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 50 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460084)

<a id="sym-460115"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 51 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItemToGroup(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,TOptional<FGuid> InTargetGroupId={},int32 InIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0461.md#sym-460085)

<a id="sym-460116"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::AddItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 53 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::AddItemBelowItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,const FGroupItem & InTargetItem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460086)

<a id="sym-460117"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 54 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemToGroup(const FGroupItem & InItemToMove,const FGuid & InTargetGroupId,int32 InIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0461.md#sym-460087)

<a id="sym-460118"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemWithinGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 55 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemWithinGroup(const FGroupItem & InItemToMove,int32 InIndex)
```

[Разбор связанной реализации](symbols-0461.md#sym-460088)

<a id="sym-460119"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 56 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::MoveItemBelowItem(const FGroupItem & InItemToMove,const FGroupItem & InTargetItem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460089)

<a id="sym-460120"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 57 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItemFromGroup(const FGroupItem & InItemToRemove) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460090)

<a id="sym-460121"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 58 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItemFromGroup(const FGroupItem & InItemToRemove)
```

[Разбор связанной реализации](symbols-0461.md#sym-460091)

<a id="sym-460122"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 59 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerLibrary::CanRemoveItem(const FGuid & InItemIdToRemove) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460092)

<a id="sym-460123"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 60 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerLibrary::RemoveItem(const FGuid & InItemIdToRemove)
```

[Разбор связанной реализации](symbols-0461.md#sym-460093)

<a id="sym-460124"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::GetOnChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 61 · prototype

```
FOnChanged::RegistrationType & UE::MediaViewer::Private::FMediaViewerLibrary::GetOnChanged()
```

[Разбор связанной реализации](symbols-0461.md#sym-460094)

<a id="sym-460125"></a>

## UE::MediaViewer::Private::FMediaViewerLibrary::OnChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibrary.h, строка 69 · prototype

```
void UE::MediaViewer::Private::FMediaViewerLibrary::OnChanged(FMediaViewerLibrary::EChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0461.md#sym-460096)

<a id="sym-460126"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryDynamicGroup.cpp, строка 13 · function

```
UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FText & InName,const FText & InToolTip,FGenerateItems InItemGenerator)
```

AST · строки 13–17

```
15 Инициализирует — : FMediaViewerLibraryDynamicGroup(InLibrary, FGuid::NewGuid(), InName, InToolTip, InItemGenerator)
16 Пустое тело функции.
```

<a id="sym-460127"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryDynamicGroup.cpp, строка 19 · function

```
UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId,const FText & InName,const FText & InToolTip,FGenerateItems InItemGenerator)
```

AST · строки 19–26

```
21 Инициализирует — : FMediaViewerLibraryGroup(InId, InName, InToolTip, /* Dynamic */ true) , LibraryWeak(InLibrary) , GenerateItemsDelegate(InItemGenerator)
25 Вызывает check(GenerateItemsDelegate.IsBound())
```

<a id="sym-460128"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::UpdateItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryDynamicGroup.cpp, строка 28 · function

```
void UE::MediaViewer::FMediaViewerLibraryDynamicGroup::UpdateItems()
```

AST · строки 28–40

```
30 Объявляет — TOptional<TArray<FGuid>> NewItems = GetUpdatedIs(Items);
32 Если (!NewItems.IsSet())
34   Завершает вызов без значения
37 Записывает в Items значение NewItems.GetValue()
39 Вызывает OnItemsUpdated.Broadcast()
```

<a id="sym-460129"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetOnItemsUpdated

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryDynamicGroup.cpp, строка 42 · function

```
FSimpleMulticastDelegate::RegistrationType & UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetOnItemsUpdated()
```

Границы Ctags · строки 42–45

```
44 Возвращает OnItemsUpdated
```

<a id="sym-460130"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetUpdatedIs

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryDynamicGroup.cpp, строка 47 · function

```
TOptional<TArray<FGuid>> UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetUpdatedIs(const TArray<FGuid> & InCurrentIds)
```

AST · строки 47–123

```
50 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
52 Если (!Library.IsValid())
54   Возвращает {}
58 Объявляет — TMap<FString, FGuid> ExistingItems;
60 Перебор — for (const FGuid& CurrentId : InCurrentIds)
62   Если (TSharedPtr<FMediaViewerLibraryItem> CurrentItem = Library->GetItem(CurrentId))
64     Вызывает ExistingItems.Add(CurrentItem->GetStringValue(), CurrentItem->GetId())
69 Объявляет — const TArray<TSharedRef<FMediaViewerLibraryItem>> UpdatedItems = GenerateItemsDelegate.Execute();
71 Объявляет — TSet<FGuid> UpdatedIds;
72 Вызывает UpdatedIds.Reserve(UpdatedItems.Num())
74 Объявляет — TSet<FString> StringValues;
75 Вызывает StringValues.Reserve(UpdatedItems.Num())
77 Объявляет — bool bHasNewItem = false;
79 Перебор — for (const TSharedRef<FMediaViewerLibraryItem>& UpdatedItem : UpdatedItems)
81   Объявляет — const FString StringValue = UpdatedItem->GetStringValue();
84   Если (StringValues.Contains(StringValue))
86     Переходит к следующей итерации — continue;
89   Вызывает StringValues.Add(StringValue)
91   Если (const FGuid* ExistingId = ExistingItems.Find(StringValue))
94     Если (UpdatedIds.Contains(*ExistingId))
96       Переходит к следующей итерации — continue;
99     Вызывает ExistingItems.Remove(StringValue)
100     Вызывает UpdatedIds.Add(*ExistingId)
102   Иначе
104     Вызывает Library->AddItem(UpdatedItem)
105     Вызывает UpdatedIds.Add(UpdatedItem->GetId())
106     Записывает в bHasNewItem значение true
111 Если (!bHasNewItem && ExistingItems.IsEmpty())
113   Возвращает {}
117 Перебор — for (const TPair<FString, FGuid>& ItemPair : ExistingItems)
119   Вызывает Library->RemoveItem(ItemPair.Value)
122 Возвращает UpdatedIds.Array()
```

<a id="sym-460131"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryEntry.cpp, строка 9 · function

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry()
```

AST · строки 9–12

```
10 Инициализирует — : FMediaViewerLibraryEntry(FText::GetEmpty(), FText::GetEmpty())
11 Пустое тело функции.
```

<a id="sym-460132"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryEntry.cpp, строка 14 · function

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry(const FText & InName,const FText & InToolTip)
```

AST · строки 14–17

```
15 Инициализирует — : FMediaViewerLibraryEntry(FGuid::NewGuid(), InName, InToolTip)
16 Пустое тело функции.
```

<a id="sym-460133"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryEntry.cpp, строка 19 · function

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry(const FGuid & InId,const FText & InName,const FText & InToolTip)
```

AST · строки 19–24

```
20 Инициализирует — : Name(InName) , ToolTip(InToolTip) , Id(InId)
23 Пустое тело функции.
```

<a id="sym-460134"></a>

## FMediaViewerLibraryEntry::GetId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryEntry.cpp, строка 26 · function

```
const FGuid & FMediaViewerLibraryEntry::GetId() const
```

Границы Ctags · строки 26–29

```
28 Возвращает Id
```

<a id="sym-460135"></a>

## FMediaViewerLibraryEntry::InvalidateId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryEntry.cpp, строка 31 · function

```
void FMediaViewerLibraryEntry::InvalidateId()
```

Передаёт управление Id.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Id.Invalidate()
```

<a id="sym-460136"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 12 · function

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup()
```

AST · строки 12–15

```
13 Инициализирует — : FMediaViewerLibraryGroup(FText::GetEmpty(), FText::GetEmpty(), /* Dynamic */ true)
14 Пустое тело функции.
```

<a id="sym-460137"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 17 · function

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(const FText & InName,const FText & InToolTip,bool bDynamic)
```

AST · строки 17–20

```
18 Инициализирует — : FMediaViewerLibraryGroup(FGuid::NewGuid(), InName, InToolTip, bDynamic)
19 Пустое тело функции.
```

<a id="sym-460138"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 22 · function

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bDynamic)
```

AST · строки 22–26

```
23 Инициализирует — : FMediaViewerLibraryEntry(InId, InName, InToolTip) , bDynamic(bDynamic)
25 Пустое тело функции.
```

<a id="sym-460139"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 28 · function

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(FPrivateToken && InPrivateToken,const FMediaViewerLibraryGroup & InSavedGroup)
```

AST · строки 28–31

```
29 Инициализирует — : FMediaViewerLibraryGroup(InSavedGroup.GetId(), InSavedGroup.Name, InSavedGroup.ToolTip, /* Transient */ false)
30 Пустое тело функции.
```

<a id="sym-460140"></a>

## FMediaViewerLibraryGroup::GetItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 33 · function

```
const TArray<FGuid> & FMediaViewerLibraryGroup::GetItems() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Items
```

<a id="sym-460141"></a>

## FMediaViewerLibraryGroup::AddItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 38 · function

```
int32 FMediaViewerLibraryGroup::AddItem(const FGuid & InItemId,int32 InIndex)
```

AST · строки 38–52

```
40 Если (bDynamic)
42   Возвращает false
45 Если (InIndex == INDEX_NONE || InIndex >= Items.Num())
47   Возвращает Items.Add(InItemId)
50 Вызывает Items.Insert(InItemId, InIndex)
51 Возвращает InIndex
```

<a id="sym-460142"></a>

## FMediaViewerLibraryGroup::FindItemIndex

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 54 · function

```
int32 FMediaViewerLibraryGroup::FindItemIndex(const FGuid & InItemId) const
```

AST · строки 54–65

```
56 Цикл — for (int32 Index = 0; Index < Items.Num(); ++Index)
58   Если (Items[Index] == InItemId)
60     Возвращает Index
64 Возвращает INDEX_NONE
```

<a id="sym-460143"></a>

## FMediaViewerLibraryGroup::ContainsItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 67 · function

```
bool FMediaViewerLibraryGroup::ContainsItem(const FGuid & InItemId) const
```

AST · строки 67–70

```
69 Возвращает FindItemIndex(InItemId) != INDEX_NONE
```

<a id="sym-460144"></a>

## FMediaViewerLibraryGroup::RemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 72 · function

```
bool FMediaViewerLibraryGroup::RemoveItem(const FGuid & InItemId)
```

AST · строки 72–80

```
74 Если (bDynamic)
76   Возвращает false
79 Возвращает RemoveItemAt(FindItemIndex(InItemId))
```

<a id="sym-460145"></a>

## FMediaViewerLibraryGroup::RemoveItemAt

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 82 · function

```
bool FMediaViewerLibraryGroup::RemoveItemAt(int32 InIndex)
```

AST · строки 82–96

```
84 Если (bDynamic)
86   Возвращает false
89 Если (!Items.IsValidIndex(InIndex))
91   Возвращает false
94 Вызывает Items.RemoveAt(InIndex)
95 Возвращает true
```

<a id="sym-460146"></a>

## FMediaViewerLibraryGroup::Empty

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 98 · function

```
int32 FMediaViewerLibraryGroup::Empty()
```

AST · строки 98–108

```
100 Если (!bDynamic)
102   Объявляет — const int32 Count = Items.Num();
103   Вызывает Items.Empty()
104   Возвращает Count
107 Возвращает 0
```

<a id="sym-460147"></a>

## FMediaViewerLibraryGroup::IsDynamic

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryGroup.cpp, строка 110 · function

```
bool FMediaViewerLibraryGroup::IsDynamic() const
```

AST · строки 110–113

```
112 Возвращает bDynamic
```

<a id="sym-460148"></a>

## UMediaViewerLibraryIni::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 13 · function

```
UMediaViewerLibraryIni & UMediaViewerLibraryIni::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает *GetMutableDefault<UMediaViewerLibraryIni>()
```

<a id="sym-460149"></a>

## UMediaViewerLibraryIni::UMediaViewerLibraryIni

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 18 · function

```
UMediaViewerLibraryIni::UMediaViewerLibraryIni()
```

Передаёт управление Bookmarks.SetNum с аргументами 10. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Bookmarks.SetNum(10)
```

<a id="sym-460150"></a>

## UMediaViewerLibraryIni::SaveLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 23 · function

```
void UMediaViewerLibraryIni::SaveLibrary(const TSharedRef<UE::MediaViewer::IMediaViewerLibrary> & InLibrary)
```

AST · строки 23–56

```
25 Объявляет — using namespace UE::MediaViewer::Private;
27 Объявляет — TSharedRef<FMediaViewerLibrary> LibraryImpl = StaticCastSharedRef<FMediaViewerLibrary>(InLibrary);
29 Вызывает Groups.Empty()
30 Вызывает Groups.Reserve(LibraryImpl->Groups.Num())
32 Перебор — for (const TSharedRef<FMediaViewerLibraryGroup>& Group : LibraryImpl->Groups)
34   Если (Group->IsDynamic())
36     Переходит к следующей итерации — continue;
39   Вызывает Groups.Add(*Group)
42 Вызывает Items.Empty()
43 Вызывает Items.Reserve(LibraryImpl->Items.Num())
45 Перебор — for (const TPair<FGuid, TSharedRef<FMediaViewerLibraryItem>>& ItemPair : LibraryImpl->Items)
47   Объявляет — const TSharedRef<FMediaViewerLibraryItem>& Item = ItemPair.Value;
49   Если (Item->IsTransient())
51     Переходит к следующей итерации — continue;
54   Вызывает Items.Emplace(Item->GetItemType(), *Item)
```

<a id="sym-460151"></a>

## UMediaViewerLibraryIni::LoadLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 58 · function

```
void UMediaViewerLibraryIni::LoadLibrary(const TSharedRef<UE::MediaViewer::IMediaViewerLibrary> & InLibrary) const
```

AST · строки 58–103

```
60 Объявляет — using namespace UE::MediaViewer::Private;
62 Объявляет — TSharedRef<FMediaViewerLibrary> LibraryImpl = StaticCastSharedRef<FMediaViewerLibrary>(InLibrary);
64 Объявляет — UE::MediaViewer::IMediaViewerModule& Module = UE::MediaViewer::IMediaViewerModule::Get();
66 Перебор — for (const FMediaViewerLibraryItemData& ItemData : Items)
68   Объявляет — const FGuid ItemId = ItemData.Item.GetId();
70   Если (!LibraryImpl->Items.Contains(ItemId))
72     Если (TSharedPtr<FMediaViewerLibraryItem> Item = Module.CreateLibraryItem(ItemData.ItemType, ItemData.Item))
74       Вызывает LibraryImpl->Items.Add(ItemId, Item.ToSharedRef())
79 Перебор — for (const FMediaViewerLibraryGroup& SavedGroup : Groups)
81   Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = LibraryImpl->GetGroup(SavedGroup.GetId());
83   Если (!Group.IsValid())
85     Записывает в Group значение MakeShared<FMediaViewerLibraryGroup>(FMediaViewerLibraryGroup::FPrivateToken(), SavedGroup)
86     Вызывает LibraryImpl->AddGroup(Group.ToSharedRef())
89   Объявляет — TSet<FGuid> ExistingItems;
90   Вызывает ExistingItems.Append(Group->Items)
92   Перебор — for (const FGuid& ItemId : SavedGroup.Items)
94     Если (!ExistingItems.Contains(ItemId))
96       Вызывает Group->Items.Add(ItemId)
97       Вызывает ExistingItems.Add(ItemId)
101   Вызывает LibraryImpl->RemoveInvalidGroupItems(SavedGroup.GetId())
```

<a id="sym-460152"></a>

## UMediaViewerLibraryIni::HasGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 105 · function

```
bool UMediaViewerLibraryIni::HasGroup(const FGuid & InGroupId) const
```

AST · строки 105–116

```
107 Перебор — for (const FMediaViewerLibraryGroup& Group : Groups)
109   Если (Group.GetId() == InGroupId)
111     Возвращает true
115 Возвращает false
```

<a id="sym-460153"></a>

## UMediaViewerLibraryIni::HasItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 118 · function

```
bool UMediaViewerLibraryIni::HasItem(const FGuid & InItemId) const
```

AST · строки 118–129

```
120 Перебор — for (const FMediaViewerLibraryItemData& ItemData : Items)
122   Если (ItemData.Item.GetId() == InItemId)
124     Возвращает true
128 Возвращает false
```

<a id="sym-460154"></a>

## UMediaViewerLibraryIni::GetBookmarks

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 131 · function

```
TConstArrayView<FMediaViewerState> UMediaViewerLibraryIni::GetBookmarks() const
```

AST · строки 131–134

```
133 Возвращает Bookmarks
```

<a id="sym-460155"></a>

## UMediaViewerLibraryIni::SetBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 136 · function

```
void UMediaViewerLibraryIni::SetBookmark(int32 InIndex,const FMediaViewerState & InState)
```

AST · строки 136–142

```
138 Если (Bookmarks.IsValidIndex(InIndex))
140   Записывает в Bookmarks[InIndex] значение InState
```

<a id="sym-460156"></a>

## UMediaViewerLibraryIni::GetLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 144 · function

```
TOptional<FMediaViewerState> UMediaViewerLibraryIni::GetLastOpenedState() const
```

AST · строки 144–147

```
146 Возвращает LastOpenedState
```

<a id="sym-460157"></a>

## UMediaViewerLibraryIni::SetLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.cpp, строка 149 · function

```
void UMediaViewerLibraryIni::SetLastOpenedState(const FMediaViewerState & InState)
```

Выполняет присваивание LastOpenedState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в LastOpenedState значение InState
```

<a id="sym-460158"></a>

## UMediaViewerLibraryIni::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 73 · prototype

```
UMediaViewerLibraryIni & UMediaViewerLibraryIni::Get()
```

[Разбор связанной реализации](symbols-0461.md#sym-460148)

<a id="sym-460159"></a>

## UMediaViewerLibraryIni::UMediaViewerLibraryIni

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 75 · prototype

```
UMediaViewerLibraryIni::UMediaViewerLibraryIni()
```

[Разбор связанной реализации](symbols-0461.md#sym-460149)

<a id="sym-460160"></a>

## UMediaViewerLibraryIni::SaveLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 77 · prototype

```
void UMediaViewerLibraryIni::SaveLibrary(const TSharedRef<UE::MediaViewer::IMediaViewerLibrary> & InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460150)

<a id="sym-460161"></a>

## UMediaViewerLibraryIni::LoadLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 79 · prototype

```
void UMediaViewerLibraryIni::LoadLibrary(const TSharedRef<UE::MediaViewer::IMediaViewerLibrary> & InLibrary) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460151)

<a id="sym-460162"></a>

## UMediaViewerLibraryIni::HasGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 81 · prototype

```
bool UMediaViewerLibraryIni::HasGroup(const FGuid & InGroupId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460152)

<a id="sym-460163"></a>

## UMediaViewerLibraryIni::HasItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 83 · prototype

```
bool UMediaViewerLibraryIni::HasItem(const FGuid & InItemId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460153)

<a id="sym-460164"></a>

## UMediaViewerLibraryIni::GetBookmarks

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 85 · prototype

```
TConstArrayView<FMediaViewerState> UMediaViewerLibraryIni::GetBookmarks() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460154)

<a id="sym-460165"></a>

## UMediaViewerLibraryIni::SetBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 87 · prototype

```
void UMediaViewerLibraryIni::SetBookmark(int32 InIndex,const FMediaViewerState & InState)
```

[Разбор связанной реализации](symbols-0461.md#sym-460155)

<a id="sym-460166"></a>

## UMediaViewerLibraryIni::GetLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 89 · prototype

```
TOptional<FMediaViewerState> UMediaViewerLibraryIni::GetLastOpenedState() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460156)

<a id="sym-460167"></a>

## UMediaViewerLibraryIni::SetLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryIni.h, строка 91 · prototype

```
void UMediaViewerLibraryIni::SetLastOpenedState(const FMediaViewerState & InState)
```

[Разбор связанной реализации](symbols-0461.md#sym-460157)

<a id="sym-460168"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 14 · function

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem()
```

AST · строки 14–17

```
15 Инициализирует — : FMediaViewerLibraryItem(FText::GetEmpty(), FText::GetEmpty(), /* Transient */ false, TEXT(""))
16 Пустое тело функции.
```

<a id="sym-460169"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 19 · function

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem(const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

AST · строки 19–23

```
21 Инициализирует — : FMediaViewerLibraryItem(FGuid::NewGuid(), InName, InToolTip, bInTransient, InStringValue)
22 Пустое тело функции.
```

<a id="sym-460170"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 25 · function

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

AST · строки 25–31

```
27 Инициализирует — : FMediaViewerLibraryEntry(InId, InName, InToolTip) , bTransient(bInTransient) , StringValue(InStringValue)
30 Пустое тело функции.
```

<a id="sym-460171"></a>

## FMediaViewerLibraryItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 33 · function

```
FName FMediaViewerLibraryItem::GetItemType() const
```

AST · строки 33–36

```
35 Возвращает NAME_None
```

<a id="sym-460172"></a>

## FMediaViewerLibraryItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 38 · function

```
FText FMediaViewerLibraryItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Error", "Error". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("Error", "Error")
```

<a id="sym-460173"></a>

## FMediaViewerLibraryItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 43 · function

```
FSlateColor FMediaViewerLibraryItem::GetItemTypeColor() const
```

Возвращает результат GetClassColor с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetClassColor(nullptr)
```

<a id="sym-460174"></a>

## FMediaViewerLibraryItem::IsTransient

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 48 · function

```
bool FMediaViewerLibraryItem::IsTransient() const
```

AST · строки 48–51

```
50 Возвращает bTransient
```

<a id="sym-460175"></a>

## FMediaViewerLibraryItem::GetStringValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 53 · function

```
const FString & FMediaViewerLibraryItem::GetStringValue() const
```

Границы Ctags · строки 53–56

```
55 Возвращает StringValue
```

<a id="sym-460176"></a>

## FMediaViewerLibraryItem::GetClassColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/MediaViewerLibraryItem.cpp, строка 58 · function

```
FSlateColor FMediaViewerLibraryItem::GetClassColor(UClass * InClass)
```

AST · строки 58–72

```
60 Если (InClass)
62   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
63   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActionsWeak = AssetToolsModule.Get().GetAssetTypeActionsForClass(InClass);
65   Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetTypeActionsWeak.Pin())
67     Возвращает AssetTypeActions->GetTypeColor()
71 Возвращает FSlateColor::UseForeground()
```

<a id="sym-460177"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.cpp, строка 16 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

AST · строки 16–19

```
17 Инициализирует — : FTextureRenderTarget2DGroup(InLibrary, FGuid::NewGuid())
18 Пустое тело функции.
```

<a id="sym-460178"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.cpp, строка 21 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGuid)
```

AST · строки 21–31

```
23 Инициализирует — : FMediaViewerLibraryDynamicGroup( InLibrary, InGuid, LOCTEXT("RenderTargets", "Render Targets"), LOCTEXT("RenderTargetsTooltip", "The available render targets."), FGenerateItems::CreateStatic(&FTextureRenderTarget2DGroup::GetTextureRenderTarget2DItems) )
30 Пустое тело функции.
```

<a id="sym-460179"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::GetTextureRenderTarget2DItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.cpp, строка 33 · function

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FTextureRenderTarget2DGroup::GetTextureRenderTarget2DItems()
```

AST · строки 33–58

```
35 Объявляет — TArray<TSharedRef<FMediaViewerLibraryItem>> TextureRenderTarget2DItems;
37 Объявляет — TSharedRef<FTextureRenderTarget2DImageViewer::FFactory> Factory = MakeShared<FTextureRenderTarget2DImageViewer::FFactory>();
39 Перебор — for (UTextureRenderTarget2D* TextureRenderTarget2D : TObjectRange<UTextureRenderTarget2D>())
41   Если (TextureRenderTarget2D->IsTemplate())
43     Переходит к следующей итерации — continue;
46   Если (TextureRenderTarget2D->HasAssetUserDataOfClass(UMediaViewerUserData::StaticClass()))
48     Переходит к следующей итерации — continue;
51   Если (TSharedPtr<FMediaViewerLibraryItem> NewItem = Factory->CreateLibraryItem(TNotNull<UTextureRenderTarget2D*>(TextureRenderTarget2D)))
53     Вызывает TextureRenderTarget2DItems.Add(NewItem.ToSharedRef())
57 Возвращает TextureRenderTarget2DItems
```

<a id="sym-460180"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.h, строка 15 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460177)

<a id="sym-460181"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.h, строка 16 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DGroup::FTextureRenderTarget2DGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460178)

<a id="sym-460182"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::~FTextureRenderTarget2DGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.h, строка 18 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DGroup::~FTextureRenderTarget2DGroup()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460183"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DGroup::GetTextureRenderTarget2DItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Library/TextureRenderTarget2DGroup.h, строка 21 · prototype

```
TArray<TSharedRef<FMediaViewerLibraryItem>> UE::MediaViewer::Private::FTextureRenderTarget2DGroup::GetTextureRenderTarget2DItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460179)

<a id="sym-460184"></a>

## UE::MediaViewer::Private::FMediaViewerCommands::FMediaViewerCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerCommands.cpp, строка 14 · function

```
UE::MediaViewer::Private::FMediaViewerCommands::FMediaViewerCommands()
```

AST · строки 14–17

```
15 Инициализирует — : TCommands("MediaViewer", LOCTEXT("ContextDescription", "Media Viewer"), NAME_None, FMediaViewerStyle::Get().GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-460185"></a>

## UE::MediaViewer::Private::FMediaViewerCommands::RegisterCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerCommands.cpp, строка 19 · function

```
void UE::MediaViewer::Private::FMediaViewerCommands::RegisterCommands()
```

AST · строки 19–592

```
21 Вызывает UI_COMMAND( ToggleOverlay, "Show Overlays", "Toggles the visibility of the status bar and any custom overlays.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::O) )
29 Вызывает UI_COMMAND( MoveLeft, "Move Left", "Moves the camera focus point to the left.", EUserInterfaceActionType::Button, FInputChord(EKeys::A), FInputChord(EKeys::Left) )
38 Вызывает UI_COMMAND( MoveRight, "Move Right", "Moves the camera focus point to the right.", EUserInterfaceActionType::Button, FInputChord(EKeys::D), FInputChord(EKeys::Right) )
47 Вызывает UI_COMMAND( MoveUp, "Move Up", "Moves the camera focus point to the up.", EUserInterfaceActionType::Button, FInputChord(EKeys::W), FInputChord(EKeys::Up) )
56 Вызывает UI_COMMAND( MoveDown, "Move Down", "Moves the camera focus point to the down.", EUserInterfaceActionType::Button, FInputChord(EKeys::S), FInputChord(EKeys::Down) )
65 Вызывает UI_COMMAND( MoveForward, "Move Forward", "Moves the camera focus point to the forward.", EUserInterfaceActionType::Button, FInputChord(EKeys::Q), FInputChord(EKeys::PageUp) )
74 Вызывает UI_COMMAND( MoveBackward, "Move Backward", "Moves the camera focus point to the backward.", EUserInterfaceActionType::Button, FInputChord(EKeys::E), FInputChord(EKeys::PageDown) )
83 Вызывает UI_COMMAND( RotatePlusYaw, "Rotate +Yaw", "Rotates the camera around the Z axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadSix) )
91 Вызывает UI_COMMAND( RotateMinusYaw, "Rotate -Yaw", "Rotates the camera around the Z axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadFour) )
99 Вызывает UI_COMMAND( RotatePlusPitch, "Rotate +Pitch", "Rotates the camera around the X axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadEight) )
107 Вызывает UI_COMMAND( RotateMinusPitch, "Rotate -Pitch", "Rotates the camera around the X axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadTwo) )
115 Вызывает UI_COMMAND( RotatePlusRoll, "Rotate +Roll", "Rotates the camera around the Y axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadThree) )
123 Вызывает UI_COMMAND( RotateMinusRoll, "Rotate -Roll", "Rotates the camera around the Y axis.", EUserInterfaceActionType::Button, FInputChord(EKeys::NumPadOne) )
131 Вызывает UI_COMMAND( ScaleUp, "Zoom In", "Zoom in on the image.", EUserInterfaceActionType::Button, FInputChord(EKeys::Equals) )
139 Вызывает UI_COMMAND( ScaleDown, "Zoom Out", "Zoom out of the image.", EUserInterfaceActionType::Button, FInputChord(EKeys::Hyphen) )
147 Вызывает UI_COMMAND( ToggleAutoFiltering, "Toggle Auto Filtering", "Toggles automatic filtering. When enabled, bilinear filtering is disabled once the zoom level reaches the configured threshold, allowing individual pixels to be seen clearly.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::I) )
155 Вызывает UI_COMMAND( TogglePixelGrid, "Display Pixel Grid", "Toggles the pixel grid overlay. When enabled, a grid is drawn over the image at high zoom levels to make individual pixel boundaries clearly visible.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G) )
163 Вызывает UI_COMMAND( ToggleMipOverride, "Toggle Mip Override", "Toggles whether to override the mip level of the image.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::M) )
171 Вызывает UI_COMMAND( IncreaseMipLevel, "Increase Mip Level", "Increase the Mip level by 1 (decreasing quality).", EUserInterfaceActionType::Button, FInputChord(EKeys::Period) )
179 Вызывает UI_COMMAND( DecreaseMipLevel, "Decrease Mip Level", "Decrease the Mip level by 1 (increasing quality).", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma) )
187 Вызывает UI_COMMAND( ScaleToFit, "Scale to Fit", "Changes the scale of the image so it matches, but does not exceed, the size of the viewport.", EUserInterfaceActionType::Button, FInputChord(EKeys::F) )
195 Вызывает UI_COMMAND( Scale12, "12.5%", "Set Scale to 12.5%.", EUserInterfaceActionType::RadioButton, FInputChord() )
203 Вызывает UI_COMMAND( Scale25, "25%", "Set Scale to 25%.", EUserInterfaceActionType::RadioButton, FInputChord() )
211 Вызывает UI_COMMAND( Scale50, "50%", "Set Scale to 50%.", EUserInterfaceActionType::RadioButton, FInputChord() )
219 Вызывает UI_COMMAND( Scale100, "100%", "Set Scale to 100%.", EUserInterfaceActionType::RadioButton, FInputChord() )
227 Вызывает UI_COMMAND( Scale200, "200%", "Set Scale to 200%.", EUserInterfaceActionType::RadioButton, FInputChord() )
235 Вызывает UI_COMMAND( Scale400, "400%", "Set Scale to 400%.", EUserInterfaceActionType::RadioButton, FInputChord() )
243 Вызывает UI_COMMAND( Scale800, "800%", "Set Scale to 800%.", EUserInterfaceActionType::RadioButton, FInputChord() )
251 Вызывает UI_COMMAND( Scale1000, "1000%", "Set Scale to 1000%.", EUserInterfaceActionType::RadioButton, FInputChord() )
259 Вызывает UI_COMMAND( CopyTransform, "Copy Transform", "Copiess the image transform to the other viewer.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert) )
267 Вызывает UI_COMMAND( ResetTransform, "Reset Transform", "Resets the image transform.", EUserInterfaceActionType::Button, FInputChord(EKeys::Home), FInputChord(EKeys::NumPadZero) )
276 Вызывает UI_COMMAND( ResetAllTransforms, "Reset All Transforms", "Resets all the image transforms.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete), FInputChord(EKeys::Decimal) )
285 Вызывает UI_COMMAND( ToggleLockedTransform, "Sync Transforms", "Syncs the transforms of all images so that changes made to one are made to all of them.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::T) )
293 Вызывает UI_COMMAND( MirrorHorizonal, "Mirror Horizontally", "Mirror the image on the horizontal axis.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::H) )
301 Вызывает UI_COMMAND( MirrorVertical, "Mirror Vertically", "Mirror the image on the vertical axis.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::V) )
309 Вызывает UI_COMMAND( MirrorDepth, "Mirror Depth", "Mirror the image on the depth axis.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::B) )
317 Вызывает UI_COMMAND( SecondImageOpacityMinus, "Lower B Image Opacity", "Make the B Image more translucent.", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket) )
325 Вызывает UI_COMMAND( SecondImageOpacityPlus, "Higher B Image Opacity", "Make the B Image more opaque.", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket) )
333 Вызывает UI_COMMAND( CopyColor, "Copy Color", "Copy the color under the crosshair to the clipboard.", EUserInterfaceActionType::Button, FInputChord(EKeys::C) )
341 Вызывает UI_COMMAND( AddToLibrary, "Pin Image", "Add this image to the Pinned group in the Library.", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Control) )
349 Вызывает UI_COMMAND( SwapAB, "Swap A and B", "Swap A and B images and their transforms.", EUserInterfaceActionType::Button, FInputChord(EKeys::Slash) )
357 Вызывает UI_COMMAND( Snapshot, "Snapshot", "Take a snapshot of the current viewer display.", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Alt) )
365 Вызывает UI_COMMAND( QuickRewindVideo, "Quick Rewind Video", "Jumps back 10s in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::J, EModifierKey::Shift) )
373 Вызывает UI_COMMAND( RewindVideo, "Rewind Video", "Jumps back 1s in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::J) )
381 Вызывает UI_COMMAND( StepBackVideo, "Step Back Video", "Jumps back 1 frame in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::J, EModifierKey::Control), FInputChord(EKeys::J, EModifierKey::Command) )
390 Вызывает UI_COMMAND( ToggleVideoPlay, "Toggle Play/Pause", "Toggles between play and pause on the current video.", EUserInterfaceActionType::Button, FInputChord(EKeys::K), FInputChord(EKeys::SpaceBar) )
399 Вызывает UI_COMMAND( StepForwardVideo, "Step Forward Video", "Jumps forward 1 frame in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Control), FInputChord(EKeys::L, EModifierKey::Command) )
408 Вызывает UI_COMMAND( FastForwardVideo, "Fast Forward Video", "Jumps forward 1s in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::L) )
416 Вызывает UI_COMMAND( QuickFastForwardVideo, "Quick Fast Forward Video", "Jumps forward 10s in the currently active video.", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Shift) )
424 Вызывает UI_COMMAND( OpenNewTab, "New Tab", "Open a new standalone tab.", EUserInterfaceActionType::Button, FInputChord(EKeys::N, EModifierKey::Control), FInputChord(EKeys::N, EModifierKey::Command) )
433 Вызывает UI_COMMAND( OpenBookmark1, "Bookmark 1", "Restore bookmark 1.", EUserInterfaceActionType::Button, FInputChord(EKeys::One) )
441 Вызывает UI_COMMAND( OpenBookmark2, "Bookmark 2", "Restore bookmark 2.", EUserInterfaceActionType::Button, FInputChord(EKeys::Two) )
449 Вызывает UI_COMMAND( OpenBookmark3, "Bookmark 3", "Restore bookmark 3.", EUserInterfaceActionType::Button, FInputChord(EKeys::Three) )
457 Вызывает UI_COMMAND( OpenBookmark4, "Bookmark 4", "Restore bookmark 4.", EUserInterfaceActionType::Button, FInputChord(EKeys::Four) )
465 Вызывает UI_COMMAND( OpenBookmark5, "Bookmark 5", "Restore bookmark 5.", EUserInterfaceActionType::Button, FInputChord(EKeys::Five) )
473 Вызывает UI_COMMAND( OpenBookmark6, "Bookmark 6", "Restore bookmark 6.", EUserInterfaceActionType::Button, FInputChord(EKeys::Six) )
481 Вызывает UI_COMMAND( OpenBookmark7, "Bookmark 7", "Restore bookmark 7.", EUserInterfaceActionType::Button, FInputChord(EKeys::Seven) )
489 Вызывает UI_COMMAND( OpenBookmark8, "Bookmark 8", "Restore bookmark 8.", EUserInterfaceActionType::Button, FInputChord(EKeys::Eight) )
497 Вызывает UI_COMMAND( OpenBookmark9, "Bookmark 9", "Restore bookmark 9.", EUserInterfaceActionType::Button, FInputChord(EKeys::Nine) )
505 Вызывает UI_COMMAND( OpenBookmark10, "Bookmark 10", "Restore bookmark 10.", EUserInterfaceActionType::Button, FInputChord(EKeys::Zero) )
513 Вызывает UI_COMMAND( SaveBookmark1, "Save Bookmark 1", "Save bookmark 1.", EUserInterfaceActionType::Button, FInputChord(EKeys::One, EModifierKey::Control) )
521 Вызывает UI_COMMAND( SaveBookmark2, "Save Bookmark 2", "Save bookmark 2.", EUserInterfaceActionType::Button, FInputChord(EKeys::Two, EModifierKey::Control) )
529 Вызывает UI_COMMAND( SaveBookmark3, "Save Bookmark 3", "Save bookmark 3.", EUserInterfaceActionType::Button, FInputChord(EKeys::Three, EModifierKey::Control) )
537 Вызывает UI_COMMAND( SaveBookmark4, "Save Bookmark 4", "Save bookmark 4.", EUserInterfaceActionType::Button, FInputChord(EKeys::Four, EModifierKey::Control) )
545 Вызывает UI_COMMAND( SaveBookmark5, "Save Bookmark 5", "Save bookmark 5.", EUserInterfaceActionType::Button, FInputChord(EKeys::Five, EModifierKey::Control) )
553 Вызывает UI_COMMAND( SaveBookmark6, "Save Bookmark 6", "Save bookmark 6.", EUserInterfaceActionType::Button, FInputChord(EKeys::Six, EModifierKey::Control) )
561 Вызывает UI_COMMAND( SaveBookmark7, "Save Bookmark 7", "Save bookmark 7.", EUserInterfaceActionType::Button, FInputChord(EKeys::Seven, EModifierKey::Control) )
569 Вызывает UI_COMMAND( SaveBookmark8, "Save Bookmark 8", "Save bookmark 8.", EUserInterfaceActionType::Button, FInputChord(EKeys::Eight, EModifierKey::Control) )
577 Вызывает UI_COMMAND( SaveBookmark9, "Save Bookmark 9", "Save bookmark 9.", EUserInterfaceActionType::Button, FInputChord(EKeys::Nine, EModifierKey::Control) )
585 Вызывает UI_COMMAND( SaveBookmark10, "Save Bookmark 10", "Save bookmark 10.", EUserInterfaceActionType::Button, FInputChord(EKeys::Zero, EModifierKey::Control) )
```

<a id="sym-460186"></a>

## UE::MediaViewer::Private::FMediaViewerCommands::FMediaViewerCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerCommands.h, строка 15 · prototype

```
UE::MediaViewer::Private::FMediaViewerCommands::FMediaViewerCommands()
```

[Разбор связанной реализации](symbols-0461.md#sym-460184)

<a id="sym-460187"></a>

## UE::MediaViewer::Private::FMediaViewerCommands::RegisterCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerCommands.h, строка 17 · prototype

```
void UE::MediaViewer::Private::FMediaViewerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0461.md#sym-460185)

<a id="sym-460188"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Integrate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 23 · function

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::Integrate()
```

AST · строки 23–31

```
25 Вызывает Disintegrate()
27 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
28 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
29 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateSP(this, &FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu))
30 Записывает в ContentBrowserAssetHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-460189"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 33 · function

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate()
```

AST · строки 33–50

```
35 Если (ContentBrowserAssetHandle.IsValid())
37   Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
39     Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
41     Вызывает CBMenuExtenderDelegates.RemoveAll( [this](const FContentBrowserMenuExtender_SelectedAssets& InElement) { return InElement.GetHandle() == ContentBrowserAssetHandle; })
47     Вызывает ContentBrowserAssetHandle.Reset()
```

<a id="sym-460190"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate::__anon77afd7b70102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 43 · function

```
UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate::__anon77afd7b70102(const FContentBrowserMenuExtender_SelectedAssets& InElement)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this]
44 Возвращает InElement.GetHandle() == ContentBrowserAssetHandle
```

<a id="sym-460191"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 52 · function

```
TSharedRef<FExtender> UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 52–96

```
54 Объявляет — using namespace UE::MediaViewer;
56 Объявляет — const IMediaViewerModule& MediaViewerModule = IMediaViewerModule::Get();
58 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
59 Объявляет — int32 AssetCount = 0;
61 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
63   Если (MediaViewerModule.HasFactoryFor(SelectedAsset))
65     Операция — ++AssetCount
69 Если (AssetCount == 0)
71   Возвращает Extender
74 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [InSelectedAssets, AssetCount](FMenuBuilder& InMenuBuilder) { const FText ToolTip = AssetCount == 1 ? LOCTEXT("OpenInMediaViewerSingleTooltip", "Open this asset in the Media Viewer, replacing the Single View or A image.") : LOCTEXT("OpenInMediaViewerMultiTooltip", "Open the first 2 valid assets in the Media Viewer in the A/B view."); InMenuBuilder.AddMenuEntry( LOCTEXT("OpenInMediaViewer", "Open in Media Viewer"), ToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Media"), FUIAction(FExecuteAction::CreateStatic(&FMediaViewerContentBrowserIntegration::OpenInMediaViewer, InSelectedAssets)) ); } ) )
95 Возвращает Extender
```

<a id="sym-460192"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu::__anon77afd7b70202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 80 · function

```
UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu::__anon77afd7b70202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 80–91

```
79 Захват лямбды — [InSelectedAssets, AssetCount]
81 Объявляет — const FText ToolTip = AssetCount == 1 ? LOCTEXT("OpenInMediaViewerSingleTooltip", "Open this asset in the Media Viewer, replacing the Single View or A image.") : LOCTEXT("OpenInMediaViewerMultiTooltip", "Open the first 2 valid assets in the Media Viewer in the A/B view.");
85 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("OpenInMediaViewer", "Open in Media Viewer"), ToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Media"), FUIAction(FExecuteAction::CreateStatic(&FMediaViewerContentBrowserIntegration::OpenInMediaViewer, InSelectedAssets)) )
```

<a id="sym-460193"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::OpenInMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.cpp, строка 98 · function

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::OpenInMediaViewer(TArray<FAssetData> InSelectedAssets)
```

AST · строки 98–126

```
100 Объявляет — IMediaViewerModule& MediaViewerModule = IMediaViewerModule::Get();
102 Если (!MediaViewerModule.OpenTab())
104   Вызывает UE_LOGF(LogMediaViewer, Error, "Unable to open Media Viewer Tab.")
105   Завершает вызов без значения
108 Объявляет — bool bHasOpenedAsset = false;
110 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
112   Если (MediaViewerModule.HasFactoryFor(SelectedAsset))
114     Если (!bHasOpenedAsset)
116       Вызывает MediaViewerModule.SetImage(EMediaImageViewerPosition::First, SelectedAsset)
117       Записывает в bHasOpenedAsset значение true
119     Иначе
121       Вызывает MediaViewerModule.SetImage(EMediaImageViewerPosition::Second, SelectedAsset)
122       Завершает вызов без значения
```

<a id="sym-460194"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.h, строка 19 · function

```
const TSharedRef<FMediaViewerContentBrowserIntegration> & UE::MediaViewer::FMediaViewerContentBrowserIntegration::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static TSharedRef<FMediaViewerContentBrowserIntegration> Integration = MakeShared<FMediaViewerContentBrowserIntegration>();
22 Возвращает Integration
```

<a id="sym-460195"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Integrate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.h, строка 25 · prototype

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::Integrate()
```

[Разбор связанной реализации](symbols-0461.md#sym-460188)

<a id="sym-460196"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.h, строка 27 · prototype

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::Disintegrate()
```

[Разбор связанной реализации](symbols-0461.md#sym-460189)

<a id="sym-460197"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::OpenInMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.h, строка 30 · prototype

```
void UE::MediaViewer::FMediaViewerContentBrowserIntegration::OpenInMediaViewer(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0461.md#sym-460193)

<a id="sym-460198"></a>

## UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerContentBrowserIntegration.h, строка 34 · prototype

```
TSharedRef<FExtender> UE::MediaViewer::FMediaViewerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0461.md#sym-460191)

<a id="sym-460199"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaViewer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-460200"></a>

## UE::MediaViewer::Private::GetLevelEditorTabManager

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 42 · function

```
TSharedPtr<FTabManager> UE::MediaViewer::Private::GetLevelEditorTabManager()
```

AST · строки 42–53

```
44 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
46   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
48     Возвращает LevelEditor->GetTabManager()
52 Возвращает nullptr
```

<a id="sym-460201"></a>

## UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 58 · function

```
UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule()
```

AST · строки 58–75

```
59 Инициализирует — : Library(MakeShared<FMediaViewerLibrary>())
61 Объявляет — static FDelayedAutoRegisterHelper LoadLibraryCallback( EDelayedRegisterRunPhase::EndOfEngineInit, [] { TSharedRef<FMediaViewerLibrary> LibraryImpl = StaticCastSharedRef<FMediaViewerLibrary>(IMediaViewerModule::Get().GetLibrary()); UMediaViewerLibraryIni::Get().LoadLibrary(LibraryImpl); // Add dynamic groups LibraryImpl->AddGroup(MakeShared<FLevelEditorViewportGroup>(LibraryImpl)); LibraryImpl->AddGroup(MakeShared<FMediaTrackGroup>(LibraryImpl)); LibraryImpl->AddGroup(MakeShared<FMediaTextureGroup>(LibraryImpl)); } );
```

<a id="sym-460202"></a>

## UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule::__anon0498d47a0102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 64 · function

```
UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule::__anon0498d47a0102
```

Лямбда AST · строки 64–73

```
63 Захват лямбды — []
65 Объявляет — TSharedRef<FMediaViewerLibrary> LibraryImpl = StaticCastSharedRef<FMediaViewerLibrary>(IMediaViewerModule::Get().GetLibrary());
67 Вызывает UMediaViewerLibraryIni::Get().LoadLibrary(LibraryImpl)
70 Вызывает LibraryImpl->AddGroup(MakeShared<FLevelEditorViewportGroup>(LibraryImpl))
71 Вызывает LibraryImpl->AddGroup(MakeShared<FMediaTrackGroup>(LibraryImpl))
72 Вызывает LibraryImpl->AddGroup(MakeShared<FMediaTextureGroup>(LibraryImpl))
```

<a id="sym-460203"></a>

## UE::MediaViewer::Private::FMediaViewerModule::IsFactoryRegistered

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 77 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::IsFactoryRegistered(FName InFactoryName) const
```

Возвращает результат Factories.Contains с аргументами InFactoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Factories.Contains(InFactoryName)
```

<a id="sym-460204"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 82 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor(const FAssetData & InAssetData) const
```

AST · строки 82–93

```
84 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
86   Если (FactoryPair.Value->SupportsAsset(InAssetData))
88     Возвращает true
92 Возвращает false
```

<a id="sym-460205"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 95 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor(UObject * InObject) const
```

AST · строки 95–106

```
97 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
99   Если (FactoryPair.Value->SupportsAsset(InObject))
101     Возвращает true
105 Возвращает false
```

<a id="sym-460206"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 108 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory(FName InFactoryName,const TSharedRef<IMediaImageViewerFactory> & InFactory)
```

AST · строки 108–125

```
110 Если (Factories.Contains(InFactoryName))
112   Записывает в Factories[InFactoryName] значение InFactory
114 Иначе
116   Вызывает Factories.Emplace(InFactoryName, InFactory)
119 Вызывает Factories.ValueStableSort( [](const TSharedRef<IMediaImageViewerFactory>& InA, const TSharedRef<IMediaImageViewerFactory>& InB) { return InA->Priority < InB->Priority; } )
```

<a id="sym-460207"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory::__anon0498d47a0202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 121 · function

```
UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory::__anon0498d47a0202(const TSharedRef<IMediaImageViewerFactory>& InA, const TSharedRef<IMediaImageViewerFactory>& InB)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает InA->Priority < InB->Priority
```

<a id="sym-460208"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 127 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory(FName InFactoryName)
```

AST · строки 127–137

```
129 Вызывает Factories.Remove(InFactoryName)
131 Вызывает Factories.ValueStableSort( [](const TSharedRef<IMediaImageViewerFactory>& InA, const TSharedRef<IMediaImageViewerFactory>& InB) { return InA->Priority < InB->Priority; } )
```

<a id="sym-460209"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory::__anon0498d47a0302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 133 · function

```
UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory::__anon0498d47a0302(const TSharedRef<IMediaImageViewerFactory>& InA, const TSharedRef<IMediaImageViewerFactory>& InB)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает InA->Priority < InB->Priority
```

<a id="sym-460210"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 139 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::OpenTab()
```

Возвращает результат OpenTab с аргументами {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает OpenTab({})
```

<a id="sym-460211"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 144 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::OpenTab(const FMediaViewerArgs & InMediaViewerArgs)
```

AST · строки 144–178

```
146 Объявляет — TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab();
148 Если (!ViewerTab.IsValid())
152   Записывает в ViewerTab значение SpawnTab()
154   Если (!ViewerTab.IsValid())
156     Возвращает false
160 Если (ViewerTab->GetArgs() == InMediaViewerArgs)
162   Возвращает true
165 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewers[static_cast<int32>(EMediaImageViewerPosition::COUNT)] = { ViewerTab->GetImageViewer(EMediaImageViewerPosition::First), ViewerTab->GetImageViewer(EMediaImageViewerPosition::Second) };
171 Записывает в ViewerTab значение CreateMediaViewer(InMediaViewerArgs)
172 Вызывает ViewerTab->SetImageViewer(EMediaImageViewerPosition::First, ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)])
173 Вызывает ViewerTab->SetImageViewer(EMediaImageViewerPosition::Second, ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)])
175 Вызывает SetTabBody(ViewerTab.ToSharedRef())
177 Возвращает true
```

<a id="sym-460212"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 180 · function

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::FMediaViewerModule::GetLibrary() const
```

AST · строки 180–183

```
182 Возвращает Library
```

<a id="sym-460213"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 185 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(const FAssetData & InAssetData) const
```

AST · строки 185–196

```
187 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
189   Если (FactoryPair.Value->SupportsAsset(InAssetData))
191     Возвращает FactoryPair.Value->CreateLibraryItem(InAssetData)
195 Возвращает nullptr
```

<a id="sym-460214"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 198 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

AST · строки 198–209

```
200 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
202   Если (FactoryPair.Value->SupportsObject(InObject))
204     Возвращает FactoryPair.Value->CreateLibraryItem(InObject)
208 Возвращает nullptr
```

<a id="sym-460215"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 211 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(FName InItemType,const FMediaViewerLibraryItem & InSavedItem) const
```

AST · строки 211–222

```
213 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
215   Если (FactoryPair.Value->SupportsItemType(InItemType))
217     Возвращает FactoryPair.Value->CreateLibraryItem(InSavedItem)
221 Возвращает nullptr
```

<a id="sym-460216"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 224 · function

```
TSharedRef<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::CreateMediaViewer(const FMediaViewerArgs & InArgs)
```

Возвращает результат SNew с аргументами SMediaViewerTab, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает SNew(SMediaViewerTab, InArgs)
```

<a id="sym-460217"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 229 · function

```
TSharedRef<IMediaViewerLibraryWidget> UE::MediaViewer::Private::FMediaViewerModule::CreateLibrary(const IMediaViewerLibraryWidget::FArgs & InArgs)
```

AST · строки 229–232

```
231 Возвращает SNew(SMediaViewerLibrary, InArgs, MakeShared<FMediaViewerDelegates>())
```

<a id="sym-460218"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenStandaloneTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 234 · function

```
TSharedPtr<SDockTab> UE::MediaViewer::Private::FMediaViewerModule::OpenStandaloneTab()
```

AST · строки 234–263

```
236 Объявляет — TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager();
238 Если (!TabManager.IsValid())
240   Возвращает nullptr
243 Объявляет — TSharedRef<SMediaViewerTab> ViewerTab = CreateMediaViewer({});
245 Объявляет — TSharedRef<SDockTab> StandaloneTab = SNew(SDockTab) .Label(LOCTEXT("MediaViewerTitleStandalone", "Media Viewer (Standalone)")) .ContentPadding(3.f) [ // Create with default settings ViewerTab ];
253 Вызывает StandaloneTab->SetTabIcon(FAppStyle::Get().GetBrush("Sequencer.Tracks.Media"))
255 Вызывает TabManager->InsertNewDocumentTab( TabId, StandaloneTabId, FTabManager::FLiveTabSearch(), StandaloneTab )
262 Возвращает StandaloneTab
```

<a id="sym-460219"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 265 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasImage(EMediaImageViewerPosition InPosition) const
```

AST · строки 265–270

```
267 Объявляет — TSharedPtr<FMediaImageViewer> Viewer = GetImage(InPosition);
269 Возвращает Viewer.IsValid() && Viewer != FNullImageViewer::GetNullImageViewer()
```

<a id="sym-460220"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 272 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaViewerModule::GetImage(EMediaImageViewerPosition InPosition) const
```

AST · строки 272–280

```
274 Если (TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab())
276   Возвращает ViewerTab->GetImageViewer(InPosition)
279 Возвращает nullptr
```

<a id="sym-460221"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 282 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const FAssetData & InAssetData)
```

AST · строки 282–313

```
284 Объявляет — TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab();
286 Если (!ViewerTab.IsValid())
288   Возвращает false
291 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer;
293 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
295   Если (FactoryPair.Value->SupportsAsset(InAssetData))
297     Если (TSharedPtr<FMediaImageViewer> CreatedImageViewer = FactoryPair.Value->CreateImageViewer(InAssetData))
299       Записывает в ImageViewer значение CreatedImageViewer
300       Выходит из ближайшего цикла или switch — break;
305 Если (!ImageViewer)
307   Возвращает false
310 Вызывает ViewerTab->SetImageViewer(InPosition, ImageViewer.ToSharedRef())
312 Возвращает true
```

<a id="sym-460222"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 315 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,UObject * InObject)
```

AST · строки 315–353

```
317 Если (!InObject)
319   Возвращает false
322 Объявляет — TNotNull<UObject*> NotNullObject = InObject;
324 Объявляет — TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab();
326 Если (!ViewerTab.IsValid())
328   Возвращает false
331 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer;
333 Перебор — for (const TPair<FName, TSharedRef<IMediaImageViewerFactory>>& FactoryPair : Factories)
335   Если (FactoryPair.Value->SupportsObject(NotNullObject))
337     Если (TSharedPtr<FMediaImageViewer> CreatedImageViewer = FactoryPair.Value->CreateImageViewer(NotNullObject))
339       Записывает в ImageViewer значение CreatedImageViewer
340       Выходит из ближайшего цикла или switch — break;
345 Если (!ImageViewer)
347   Возвращает false
350 Вызывает ViewerTab->SetImageViewer(InPosition, ImageViewer.ToSharedRef())
352 Возвращает true
```

<a id="sym-460223"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 355 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const TSharedRef<FMediaImageViewer> InImageViewer)
```

AST · строки 355–364

```
357 Если (TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab())
359   Вызывает ViewerTab->SetImageViewer(InPosition, InImageViewer)
360   Возвращает true
363 Возвращает false
```

<a id="sym-460224"></a>

## UE::MediaViewer::Private::FMediaViewerModule::ClearImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 366 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::ClearImage(EMediaImageViewerPosition InPosition)
```

AST · строки 366–375

```
368 Если (TSharedPtr<SMediaViewerTab> ViewerTab = GetLiveTab())
370   Вызывает ViewerTab->SetImageViewer(InPosition, nullptr)
371   Возвращает true
374 Возвращает false
```

<a id="sym-460225"></a>

## UE::MediaViewer::Private::FMediaViewerModule::StartupModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 377 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::StartupModule()
```

AST · строки 377–394

```
379 Вызывает FMediaViewerStyle::Get()
380 Вызывает FMediaViewerCommands::Register()
381 Вызывает RegisterDefaultImageViewers()
382 Вызывает FMediaViewerContentBrowserIntegration::Get()->Integrate()
384 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
385 Вызывает LevelEditorModule.OnLevelEditorCreated().AddLambda( [this](TSharedPtr<ILevelEditor> InLevelEditor) { if (InLevelEditor.IsValid()) { RegisterLevelEditorMenuItems(); } } )
```

<a id="sym-460226"></a>

## UE::MediaViewer::Private::FMediaViewerModule::StartupModule::__anon0498d47a0402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 387 · function

```
UE::MediaViewer::Private::FMediaViewerModule::StartupModule::__anon0498d47a0402(TSharedPtr<ILevelEditor> InLevelEditor)
```

Лямбда AST · строки 387–392

```
386 Захват лямбды — [this]
388 Если (InLevelEditor.IsValid())
390   Вызывает RegisterLevelEditorMenuItems()
```

<a id="sym-460227"></a>

## UE::MediaViewer::Private::FMediaViewerModule::ShutdownModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 396 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::ShutdownModule()
```

AST · строки 396–403

```
398 Вызывает UnregisterAllImageViewers()
399 Вызывает UnregisterLevelEditorMenuItems()
400 Вызывает FMediaViewerCommands::Unregister()
401 Вызывает FMediaViewerContentBrowserIntegration::Get()->Disintegrate()
402 Вызывает FMediaViewerUtils::ReleasePreloadedMaterialAssets()
```

<a id="sym-460228"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OnTabClosed

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 405 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::OnTabClosed(TSharedRef<SDockTab> InDockTab)
```

AST · строки 405–418

```
407 Объявляет — TSharedRef<SWidget> Content = InDockTab->GetContent();
409 Если (Content->GetWidgetClass().GetWidgetType() == SMediaViewerTab::StaticWidgetClass().GetWidgetType())
411   Объявляет — TSharedRef<SMediaViewerTab> MediaViewerTab = StaticCastSharedRef<SMediaViewerTab>(Content);
412   Вызывает MediaViewerTab->GetViewer()->SaveLastOpenedState(/* Save config */ false)
414   Объявляет — UMediaViewerLibraryIni& Ini = UMediaViewerLibraryIni::Get();
415   Вызывает Ini.SaveLibrary(MediaViewerTab->GetLibrary())
416   Вызывает Ini.SaveConfig()
```

<a id="sym-460229"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterLevelEditorMenuItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 420 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterLevelEditorMenuItems()
```

AST · строки 420–435

```
422 Если (TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager())
424   Вызывает UnregisterLevelEditorMenuItems()
426   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = TabManager->RegisterTabSpawner( TabId, FOnSpawnTab::CreateRaw(this, &FMediaViewerModule::CreateTab)) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Media")) .SetDisplayName(LOCTEXT("OpenMediaViewer", "Media Viewer")) .SetTooltipText(LOCTEXT("OpenMediaViewerTooltip", "Open the Media Viewer")) .SetMenuType(ETabSpawnerMenuType::Enabled) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory());
```

<a id="sym-460230"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterLevelEditorMenuItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 437 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterLevelEditorMenuItems()
```

AST · строки 437–443

```
439 Если (TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager())
441   Вызывает TabManager->UnregisterTabSpawner(TabId)
```

<a id="sym-460231"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetLiveTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 445 · function

```
TSharedPtr<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::GetLiveTab() const
```

AST · строки 445–467

```
447 Объявляет — TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager();
449 Если (!TabManager.IsValid())
451   Возвращает nullptr
454 Объявляет — const FName ResolvedTabId = TabId;
456 Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(ResolvedTabId))
458   Объявляет — TSharedRef<SWidget> TabContent = Tab->GetContent();
460   Если (TabContent->GetWidgetClass().GetWidgetType() == SMediaViewerTab::StaticWidgetClass().GetWidgetType())
462     Возвращает StaticCastSharedRef<SMediaViewerTab>(TabContent)
466 Возвращает nullptr
```

<a id="sym-460232"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SpawnTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 469 · function

```
TSharedPtr<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::SpawnTab() const
```

AST · строки 469–491

```
471 Объявляет — TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager();
473 Если (!TabManager.IsValid())
475   Возвращает nullptr
478 Объявляет — const FName ResolvedTabId = TabId;
480 Если (TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(ResolvedTabId))
482   Объявляет — TSharedRef<SWidget> TabContent = Tab->GetContent();
484   Если (TabContent->GetWidgetClass().GetWidgetType() == SMediaViewerTab::StaticWidgetClass().GetWidgetType())
486     Возвращает StaticCastSharedRef<SMediaViewerTab>(TabContent)
490 Возвращает nullptr
```

<a id="sym-460233"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 493 · function

```
TSharedRef<SDockTab> UE::MediaViewer::Private::FMediaViewerModule::CreateTab(const FSpawnTabArgs & InArgs)
```

AST · строки 493–505

```
495 Объявляет — TSharedRef<SMediaViewerTab> ViewerTab = CreateMediaViewer({});
497 Возвращает SNew(SDockTab) .Label(LOCTEXT("MediaViewerTitle", "Media Viewer")) .ContentPadding(3.f) .OnTabClosed_Static(&FMediaViewerModule::OnTabClosed) [ // Create with default settings ViewerTab ]
```

<a id="sym-460234"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetTabBody

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 507 · function

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetTabBody(const TSharedRef<SMediaViewerTab> & InViewerTab)
```

AST · строки 507–524

```
509 Объявляет — TSharedPtr<FTabManager> TabManager = UE::MediaViewer::Private::GetLevelEditorTabManager();
511 Если (!TabManager.IsValid())
513   Возвращает false
516 Объявляет — const FName ResolvedTabId = TabId;
518 Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(ResolvedTabId))
520   Вызывает Tab->SetContent(InViewerTab)
523 Возвращает false
```

<a id="sym-460235"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterDefaultImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 526 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterDefaultImageViewers()
```

AST · строки 526–534

```
528 Вызывает RegisterFactory(FColorImageViewer::ItemTypeName, MakeShared<FColorImageViewer::FFactory>())
529 Вызывает RegisterFactory(FMaterialInterfaceImageViewer::ItemTypeName, MakeShared<FMaterialInterfaceImageViewer::FFactory>())
530 Вызывает RegisterFactory(FMediaSourceImageViewer::ItemTypeName_Asset, MakeShared<FMediaSourceImageViewer::FFactory>())
531 Вызывает RegisterFactory(FMediaTextureImageViewer::ItemTypeName, MakeShared<FMediaTextureImageViewer::FFactory>())
532 Вызывает RegisterFactory(FTexture2DImageViewer::ItemTypeName, MakeShared<FTexture2DImageViewer::FFactory>())
533 Вызывает RegisterFactory(FTextureRenderTarget2DImageViewer::ItemTypeName, MakeShared<FTextureRenderTarget2DImageViewer::FFactory>())
```

<a id="sym-460236"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterAllImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 536 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterAllImageViewers()
```

Передаёт управление Factories.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает Factories.Reset()
```

<a id="sym-460237"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SaveHistory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 541 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::SaveHistory(const TSharedRef<SMediaViewerLibrary> InLibrary)
```

AST · строки 541–543

```
542 Пустое тело функции.
```

<a id="sym-460238"></a>

## UE::MediaViewer::Private::FMediaViewerModule::LoadHistory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.cpp, строка 545 · function

```
void UE::MediaViewer::Private::FMediaViewerModule::LoadHistory(const TSharedRef<SMediaViewerLibrary> InLibrary)
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-460239"></a>

## UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 30 · prototype

```
UE::MediaViewer::Private::FMediaViewerModule::FMediaViewerModule()
```

[Разбор связанной реализации](symbols-0461.md#sym-460201)

<a id="sym-460240"></a>

## UE::MediaViewer::Private::FMediaViewerModule::IsFactoryRegistered

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 33 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::IsFactoryRegistered(FName InFactoryName) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460203)

Комментарий исходника

```
~ Begin IMediaViewerModule
```

<a id="sym-460241"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 34 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460204)

<a id="sym-460242"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 35 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasFactoryFor(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460205)

<a id="sym-460243"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 36 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterFactory(FName InFactoryName,const TSharedRef<IMediaImageViewerFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0461.md#sym-460206)

<a id="sym-460244"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 37 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterFactory(FName InFactoryName)
```

[Разбор связанной реализации](symbols-0461.md#sym-460208)

<a id="sym-460245"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 38 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::OpenTab()
```

[Разбор связанной реализации](symbols-0461.md#sym-460210)

<a id="sym-460246"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 39 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::OpenTab(const FMediaViewerArgs & InMediaViewerArgs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460211)

<a id="sym-460247"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 40 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::FMediaViewerModule::GetLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460212)

<a id="sym-460248"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 41 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460213)

<a id="sym-460249"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 42 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460214)

<a id="sym-460250"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 43 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaViewerModule::CreateLibraryItem(FName InItemType,const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460215)

<a id="sym-460251"></a>

## UE::MediaViewer::Private::FMediaViewerModule::HasImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 44 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::HasImage(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460219)

<a id="sym-460252"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 45 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaViewerModule::GetImage(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460220)

<a id="sym-460253"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 46 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0461.md#sym-460221)

<a id="sym-460254"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 47 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,UObject * InObject)
```

[Разбор связанной реализации](symbols-0461.md#sym-460222)

<a id="sym-460255"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 48 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const TSharedRef<FMediaImageViewer> InImageViewer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460223)

<a id="sym-460256"></a>

## UE::MediaViewer::Private::FMediaViewerModule::ClearImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 49 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::ClearImage(EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460224)

<a id="sym-460257"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 50 · prototype

```
TSharedRef<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::CreateMediaViewer(const FMediaViewerArgs & InMediaViewerArgs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460216)

<a id="sym-460258"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 51 · prototype

```
TSharedRef<IMediaViewerLibraryWidget> UE::MediaViewer::Private::FMediaViewerModule::CreateLibrary(const IMediaViewerLibraryWidget::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460217)

<a id="sym-460259"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OpenStandaloneTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 52 · prototype

```
TSharedPtr<SDockTab> UE::MediaViewer::Private::FMediaViewerModule::OpenStandaloneTab()
```

[Разбор связанной реализации](symbols-0461.md#sym-460218)

<a id="sym-460260"></a>

## UE::MediaViewer::Private::FMediaViewerModule::StartupModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 56 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0461.md#sym-460225)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-460261"></a>

## UE::MediaViewer::Private::FMediaViewerModule::ShutdownModule

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 57 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0461.md#sym-460227)

<a id="sym-460262"></a>

## UE::MediaViewer::Private::FMediaViewerModule::OnTabClosed

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 61 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::OnTabClosed(TSharedRef<SDockTab> InDockTab)
```

[Разбор связанной реализации](symbols-0461.md#sym-460228)

<a id="sym-460263"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterLevelEditorMenuItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 66 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterLevelEditorMenuItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460229)

<a id="sym-460264"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterLevelEditorMenuItems

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 67 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterLevelEditorMenuItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460230)

<a id="sym-460265"></a>

## UE::MediaViewer::Private::FMediaViewerModule::GetLiveTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 69 · prototype

```
TSharedPtr<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::GetLiveTab() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460231)

<a id="sym-460266"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SpawnTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 71 · prototype

```
TSharedPtr<SMediaViewerTab> UE::MediaViewer::Private::FMediaViewerModule::SpawnTab() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460232)

<a id="sym-460267"></a>

## UE::MediaViewer::Private::FMediaViewerModule::CreateTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 73 · prototype

```
TSharedRef<SDockTab> UE::MediaViewer::Private::FMediaViewerModule::CreateTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460233)

<a id="sym-460268"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SetTabBody

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 75 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerModule::SetTabBody(const TSharedRef<SMediaViewerTab> & InViewerTab)
```

[Разбор связанной реализации](symbols-0461.md#sym-460234)

<a id="sym-460269"></a>

## UE::MediaViewer::Private::FMediaViewerModule::RegisterDefaultImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 77 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::RegisterDefaultImageViewers()
```

[Разбор связанной реализации](symbols-0461.md#sym-460235)

<a id="sym-460270"></a>

## UE::MediaViewer::Private::FMediaViewerModule::UnregisterAllImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 78 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::UnregisterAllImageViewers()
```

[Разбор связанной реализации](symbols-0461.md#sym-460236)

<a id="sym-460271"></a>

## UE::MediaViewer::Private::FMediaViewerModule::SaveHistory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 80 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::SaveHistory(const TSharedRef<SMediaViewerLibrary> InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460237)

<a id="sym-460272"></a>

## UE::MediaViewer::Private::FMediaViewerModule::LoadHistory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerModule.h, строка 82 · prototype

```
void UE::MediaViewer::Private::FMediaViewerModule::LoadHistory(const TSharedRef<SMediaViewerLibrary> InLibrary)
```

[Разбор связанной реализации](symbols-0461.md#sym-460238)

<a id="sym-460273"></a>

## UE::MediaViewer::Private::FMediaViewerStyle::FMediaViewerStyle

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerStyle.cpp, строка 20 · function

```
UE::MediaViewer::Private::FMediaViewerStyle::FMediaViewerStyle()
```

AST · строки 20–89

```
21 Инициализирует — : FSlateStyleSet(StyleName)
23 Объявляет — const FVector2D Image16x16(16);
24 Объявляет — const FVector2D Image20x20(20);
26 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
27 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
29 Объявляет — FTextBlockStyle NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
30 Вызывает NormalText.SetFont(IDetailLayoutBuilder::GetDetailFont())
31 Вызывает NormalText.SetShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor())
32 Вызывает NormalText.SetShadowOffset(FVector2D(1.0, 1.0))
33 Вызывает Set("RichTextBlock.Normal", NormalText)
34 Вызывает Set("RichTextBlock.Red", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(1.0f, 0.1f, 0.1f)))
35 Вызывает Set("RichTextBlock.Green", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(0.1f, 1.0f, 0.1f)))
36 Вызывает Set("RichTextBlock.Blue", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(0.1f, 0.1f, 1.0f)))
38 Объявляет — FSlateBrush* BrushTableRowOdd = new FSlateBrush();
39 Записывает в BrushTableRowOdd->TintColor значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
40 Вызывает Set("TableRowOdd", BrushTableRowOdd)
42 Объявляет — FButtonStyle LibraryButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
43 Вызывает LibraryButtonStyle.SetNormalPadding(FMargin(3.f, 0.f, 3.f, 0.f))
44 Вызывает LibraryButtonStyle.SetPressedPadding(FMargin(3.f, 0.f, 3.f, 0.f))
45 Вызывает Set("LibraryButtonStyle", LibraryButtonStyle)
47 Объявляет — FButtonStyle ToolbarButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
48 Вызывает ToolbarButtonStyle.SetNormalPadding(FMargin(0.f, 0.f, 0.f, 0.f))
49 Вызывает ToolbarButtonStyle.SetPressedPadding(FMargin(0.f, 0.f, 0.f, 0.f))
50 Вызывает Set("ToolbarButtonStyle", ToolbarButtonStyle)
52 Вызывает Set("MediaButtons", FButtonStyle(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Animation.PlayControlsButton")) .SetNormal(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f), 3.f, Image20x20)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(0.1f, 0.1f, 0.1f, 0.5f), 3.f, Image20x20)) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 2.f, 2.f, 2.f)))
60 Вызывает Set("LibraryButtons", FButtonStyle(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Animation.PlayControlsButton")) .SetNormal(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f), 3.f, Image20x20)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(0.1f, 0.1f, 0.1f, 0.5f), 3.f, Image20x20)) .SetNormalPadding(FMargin(2.f, 0.f, 2.f, 0.f)) .SetPressedPadding(FMargin(2.f, 0.f, 2.f, 0.f)))
68 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME))
70   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Content")))
71   Вызывает Set("ColorChip", new IMAGE_BRUSH_SVG(TEXT("color-chip"), FVector2D(12.0)))
75 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EngineContentDir() / "Slate")
77 Вызывает Set("MediaViewer.CopyTransform", new IMAGE_BRUSH_SVG("Starship/Common/Copy", Image16x16))
78 Вызывает Set("MediaViewer.ToggleOverlay", new IMAGE_BRUSH_SVG("Starship/Common/visible", Image16x16))
80 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
82 Вызывает Set("MediaViewer.ResetTransform", new IMAGE_BRUSH_SVG("Starship/Common/ResetCamera", Image16x16))
83 Вызывает Set("MediaViewer.AddToLibrary", new IMAGE_BRUSH_SVG("Starship/Common/Unpinned", Image16x16))
84 Вызывает Set("MediaViewer.ToggleLockedTransform", new IMAGE_BRUSH( "Common/link", Image16x16))
85 Вызывает Set("MediaViewer.ResetAllTransforms", new IMAGE_BRUSH_SVG("Starship/Common/ResetCamera", Image16x16))
86 Вызывает Set("MediaViewer.SwapAB", new IMAGE_BRUSH( "Icons/Paint/Paint_SwapColors_40x", Image16x16))
88 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-460274"></a>

## UE::MediaViewer::Private::FMediaViewerStyle::~FMediaViewerStyle

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerStyle.cpp, строка 91 · function

```
UE::MediaViewer::Private::FMediaViewerStyle::~FMediaViewerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-460275"></a>

## UE::MediaViewer::Private::FMediaViewerStyle::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerStyle.cpp, строка 96 · function

```
FMediaViewerStyle & UE::MediaViewer::Private::FMediaViewerStyle::Get()
```

Границы Ctags · строки 96–100

```
98 Объявляет — static FMediaViewerStyle Instance;
99 Возвращает Instance
```

<a id="sym-460276"></a>

## UE::MediaViewer::Private::FMediaViewerStyle::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerStyle.h, строка 18 · prototype

```
FMediaViewerStyle & UE::MediaViewer::Private::FMediaViewerStyle::Get()
```

[Разбор связанной реализации](symbols-0461.md#sym-460275)

<a id="sym-460277"></a>

## UE::MediaViewer::Private::FMediaViewerStyle::FMediaViewerStyle

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerStyle.h, строка 21 · prototype

```
UE::MediaViewer::Private::FMediaViewerStyle::FMediaViewerStyle()
```

[Разбор связанной реализации](symbols-0461.md#sym-460273)

<a id="sym-460278"></a>

## UE::MediaViewer::Private::PreloadedMaterials::ConditionalPreloadAndCompileMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 47 · function

```
void UE::MediaViewer::Private::PreloadedMaterials::ConditionalPreloadAndCompileMaterial(const TCHAR * InMaterialPath,TStrongObjectPtr<UMaterial> & InOutMaterial)
```

AST · строки 47–69

```
50 Если (InOutMaterial.IsValid() && FSoftObjectPath(InOutMaterial.Get()) != FSoftObjectPath(InMaterialPath))
52   Вызывает UE_LOGF(LogMediaViewer, Error, "Preloaded material path mismatch: expected \"%ls\", got \"%ls\". Discarding for reload.", InMaterialPath, *InOutMaterial->GetPathName())
54   Вызывает InOutMaterial.Reset()
57 Если (!InOutMaterial.IsValid())
59   Вызывает InOutMaterial.Reset(LoadObject<UMaterial>(nullptr, InMaterialPath))
61   Если (!InOutMaterial.IsValid())
63     Вызывает UE_LOGF(LogMediaViewer, Error, "Failed to preload material \"%ls\"", InMaterialPath)
64     Завершает вызов без значения
67   Вызывает FMediaViewerUtils::ConditionallyCompileMaterial(InOutMaterial.Get())
```

<a id="sym-460279"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::PreloadMaterialAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 72 · function

```
void UE::MediaViewer::Private::FMediaViewerUtils::PreloadMaterialAssets()
```

Передаёт управление PreloadedMaterials::ConditionalPreloadAndCompileMaterial с аргументами MipRenderMaterialPath, PreloadedMaterials::MipRenderMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 72–76

```
74 Вызывает PreloadedMaterials::ConditionalPreloadAndCompileMaterial(MipRenderMaterialPath, PreloadedMaterials::MipRenderMaterial)
```

<a id="sym-460280"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::ReleasePreloadedMaterialAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 78 · function

```
void UE::MediaViewer::Private::FMediaViewerUtils::ReleasePreloadedMaterialAssets()
```

Передаёт управление PreloadedMaterials::MipRenderMaterial.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает PreloadedMaterials::MipRenderMaterial.Reset()
```

<a id="sym-460281"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::ConditionallyCompileMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 83 · function

```
void UE::MediaViewer::Private::FMediaViewerUtils::ConditionallyCompileMaterial(TNotNull<UMaterialInterface * > InMaterial)
```

AST · строки 83–96

```
86 Если (UMaterial* BaseMaterial = InMaterial->GetMaterial())
88   Если (FMaterialResource* Resource = BaseMaterial->GetMaterialResource(GMaxRHIShaderPlatform))
90     Если (!Resource->IsGameThreadShaderMapComplete())
92       Вызывает Resource->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::Normal)
```

<a id="sym-460282"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::IsMaterialShaderMapComplete

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 98 · function

```
bool UE::MediaViewer::Private::FMediaViewerUtils::IsMaterialShaderMapComplete(TNotNull<UMaterialInterface * > InMaterial)
```

AST · строки 98–109

```
100 Если (const UMaterial* BaseMaterial = InMaterial->GetMaterial())
102   Если (const FMaterialResource* Resource = BaseMaterial->GetMaterialResource(GMaxRHIShaderPlatform))
104     Возвращает Resource->IsGameThreadShaderMapComplete()
108 Возвращает false
```

<a id="sym-460283"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 111 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaViewerUtils::GetPixelColor(TArrayView64<uint8> InPixelData,EPixelFormat InPixelFormat,const FIntPoint & InTextureSize,const FIntPoint & InPixelCoords,int32 InMipLevel)
```

AST · строки 111–229

```
115 Если (InPixelData.Num() < (InTextureSize.X * InTextureSize.Y))
117   Возвращает {}
120 Объявляет — TVariant<FColor, FLinearColor> ColorVariant;
122 Объявляет — const int32 MipSize = InPixelData.Num();
123 Объявляет — const int32 StripeSize = MipSize / InTextureSize.Y;
124 Объявляет — const int32 StripeOffset = StripeSize * InPixelCoords.Y;
126 Выбор ветви — switch (InPixelFormat)
128   Ветка EPixelFormat::PF_R8
130     Объявляет — const int32 PixelOffset = StripeOffset + InPixelCoords.X;
131     Объявляет — FColor Color;
132     Записывает в Color.R значение InPixelData[PixelOffset]
133     Записывает в Color.G значение 0
134     Записывает в Color.B значение 0
135     Записывает в Color.A значение 255
136     Вызывает ColorVariant.Set<FColor>(Color)
137     Выходит из ближайшего цикла или switch — break;
140   Ветка EPixelFormat::PF_G8
142     Объявляет — const int32 PixelOffset = StripeOffset + InPixelCoords.X;
143     Объявляет — FColor Color;
144     Записывает в Color.R значение 0
145     Записывает в Color.G значение InPixelData[PixelOffset]
146     Записывает в Color.B значение 0
147     Записывает в Color.A значение 255
148     Вызывает ColorVariant.Set<FColor>(Color)
149     Выходит из ближайшего цикла или switch — break;
152   Ветка EPixelFormat::PF_A8
154     Объявляет — const int32 PixelOffset = StripeOffset + InPixelCoords.X;
155     Объявляет — FColor Color;
156     Записывает в Color.R значение 0
157     Записывает в Color.G значение 0
158     Записывает в Color.B значение 0
159     Записывает в Color.A значение InPixelData[PixelOffset]
160     Вызывает ColorVariant.Set<FColor>(Color)
161     Выходит из ближайшего цикла или switch — break;
164   Ветка EPixelFormat::PF_R8G8
166     Объявляет — const int32 PixelOffset = StripeOffset + (InPixelCoords.X * 2);
167     Объявляет — FColor Color;
168     Записывает в Color.R значение InPixelData[PixelOffset]
169     Записывает в Color.G значение InPixelData[PixelOffset + 1]
170     Записывает в Color.B значение 0
171     Записывает в Color.A значение 255
172     Вызывает ColorVariant.Set<FColor>(Color)
173     Выходит из ближайшего цикла или switch — break;
176   Ветка EPixelFormat::PF_R8G8B8
178     Объявляет — const int32 PixelOffset = StripeOffset + (InPixelCoords.X * 3);
179     Объявляет — FColor Color;
180     Записывает в Color.R значение InPixelData[PixelOffset]
181     Записывает в Color.G значение InPixelData[PixelOffset + 1]
182     Записывает в Color.B значение InPixelData[PixelOffset + 2]
183     Записывает в Color.A значение 255
184     Вызывает ColorVariant.Set<FColor>(Color)
185     Выходит из ближайшего цикла или switch — break;
188   Ветка EPixelFormat::PF_R8G8B8A8
190     Объявляет — const int32 PixelOffset = StripeOffset + (InPixelCoords.X * 4);
191     Объявляет — FColor Color;
192     Записывает в Color.R значение InPixelData[PixelOffset]
193     Записывает в Color.G значение InPixelData[PixelOffset + 1]
194     Записывает в Color.B значение InPixelData[PixelOffset + 2]
195     Записывает в Color.A значение InPixelData[PixelOffset + 3]
196     Вызывает ColorVariant.Set<FColor>(Color)
197     Выходит из ближайшего цикла или switch — break;
200   Ветка EPixelFormat::PF_B8G8R8A8
202     Объявляет — const int32 PixelOffset = StripeOffset + (InPixelCoords.X * 4);
203     Объявляет — FColor Color;
204     Записывает в Color.R значение InPixelData[PixelOffset + 2]
205     Записывает в Color.G значение InPixelData[PixelOffset + 1]
206     Записывает в Color.B значение InPixelData[PixelOffset]
207     Записывает в Color.A значение InPixelData[PixelOffset + 3]
208     Вызывает ColorVariant.Set<FColor>(Color)
209     Выходит из ближайшего цикла или switch — break;
212   Ветка EPixelFormat::PF_A8R8G8B8
214     Объявляет — const int32 PixelOffset = StripeOffset + (InPixelCoords.X * 4);
215     Объявляет — FColor Color;
216     Записывает в Color.R значение InPixelData[PixelOffset + 1]
217     Записывает в Color.G значение InPixelData[PixelOffset + 2]
218     Записывает в Color.B значение InPixelData[PixelOffset + 3]
219     Записывает в Color.A значение InPixelData[PixelOffset]
220     Вызывает ColorVariant.Set<FColor>(Color)
221     Выходит из ближайшего цикла или switch — break;
224   Ветка default
225     Возвращает {}
228 Возвращает ColorVariant
```

<a id="sym-460284"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CreateRenderTarget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 231 · function

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMediaViewerUtils::CreateRenderTarget(const FIntPoint & InSize,bool bInTransparent,ETextureRenderTargetFormat InFormat)
```

AST · строки 231–244

```
233 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
234 Вызывает check(RenderTarget)
235 Записывает в RenderTarget->RenderTargetFormat значение InFormat
236 Записывает в RenderTarget->bAutoGenerateMips значение false
237 Записывает в RenderTarget->bCanCreateUAV значение false
238 Записывает в RenderTarget->ClearColor значение bInTransparent ? FLinearColor::Transparent : FLinearColor::Black
239 Вызывает RenderTarget->InitAutoFormat(InSize.X, InSize.Y)
240 Вызывает RenderTarget->UpdateResourceImmediate(true)
241 Вызывает RenderTarget->AddAssetUserData(NewObject<UMediaViewerUserData>(RenderTarget))
243 Возвращает RenderTarget
```

<a id="sym-460285"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 246 · function

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial(TNotNull<UMaterialInterface * > InMaterial)
```

AST · строки 246–256

```
248 Объявляет — UTextureRenderTarget2D* RenderTarget = CreateRenderTarget(FIntPoint(256, 256), InMaterial->IsUIMaterial());
250 Если (!RenderMaterial(InMaterial, TNotNull<UTextureRenderTarget2D*>(RenderTarget)))
252   Вызывает UE_LOGF(LogMediaViewer, Error, "Failed to render material %ls.", *InMaterial->GetName())
255 Возвращает RenderTarget
```

<a id="sym-460286"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 258 · function

```
bool UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial(const TNotNull<UMaterialInterface * > InMaterial,const TNotNull<UTextureRenderTarget2D * > InRenderTarget,const EShaderCompileFlags InFlags)
```

AST · строки 258–293

```
263 Если (!InMaterial->IsUIMaterial())
265   Возвращает false
268 Если (EnumHasAnyFlags(InFlags, EShaderCompileFlags::EnsureIsComplete))
270   Вызывает InMaterial->EnsureIsComplete()
272 Иначе
272   Если (!IsMaterialShaderMapComplete(InMaterial))
274     Возвращает false
278 Объявляет — constexpr bool bUseGammaCorrection = true;
279 Объявляет — FWidgetRenderer WidgetRenderer(bUseGammaCorrection);
281 Объявляет — const FVector2D DrawSize = FVector2D(InRenderTarget->GetSurfaceWidth(), InRenderTarget->GetSurfaceHeight());
283 Объявляет — FSlateMaterialBrush UIMaterialBrush(DrawSize);
284 Вызывает UIMaterialBrush.SetMaterial(InMaterial)
286 Объявляет — TSharedRef<SImage> Image = SNew(SImage) .Image(&UIMaterialBrush);
289 Объявляет — constexpr float DeltaTime = 0.f;
290 Вызывает WidgetRenderer.DrawWidget(InRenderTarget, Image, DrawSize, DeltaTime)
292 Возвращает true
```

<a id="sym-460287"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CreateStructDetailsView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 295 · function

```
TSharedRef<IStructureDetailsView> UE::MediaViewer::Private::FMediaViewerUtils::CreateStructDetailsView(TSharedRef<FStructOnScope> InStructOnScope,const FText & InCustomName,FNotifyHook * InNotifyHook)
```

AST · строки 295–322

```
298 Объявляет — FDetailsViewArgs DetailsArgs;
299 Записывает в DetailsArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
300 Записывает в DetailsArgs.bAllowFavoriteSystem значение false
301 Записывает в DetailsArgs.bAllowMultipleTopLevelObjects значение false
302 Записывает в DetailsArgs.bAllowSearch значение false
303 Записывает в DetailsArgs.bCustomFilterAreaLocation значение false
304 Записывает в DetailsArgs.bCustomNameAreaLocation значение false
305 Записывает в DetailsArgs.bShowOptions значение false
306 Записывает в DetailsArgs.bShowObjectLabel значение false
307 Записывает в DetailsArgs.bShowPropertyMatrixButton значение false
308 Записывает в DetailsArgs.bShowScrollBar значение false
309 Записывает в DetailsArgs.bShowSectionSelector значение false
310 Записывает в DetailsArgs.bUpdatesFromSelection значение false
311 Записывает в DetailsArgs.NotifyHook значение InNotifyHook
313 Объявляет — FStructureDetailsViewArgs StructArgs;
314 Записывает в StructArgs.bShowAssets значение true
315 Записывает в StructArgs.bShowClasses значение true
316 Записывает в StructArgs.bShowInterfaces значение true
317 Записывает в StructArgs.bShowObjects значение true
319 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
321 Возвращает PropertyEditorModule.CreateStructureDetailView(DetailsArgs, StructArgs, InStructOnScope, InCustomName)
```

<a id="sym-460288"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 324 · function

```
FColor UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma(const FColor & InColor)
```

AST · строки 324–327

```
326 Возвращает CorrectGamma(InColor.ReinterpretAsLinear()).ToFColor(/* SRGB */ false)
```

<a id="sym-460289"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.cpp, строка 329 · function

```
FLinearColor UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma(const FLinearColor & InColor)
```

AST · строки 329–338

```
331 Объявляет — FLinearColor Color;
332 Записывает в Color.R значение UE::Color::EncodeSRGB(InColor.R)
333 Записывает в Color.G значение UE::Color::EncodeSRGB(InColor.G)
334 Записывает в Color.B значение UE::Color::EncodeSRGB(InColor.B)
335 Записывает в Color.A значение InColor.A
337 Возвращает Color
```

<a id="sym-460290"></a>

## UE::MediaViewer::Private::ENUM_CLASS_FLAGS

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 60 · prototype

```
UE::MediaViewer::Private::ENUM_CLASS_FLAGS(EShaderCompileFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-460291"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::PreloadMaterialAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 76 · prototype

```
void UE::MediaViewer::Private::FMediaViewerUtils::PreloadMaterialAssets()
```

[Разбор связанной реализации](symbols-0461.md#sym-460279)

Комментарий исходника

```
Loads the materials this module needs to render with and kicks off their shader
compilation in the background, so the shader maps are ready before any user-facing
code path tries to use them. Strong references are kept for the rest of the editor
session. Safe to call repeatedly; each load only happens once.
```

<a id="sym-460292"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::ReleasePreloadedMaterialAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 83 · prototype

```
void UE::MediaViewer::Private::FMediaViewerUtils::ReleasePreloadedMaterialAssets()
```

[Разбор связанной реализации](symbols-0461.md#sym-460280)

Комментарий исходника

```
Releases the strong references held by PreloadMaterialAssets. Must be called from
the module's ShutdownModule (i.e. before UObject teardown) so we don't reach into the
UObject system from a static destructor at process exit.
```

<a id="sym-460293"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::ConditionallyCompileMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 91 · prototype

```
void UE::MediaViewer::Private::FMediaViewerUtils::ConditionallyCompileMaterial(TNotNull<UMaterialInterface * > InMaterial)
```

[Разбор связанной реализации](symbols-0461.md#sym-460281)

Комментарий исходника

```
If the material's shader map for the current rendering platform is not complete yet,
submits an async compile job at Normal priority. Does not block the game thread:
callers needing the material to actually render should fall back gracefully until
the shader map reports complete.
```

<a id="sym-460294"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::IsMaterialShaderMapComplete

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 105 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerUtils::IsMaterialShaderMapComplete(TNotNull<UMaterialInterface * > InMaterial)
```

[Разбор связанной реализации](symbols-0461.md#sym-460282)

Комментарий исходника

```
Returns true only when the material's shader map for the current rendering platform
has been confirmed complete. Returns false in every other case, including:
  - the material has no parent UMaterial, or
  - the parent has no FMaterialResource for the current platform yet (a genuine
    not-ready signal that can appear, for example, after a feature-level switch).

Use to gate draw calls that depend on the shaders being ready without forcing a
synchronous compile. IsCompiling() / IsComplete() on a freshly created MID are
unreliable (see the comment on UMaterialInterface::EnsureIsComplete) - this is why
we query the parent's FMaterialResource directly.
```

<a id="sym-460295"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 108 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaViewerUtils::GetPixelColor(TArrayView64<uint8> InPixelData,EPixelFormat InPixelFormat,const FIntPoint & InTextureSize,const FIntPoint & InPixelCoords,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-0461.md#sym-460283)

Комментарий исходника

```
Retrieves the pixel color of a given pixel based on its pixel format. Or none if out of range.
```

<a id="sym-460296"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CreateRenderTarget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 115 · prototype

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMediaViewerUtils::CreateRenderTarget(const FIntPoint & InSize,bool bInTransparent,ETextureRenderTargetFormat InFormat=ETextureRenderTargetFormat::RTF_RGBA8)
```

[Разбор связанной реализации](symbols-0461.md#sym-460284)

Комментарий исходника

```
Creates a render target texture parented to the transient package. 
The target will have the @see UMediaViewerUserData asset data to differentiate it from other render targets.
```

<a id="sym-460297"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 123 · prototype

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial(TNotNull<UMaterialInterface * > InMaterial)
```

[Разбор связанной реализации](symbols-0461.md#sym-460285)

Комментарий исходника

```
Creates a 256x256 render target (@see CreateRenderTarget, transparent if the material is a
UI material) and renders the material to it. Inherits the two-arg overload's default
blocking behavior, so the returned RT is guaranteed populated on first use - intended for
one-shot callers (thumbnails, brush creation) that have no retry path.
```

<a id="sym-460298"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 135 · prototype

```
bool UE::MediaViewer::Private::FMediaViewerUtils::RenderMaterial(const TNotNull<UMaterialInterface * > InMaterial,const TNotNull<UTextureRenderTarget2D * > InRenderTarget,const EShaderCompileFlags InFlags=EShaderCompileFlags::Default)
```

[Разбор связанной реализации](symbols-0461.md#sym-460286)

Комментарий исходника

```
Renders the given material to the given render target using FWidgetRenderer and an
FSlateMaterialBrush. @see EShaderCompileFlags for blocking vs non-blocking behavior.

@return true if the render was issued, false if it was skipped. False can mean either the
  material is not a UI material, or (when EShaderCompileFlags::EnsureIsComplete is not set)
  the shader map wasn't complete. In the latter case the caller MUST treat the return as
  "try again later" - caching it as success will latch a transient not-ready result into
  a permanent black RT.
```

<a id="sym-460299"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CreateStructDetailsView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 141 · prototype

```
TSharedRef<IStructureDetailsView> UE::MediaViewer::Private::FMediaViewerUtils::CreateStructDetailsView(TSharedRef<FStructOnScope> InStructOnScope,const FText & InCustomName,FNotifyHook * InNotifyHook=nullptr)
```

[Разбор связанной реализации](symbols-0461.md#sym-460287)

Комментарий исходника

```
Creates a struct details view based on the given struct. The view will have most settings disabled for a clean view.
```

<a id="sym-460300"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 149 · prototype

```
FColor UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma(const FColor & InColor)
```

[Разбор связанной реализации](symbols-0461.md#sym-460288)

Комментарий исходника

```
Corrects the gamma levels in the given color.

@return The corrected color.
```

<a id="sym-460301"></a>

## UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma

Plugins/Media/MediaViewer/Source/MediaViewer/Private/MediaViewerUtils.h, строка 156 · prototype

```
FLinearColor UE::MediaViewer::Private::FMediaViewerUtils::CorrectGamma(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0461.md#sym-460289)

Комментарий исходника

```
Corrects the gamma levels in the given color.

@return The corrected color.
```

<a id="sym-460302"></a>

## UE::MediaViewer::Private::__anon16d136a20111::ComputeMipPair

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.cpp, строка 21 · function

```
bool UE::MediaViewer::Private::__anon16d136a20111::ComputeMipPair(const FViewerTileVisibilityProvider::FUpdateInputs & InInputs,int32 & OutMipFloor,int32 & OutMipCeil)
```

AST · строки 21–54

```
23 Если (InInputs.MipOverride.IsSet())
25   Объявляет — const int32 Mip = FMath::Max(0, InInputs.MipOverride.GetValue());
26   Записывает в OutMipFloor значение OutMipCeil = Mip
27   Возвращает true
30 Объявляет — const FVector2D RectSize = InInputs.VisibleSourceRect.GetSize();
31 Если (RectSize.X <= 0.0 || RectSize.Y <= 0.0 || InInputs.DisplayedSizePx.X <= 0.0 || InInputs.DisplayedSizePx.Y <= 0.0)
34   Возвращает false
37 Объявляет — const double RatioX = RectSize.X / InInputs.DisplayedSizePx.X;
38 Объявляет — const double RatioY = RectSize.Y / InInputs.DisplayedSizePx.Y;
39 Объявляет — const double Ratio = FMath::Min(RatioX, RatioY);
43 Если (Ratio <= 1.0 + UE_DOUBLE_KINDA_SMALL_NUMBER)
45   Записывает в OutMipFloor значение OutMipCeil = 0
46   Возвращает true
50 Объявляет — const double LOD = FMath::Log2(Ratio);
51 Записывает в OutMipFloor значение FMath::Max(0, FMath::FloorToInt32(LOD))
52 Записывает в OutMipCeil значение FMath::Max(0, FMath::CeilToInt32 (LOD))
53 Возвращает true
```

<a id="sym-460303"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::Update

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.cpp, строка 57 · function

```
void UE::MediaViewer::Private::FViewerTileVisibilityProvider::Update(const FUpdateInputs & InInputs)
```

AST · строки 57–77

```
59 Объявляет — bool bChanged = false;
61 Объявляет — FScopeLock Lock(&Mutex);
62 Объявляет — const bool bSame = Inputs.VisibleSourceRect == InInputs.VisibleSourceRect && Inputs.DisplayedSizePx == InInputs.DisplayedSizePx && Inputs.MipOverride == InInputs.MipOverride;
66 Если (!bSame)
68   Записывает в Inputs значение InInputs
69   Записывает в bChanged значение true
73 Если (bChanged)
75   Вызывает BroadcastOnInputsChanged()
```

<a id="sym-460304"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::GetDisplayedMipFloor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.cpp, строка 79 · function

```
int32 UE::MediaViewer::Private::FViewerTileVisibilityProvider::GetDisplayedMipFloor() const
```

AST · строки 79–94

```
81 Объявляет — FUpdateInputs Snapshot;
83 Объявляет — FScopeLock Lock(&Mutex);
84 Записывает в Snapshot значение Inputs
87 Объявляет — int32 MipFloor = 0;
88 Объявляет — int32 MipCeil = 0;
89 Если (!ComputeMipPair(Snapshot, MipFloor, MipCeil))
91   Возвращает INDEX_NONE
93 Возвращает MipFloor
```

<a id="sym-460305"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::GatherVisibleTiles

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.cpp, строка 96 · function

```
void UE::MediaViewer::Private::FViewerTileVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 96–183

```
99 Если (InSequenceInfo.NumMipLevels <= 0 || InSequenceInfo.Dim.X <= 0 || InSequenceInfo.Dim.Y <= 0)
101   Завершает вызов без значения
107 Объявляет — const FIntPoint TileSize = (InSequenceInfo.TilingDescription.TileSize.X > 0 && InSequenceInfo.TilingDescription.TileSize.Y > 0) ? InSequenceInfo.TilingDescription.TileSize : FIntPoint(FMath::Max(1, InSequenceInfo.Dim.X), FMath::Max(1, InSequenceInfo.Dim.Y));
111 Объявляет — FUpdateInputs Snapshot;
113 Объявляет — FScopeLock Lock(&Mutex);
114 Записывает в Snapshot значение Inputs
119 Объявляет — const FVector2D RectSize = Snapshot.VisibleSourceRect.GetSize();
120 Если (RectSize.X <= 0.0 || RectSize.Y <= 0.0 || Snapshot.DisplayedSizePx.X <= 0.0 || Snapshot.DisplayedSizePx.Y <= 0.0)
123   Завершает вызов без значения
126 Объявляет — const int32 MaxMip = InSequenceInfo.NumMipLevels - 1;
132 Объявляет — int32 MipFloor = 0;
133 Объявляет — int32 MipCeil = 0;
134 Если (!ComputeMipPair(Snapshot, MipFloor, MipCeil))
136   Завершает вызов без значения
138 Записывает в MipFloor значение FMath::Clamp(MipFloor, 0, MaxMip)
139 Записывает в MipCeil значение FMath::Clamp(MipCeil, 0, MaxMip)
142 Объявляет — const FVector2D SourceDimD(InSequenceInfo.Dim);
143 Объявляет — const FVector2D UvMin( FMath::Clamp(Snapshot.VisibleSourceRect.Min.X / SourceDimD.X, 0.0, 1.0), FMath::Clamp(Snapshot.VisibleSourceRect.Min.Y / SourceDimD.Y, 0.0, 1.0));
146 Объявляет — const FVector2D UvMax( FMath::Clamp(Snapshot.VisibleSourceRect.Max.X / SourceDimD.X, 0.0, 1.0), FMath::Clamp(Snapshot.VisibleSourceRect.Max.Y / SourceDimD.Y, 0.0, 1.0));
150 Если (UvMin.X >= UvMax.X || UvMin.Y >= UvMax.Y)
152   Завершает вызов без значения
156 Цикл — for (int32 Mip = MipFloor; Mip <= MipCeil; ++Mip)
158   Объявляет — const int32 MipDiv = 1 << Mip;
159   Объявляет — const FIntPoint NumTilesAtMip( FMath::Max(1, FMath::CeilToInt32(double(InSequenceInfo.Dim.X) / MipDiv / TileSize.X)), FMath::Max(1, FMath::CeilToInt32(double(InSequenceInfo.Dim.Y) / MipDiv / TileSize.Y)));
163   Объявляет — const int32 TileMinX = FMath::Clamp(FMath::FloorToInt32(UvMin.X * NumTilesAtMip.X), 0, NumTilesAtMip.X - 1);
164   Объявляет — const int32 TileMinY = FMath::Clamp(FMath::FloorToInt32(UvMin.Y * NumTilesAtMip.Y), 0, NumTilesAtMip.Y - 1);
165   Объявляет — const int32 TileMaxX = FMath::Clamp(FMath::CeilToInt32 (UvMax.X * NumTilesAtMip.X) - 1, 0, NumTilesAtMip.X - 1);
166   Объявляет — const int32 TileMaxY = FMath::Clamp(FMath::CeilToInt32 (UvMax.Y * NumTilesAtMip.Y) - 1, 0, NumTilesAtMip.Y - 1);
168   Объявляет — FMediaTileSelection* Selection = OutRequest.VisibleTiles.Find(Mip);
169   Если (Selection == nullptr)
171     Записывает в Selection значение &OutRequest.VisibleTiles.Add(Mip, FMediaTileSelection::CreateForTargetMipLevel( InSequenceInfo.Dim, TileSize, Mip, /*bDefaultVisibility*/ false))
175   Цикл — for (int32 TileY = TileMinY; TileY <= TileMaxY; ++TileY)
177     Цикл — for (int32 TileX = TileMinX; TileX <= TileMaxX; ++TileX)
179       Вызывает Selection->SetVisible(TileX, TileY)
```

<a id="sym-460306"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::Update

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.h, строка 32 · prototype

```
void UE::MediaViewer::Private::FViewerTileVisibilityProvider::Update(const FUpdateInputs & InInputs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460303)

Комментарий исходника

```
Replace the current viewport state used by the next GatherVisibleTiles call. thread safe.
```

<a id="sym-460307"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::GetDisplayedMipFloor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.h, строка 43 · prototype

```
int32 UE::MediaViewer::Private::FViewerTileVisibilityProvider::GetDisplayedMipFloor() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460304)

Комментарий исходника

```
Returns the highest-resolution mip currently visible (floor of the LOD-derived mip,
matching what GatherVisibleTiles loads). Returns INDEX_NONE before the first Update
call or when the inputs are degenerate. MipOverride, when set, is returned directly.

Used by the color picker to sample from the same mip the viewer is displaying -
visibility-provider-driven sources only refresh visible mips, so reading mip 0
would return stale or never-uploaded data.
```

<a id="sym-460308"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::GatherVisibleTiles

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.h, строка 46 · prototype

```
void UE::MediaViewer::Private::FViewerTileVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460305)

Комментарий исходника

```
~ Begin IMediaTileVisibilityProvider
```

<a id="sym-460309"></a>

## UE::MediaViewer::Private::FViewerTileVisibilityProvider::IsAlive

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Providers/ViewerTileVisibilityProvider.h, строка 48 · function

```
bool UE::MediaViewer::Private::FViewerTileVisibilityProvider::IsAlive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-460310"></a>

## UE::MediaViewer::Private::Tests::WriteTouchFile

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 20 · function

```
void UE::MediaViewer::Private::Tests::WriteTouchFile(const FString & InPath)
```

AST · строки 20–23

```
22 Вызывает FFileHelper::SaveStringToFile(FString(), *InPath)
```

<a id="sym-460311"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 33 · function

```
TEST_METHOD(Simple_TrailingZeroPaddedNumber_ReturnsStemAndNumber)
```

AST · строки 33–45

```
35 Объявляет — using namespace UE::MediaViewer::Private;
37 Объявляет — int32 FrameNumber = -9999;
38 Объявляет — FString Stem = TEXT("UNTOUCHED");
40 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_0042.png"), TEXT("png"), FrameNumber, Stem);
42 Вызывает ASSERT_THAT(IsTrue(bResult))
43 Вызывает ASSERT_THAT(AreEqual(42, FrameNumber))
44 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("frame_")), Stem))
```

<a id="sym-460312"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 47 · function

```
TEST_METHOD(DotSeparated_ExrSequence_ReturnsStemAndNumber)
```

AST · строки 47–59

```
49 Объявляет — using namespace UE::MediaViewer::Private;
51 Объявляет — int32 FrameNumber = -9999;
52 Объявляет — FString Stem = TEXT("UNTOUCHED");
54 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("render.0042.exr"), TEXT("exr"), FrameNumber, Stem);
56 Вызывает ASSERT_THAT(IsTrue(bResult))
57 Вызывает ASSERT_THAT(AreEqual(42, FrameNumber))
58 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("render.")), Stem))
```

<a id="sym-460313"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 61 · function

```
TEST_METHOD(NoLeadingZeros_SingleDigit_AcceptsAndReturnsStem)
```

AST · строки 61–73

```
63 Объявляет — using namespace UE::MediaViewer::Private;
65 Объявляет — int32 FrameNumber = -9999;
66 Объявляет — FString Stem = TEXT("UNTOUCHED");
68 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_1.png"), TEXT("png"), FrameNumber, Stem);
70 Вызывает ASSERT_THAT(IsTrue(bResult))
71 Вызывает ASSERT_THAT(AreEqual(1, FrameNumber))
72 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("frame_")), Stem))
```

<a id="sym-460314"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 75 · function

```
TEST_METHOD(NoStem_AllDigits_ReturnsEmptyStem)
```

AST · строки 75–87

```
77 Объявляет — using namespace UE::MediaViewer::Private;
79 Объявляет — int32 FrameNumber = -9999;
80 Объявляет — FString Stem = TEXT("UNTOUCHED");
82 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("00000042.exr"), TEXT("exr"), FrameNumber, Stem);
84 Вызывает ASSERT_THAT(IsTrue(bResult))
85 Вызывает ASSERT_THAT(AreEqual(42, FrameNumber))
86 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("")), Stem))
```

<a id="sym-460315"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 89 · function

```
TEST_METHOD(AllZeros_ReturnsZeroFrameAndEmptyStem)
```

AST · строки 89–101

```
91 Объявляет — using namespace UE::MediaViewer::Private;
93 Объявляет — int32 FrameNumber = -9999;
94 Объявляет — FString Stem = TEXT("UNTOUCHED");
96 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("00000000000.exr"), TEXT("exr"), FrameNumber, Stem);
98 Вызывает ASSERT_THAT(IsTrue(bResult))
99 Вызывает ASSERT_THAT(AreEqual(0, FrameNumber))
100 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("")), Stem))
```

<a id="sym-460316"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 103 · function

```
TEST_METHOD(NoDigits_ReturnsFalse_OutParamsUnchanged)
```

AST · строки 103–116

```
105 Объявляет — using namespace UE::MediaViewer::Private;
108 Объявляет — int32 FrameNumber = -9999;
109 Объявляет — FString Stem = TEXT("UNTOUCHED");
111 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame.exr"), TEXT("exr"), FrameNumber, Stem);
113 Вызывает ASSERT_THAT(IsFalse(bResult))
114 Вызывает ASSERT_THAT(AreEqual(-9999, FrameNumber))
115 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("UNTOUCHED")), Stem))
```

<a id="sym-460317"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 118 · function

```
TEST_METHOD(EmbeddedNumber_LastRunOnly_ReturnsTailNumber)
```

AST · строки 118–131

```
120 Объявляет — using namespace UE::MediaViewer::Private;
122 Объявляет — int32 FrameNumber = -9999;
123 Объявляет — FString Stem = TEXT("UNTOUCHED");
126 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("shot_42_take_3.exr"), TEXT("exr"), FrameNumber, Stem);
128 Вызывает ASSERT_THAT(IsTrue(bResult))
129 Вызывает ASSERT_THAT(AreEqual(3, FrameNumber))
130 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("shot_42_take_")), Stem))
```

<a id="sym-460318"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 134 · function

```
TEST_METHOD(OverflowEleven9s_ReturnsFalse_OutParamsUnchanged)
```

AST · строки 134–146

```
136 Объявляет — using namespace UE::MediaViewer::Private;
138 Объявляет — int32 FrameNumber = -9999;
139 Объявляет — FString Stem = TEXT("UNTOUCHED");
141 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_99999999999.png"), TEXT("png"), FrameNumber, Stem);
143 Вызывает ASSERT_THAT(IsFalse(bResult))
144 Вызывает ASSERT_THAT(AreEqual(-9999, FrameNumber))
145 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("UNTOUCHED")), Stem))
```

<a id="sym-460319"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 150 · function

```
TEST_METHOD(OverflowWithLeadingZeros_StripLeadingZerosThenReject)
```

AST · строки 150–162

```
152 Объявляет — using namespace UE::MediaViewer::Private;
154 Объявляет — int32 FrameNumber = -9999;
155 Объявляет — FString Stem = TEXT("UNTOUCHED");
157 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_0000099999999999.png"), TEXT("png"), FrameNumber, Stem);
159 Вызывает ASSERT_THAT(IsFalse(bResult))
160 Вызывает ASSERT_THAT(AreEqual(-9999, FrameNumber))
161 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("UNTOUCHED")), Stem))
```

<a id="sym-460320"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 164 · function

```
TEST_METHOD(MaxInt32_ExactBoundary_Accepted)
```

AST · строки 164–176

```
166 Объявляет — using namespace UE::MediaViewer::Private;
168 Объявляет — int32 FrameNumber = -9999;
169 Объявляет — FString Stem = TEXT("UNTOUCHED");
171 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_2147483647.png"), TEXT("png"), FrameNumber, Stem);
173 Вызывает ASSERT_THAT(IsTrue(bResult))
174 Вызывает ASSERT_THAT(AreEqual(MAX_int32, FrameNumber))
175 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("frame_")), Stem))
```

<a id="sym-460321"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 178 · function

```
TEST_METHOD(AboveMaxInt32_OneBeyondBoundary_ReturnsFalse)
```

AST · строки 178–191

```
180 Объявляет — using namespace UE::MediaViewer::Private;
182 Объявляет — int32 FrameNumber = -9999;
183 Объявляет — FString Stem = TEXT("UNTOUCHED");
186 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_2147483648.png"), TEXT("png"), FrameNumber, Stem);
188 Вызывает ASSERT_THAT(IsFalse(bResult))
189 Вызывает ASSERT_THAT(AreEqual(-9999, FrameNumber))
190 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("UNTOUCHED")), Stem))
```

<a id="sym-460322"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 195 · function

```
TEST_METHOD(LeadingZerosWithSmallNumber_AcceptsNormalValue)
```

AST · строки 195–207

```
197 Объявляет — using namespace UE::MediaViewer::Private;
199 Объявляет — int32 FrameNumber = -9999;
200 Объявляет — FString Stem = TEXT("UNTOUCHED");
202 Объявляет — const bool bResult = GetFrameNumberAndStem(TEXT("frame_00000042.png"), TEXT("png"), FrameNumber, Stem);
204 Вызывает ASSERT_THAT(IsTrue(bResult))
205 Вызывает ASSERT_THAT(AreEqual(42, FrameNumber))
206 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("frame_")), Stem))
```

<a id="sym-460323"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 216 · function

```
TEST_METHOD(Common24fps_ReturnsTwentyFour)
```

AST · строки 216–223

```
218 Объявляет — using namespace UE::MediaViewer::Private;
220 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(24.0f);
221 Вызывает ASSERT_THAT(AreEqual(24, Result.Numerator))
222 Вызывает ASSERT_THAT(AreEqual(1, Result.Denominator))
```

<a id="sym-460324"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 225 · function

```
TEST_METHOD(Common30fps_ReturnsThirty)
```

AST · строки 225–232

```
227 Объявляет — using namespace UE::MediaViewer::Private;
229 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(30.0f);
230 Вызывает ASSERT_THAT(AreEqual(30, Result.Numerator))
231 Вызывает ASSERT_THAT(AreEqual(1, Result.Denominator))
```

<a id="sym-460325"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 235 · function

```
TEST_METHOD(NTSC2398_ReturnsNTSC24)
```

AST · строки 235–242

```
237 Объявляет — using namespace UE::MediaViewer::Private;
239 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(23.976f);
240 Вызывает ASSERT_THAT(AreEqual(24000, Result.Numerator))
241 Вызывает ASSERT_THAT(AreEqual(1001, Result.Denominator))
```

<a id="sym-460326"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 245 · function

```
TEST_METHOD(NTSC2997_ReturnsNTSC30)
```

AST · строки 245–252

```
247 Объявляет — using namespace UE::MediaViewer::Private;
249 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(29.97f);
250 Вызывает ASSERT_THAT(AreEqual(30000, Result.Numerator))
251 Вызывает ASSERT_THAT(AreEqual(1001, Result.Denominator))
```

<a id="sym-460327"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 254 · function

```
TEST_METHOD(ZeroInput_FallsBackTo24fps)
```

AST · строки 254–261

```
256 Объявляет — using namespace UE::MediaViewer::Private;
258 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(0.0f);
259 Вызывает ASSERT_THAT(AreEqual(24, Result.Numerator))
260 Вызывает ASSERT_THAT(AreEqual(1, Result.Denominator))
```

<a id="sym-460328"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 263 · function

```
TEST_METHOD(NegativeInput_FallsBackTo24fps)
```

AST · строки 263–270

```
265 Объявляет — using namespace UE::MediaViewer::Private;
267 Объявляет — const FFrameRate Result = FindClosestCommonFrameRate(-1.0f);
268 Вызывает ASSERT_THAT(AreEqual(24, Result.Numerator))
269 Вызывает ASSERT_THAT(AreEqual(1, Result.Denominator))
```

<a id="sym-460329"></a>

## BEFORE_EACH

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 282 · function

```
BEFORE_EACH()
```

AST · строки 282–289

```
285 Записывает в TempDir значение FPaths::Combine(FPaths::AutomationTransientDir(), TEXT("SMediaViewerDropTargetTests"), FGuid::NewGuid().ToString())
288 Вызывает IFileManager::Get().MakeDirectory(*TempDir, /*Tree=*/true)
```

<a id="sym-460330"></a>

## AFTER_EACH

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 291 · function

```
AFTER_EACH()
```

AST · строки 291–294

```
293 Вызывает IFileManager::Get().DeleteDirectory(*TempDir, /*RequireExists=*/false, /*Tree=*/true)
```

<a id="sym-460331"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 296 · function

```
TEST_METHOD(ValidSequence_TwoFiles_DetectsSequenceAndReturnsFrameNumbers)
```

AST · строки 296–313

```
298 Объявляет — using namespace UE::MediaViewer::Private::Tests;
300 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0001.png")))
301 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0002.png")))
303 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("frame_0001.png"));
304 Объявляет — int32 DroppedFrame = -9999;
305 Объявляет — int32 FirstFrame = -9999;
307 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
310 Вызывает ASSERT_THAT(IsTrue(bResult))
311 Вызывает ASSERT_THAT(AreEqual(1, DroppedFrame))
312 Вызывает ASSERT_THAT(AreEqual(1, FirstFrame))
```

<a id="sym-460332"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 315 · function

```
TEST_METHOD(ValidSequence_DroppedMiddleFrame_ReturnsCorrectFirstFrame)
```

AST · строки 315–333

```
317 Объявляет — using namespace UE::MediaViewer::Private::Tests;
319 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("seq.0001.exr")))
320 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("seq.0002.exr")))
321 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("seq.0003.exr")))
323 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("seq.0002.exr"));
324 Объявляет — int32 DroppedFrame = -9999;
325 Объявляет — int32 FirstFrame = -9999;
327 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
330 Вызывает ASSERT_THAT(IsTrue(bResult))
331 Вызывает ASSERT_THAT(AreEqual(2, DroppedFrame))
332 Вызывает ASSERT_THAT(AreEqual(1, FirstFrame))
```

<a id="sym-460333"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 336 · function

```
TEST_METHOD(LoneFile_NoSiblings_ReturnsFalse)
```

AST · строки 336–350

```
338 Объявляет — using namespace UE::MediaViewer::Private::Tests;
340 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("IMG_2033.jpg")))
342 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("IMG_2033.jpg"));
343 Объявляет — int32 DroppedFrame = -9999;
344 Объявляет — int32 FirstFrame = -9999;
346 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
349 Вызывает ASSERT_THAT(IsFalse(bResult))
```

<a id="sym-460334"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 353 · function

```
TEST_METHOD(StraySibling_DifferentStem_ReturnsFalse)
```

AST · строки 353–369

```
355 Объявляет — using namespace UE::MediaViewer::Private::Tests;
357 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0001.png")))
358 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0002.png")))
359 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("final_0001.png")))
361 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("frame_0001.png"));
362 Объявляет — int32 DroppedFrame = -9999;
363 Объявляет — int32 FirstFrame = -9999;
365 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
368 Вызывает ASSERT_THAT(IsFalse(bResult))
```

<a id="sym-460335"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 372 · function

```
TEST_METHOD(StraySibling_NoFrameNumber_ReturnsFalse)
```

AST · строки 372–388

```
374 Объявляет — using namespace UE::MediaViewer::Private::Tests;
376 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0001.png")))
377 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("frame_0002.png")))
378 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("notes.png")))
380 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("frame_0001.png"));
381 Объявляет — int32 DroppedFrame = -9999;
382 Объявляет — int32 FirstFrame = -9999;
384 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
387 Вызывает ASSERT_THAT(IsFalse(bResult))
```

<a id="sym-460336"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/SMediaViewerDropTargetTests.cpp, строка 391 · function

```
TEST_METHOD(OutParams_NotMutatedOnFalse_SentinelsUnchanged)
```

AST · строки 391–408

```
393 Объявляет — using namespace UE::MediaViewer::Private::Tests;
396 Вызывает WriteTouchFile(FPaths::Combine(TempDir, TEXT("IMG_2033.jpg")))
398 Объявляет — const FString DroppedFile = FPaths::Combine(TempDir, TEXT("IMG_2033.jpg"));
399 Объявляет — int32 DroppedFrame = -9999;
400 Объявляет — int32 FirstFrame = -9999;
402 Объявляет — const bool bResult = UE::MediaViewer::Private::DetectImageSequence( DroppedFile, DroppedFrame, FirstFrame);
405 Вызывает ASSERT_THAT(IsFalse(bResult))
406 Вызывает ASSERT_THAT(AreEqual(-9999, DroppedFrame))
407 Вызывает ASSERT_THAT(AreEqual(-9999, FirstFrame))
```

<a id="sym-460337"></a>

## UE::MediaViewer::Private::Tests::MakeSequenceInfo

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 19 · function

```
FMediaSequenceInfo UE::MediaViewer::Private::Tests::MakeSequenceInfo()
```

AST · строки 19–29

```
21 Объявляет — FMediaSequenceInfo Info;
22 Записывает в Info.Name значение TEXT("TestSeq")
23 Записывает в Info.Dim значение FIntPoint(1024, 1024)
24 Записывает в Info.NumMipLevels значение 4
25 Записывает в Info.TilingDescription.TileSize значение FIntPoint(256, 256)
26 Записывает в Info.TilingDescription.TileNum значение FIntPoint(4, 4)
27 Записывает в Info.TilingDescription.TileBorderSize значение 0
28 Возвращает Info
```

<a id="sym-460338"></a>

## UE::MediaViewer::Private::Tests::MakeProvider

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 35 · function

```
TSharedPtr<FViewerTileVisibilityProvider,ESPMode::ThreadSafe> UE::MediaViewer::Private::Tests::MakeProvider(const FBox2D & InRect,const FVector2D & InDisplayedSizePx,TOptional<int32> InMipOverride=TOptional<int32> ())
```

AST · строки 35–50

```
40 Объявляет — TSharedPtr<FViewerTileVisibilityProvider, ESPMode::ThreadSafe> Provider = MakeShared<FViewerTileVisibilityProvider, ESPMode::ThreadSafe>();
43 Объявляет — FViewerTileVisibilityProvider::FUpdateInputs Inputs;
44 Записывает в Inputs.VisibleSourceRect значение InRect
45 Записывает в Inputs.DisplayedSizePx значение InDisplayedSizePx
46 Записывает в Inputs.MipOverride значение InMipOverride
47 Вызывает Provider->Update(Inputs)
49 Возвращает Provider
```

<a id="sym-460339"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 70 · function

```
TEST_METHOD(OneToOneZoom_OnlyMip0_AllSixteenTilesVisible)
```

AST · строки 70–89

```
72 Объявляет — using namespace UE::MediaViewer::Private::Tests;
74 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(1024.0, 1024.0));
78 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
79 Объявляет — FMediaTileVisibilityRequest OutRequest;
80 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
83 Вызывает ASSERT_THAT(AreEqual(1, OutRequest.VisibleTiles.Num()))
84 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(0)))
85 Вызывает ASSERT_THAT(IsFalse(OutRequest.VisibleTiles.Contains(1)))
87 Объявляет — const FMediaTileSelection& Sel = OutRequest.VisibleTiles[0];
88 Вызывает ASSERT_THAT(AreEqual(16, Sel.NumVisibleTiles()))
```

<a id="sym-460340"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 98 · function

```
TEST_METHOD(ZoomIn_OnlyMip0_SingleTile1x1Visible)
```

AST · строки 98–119

```
100 Объявляет — using namespace UE::MediaViewer::Private::Tests;
102 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(256.0, 256.0), FVector2D(512.0, 512.0)), FVector2D(1024.0, 1024.0));
106 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
107 Объявляет — FMediaTileVisibilityRequest OutRequest;
108 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
110 Вызывает ASSERT_THAT(AreEqual(1, OutRequest.VisibleTiles.Num()))
111 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(0)))
113 Объявляет — const FMediaTileSelection& Sel = OutRequest.VisibleTiles[0];
114 Вызывает ASSERT_THAT(AreEqual(1, Sel.NumVisibleTiles()))
115 Вызывает ASSERT_THAT(IsTrue(Sel.IsVisible(1, 1)))
117 Вызывает ASSERT_THAT(IsFalse(Sel.IsVisible(0, 0)))
118 Вызывает ASSERT_THAT(IsFalse(Sel.IsVisible(2, 2)))
```

<a id="sym-460341"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 127 · function

```
TEST_METHOD(ZoomOutExactIntegerLOD_OnlyMip2)
```

AST · строки 127–143

```
129 Объявляет — using namespace UE::MediaViewer::Private::Tests;
131 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(256.0, 256.0));
135 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
136 Объявляет — FMediaTileVisibilityRequest OutRequest;
137 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
139 Вызывает ASSERT_THAT(AreEqual(1, OutRequest.VisibleTiles.Num()))
140 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(2)))
141 Вызывает ASSERT_THAT(IsFalse(OutRequest.VisibleTiles.Contains(1)))
142 Вызывает ASSERT_THAT(IsFalse(OutRequest.VisibleTiles.Contains(3)))
```

<a id="sym-460342"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 151 · function

```
TEST_METHOD(ZoomOutNonIntegerLOD_MipPair1And2)
```

AST · строки 151–166

```
153 Объявляет — using namespace UE::MediaViewer::Private::Tests;
155 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(384.0, 384.0));
159 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
160 Объявляет — FMediaTileVisibilityRequest OutRequest;
161 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
163 Вызывает ASSERT_THAT(AreEqual(2, OutRequest.VisibleTiles.Num()))
164 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(1)))
165 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(2)))
```

<a id="sym-460343"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 173 · function

```
TEST_METHOD(MipOverride_PinsToSpecifiedMip)
```

AST · строки 173–190

```
175 Объявляет — using namespace UE::MediaViewer::Private::Tests;
178 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(1024.0, 1024.0), TOptional<int32>(3));
183 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
184 Объявляет — FMediaTileVisibilityRequest OutRequest;
185 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
187 Вызывает ASSERT_THAT(AreEqual(1, OutRequest.VisibleTiles.Num()))
188 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(3)))
189 Вызывает ASSERT_THAT(IsFalse(OutRequest.VisibleTiles.Contains(0)))
```

<a id="sym-460344"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 197 · function

```
TEST_METHOD(MipOverride_OutOfRangeClampedToMaxMip)
```

AST · строки 197–213

```
199 Объявляет — using namespace UE::MediaViewer::Private::Tests;
201 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(1024.0, 1024.0), TOptional<int32>(99));
206 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
207 Объявляет — FMediaTileVisibilityRequest OutRequest;
208 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
211 Вызывает ASSERT_THAT(AreEqual(1, OutRequest.VisibleTiles.Num()))
212 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(3)))
```

<a id="sym-460345"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 223 · function

```
TEST_METHOD(ClampedUV_RectBeyondSourceEdges_AllTilesVisible)
```

AST · строки 223–238

```
225 Объявляет — using namespace UE::MediaViewer::Private::Tests;
227 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(-128.0, -128.0), FVector2D(2048.0, 2048.0)), FVector2D(2176.0, 2176.0));
231 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
232 Объявляет — FMediaTileVisibilityRequest OutRequest;
233 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
235 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(0)))
236 Объявляет — const FMediaTileSelection& Sel = OutRequest.VisibleTiles[0];
237 Вызывает ASSERT_THAT(AreEqual(16, Sel.NumVisibleTiles()))
```

<a id="sym-460346"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 245 · function

```
TEST_METHOD(CollapsedRect_ZeroSize_ProducesNoOutput)
```

AST · строки 245–258

```
247 Объявляет — using namespace UE::MediaViewer::Private::Tests;
249 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(512.0, 512.0), FVector2D(512.0, 512.0)), FVector2D(1024.0, 1024.0));
253 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
254 Объявляет — FMediaTileVisibilityRequest OutRequest;
255 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
257 Вызывает ASSERT_THAT(AreEqual(0, OutRequest.VisibleTiles.Num()))
```

<a id="sym-460347"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 266 · function

```
TEST_METHOD(NeverUpdated_ProducesNoOutput)
```

AST · строки 266–276

```
269 Объявляет — FProviderPtr Provider = MakeShared<FProvider, ESPMode::ThreadSafe>();
271 Объявляет — const FMediaSequenceInfo SeqInfo = UE::MediaViewer::Private::Tests::MakeSequenceInfo();
272 Объявляет — FMediaTileVisibilityRequest OutRequest;
273 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
275 Вызывает ASSERT_THAT(AreEqual(0, OutRequest.VisibleTiles.Num()))
```

<a id="sym-460348"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 282 · function

```
TEST_METHOD(ZeroDisplayedSize_ProducesNoOutput)
```

AST · строки 282–295

```
284 Объявляет — using namespace UE::MediaViewer::Private::Tests;
286 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(0.0, 0.0));
290 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
291 Объявляет — FMediaTileVisibilityRequest OutRequest;
292 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
294 Вызывает ASSERT_THAT(AreEqual(0, OutRequest.VisibleTiles.Num()))
```

<a id="sym-460349"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 309 · function

```
TEST_METHOD(OutRequest_ForeignMipEntryPreservedAfterGather)
```

AST · строки 309–329

```
311 Объявляет — using namespace UE::MediaViewer::Private::Tests;
313 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
317 Объявляет — FMediaTileVisibilityRequest OutRequest;
318 Вызывает OutRequest.VisibleTiles.Add(5, FMediaTileSelection(2, 2, false))
320 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(1024.0, 1024.0)), FVector2D(1024.0, 1024.0));
323 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
326 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(0)))
328 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(5)))
```

<a id="sym-460350"></a>

## TEST_METHOD

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Tests/ViewerTileVisibilityProviderTests.cpp, строка 331 · function

```
TEST_METHOD(OutRequest_ExistingMip0EntryIsReusedWithOrSemantics)
```

AST · строки 331–358

```
333 Объявляет — using namespace UE::MediaViewer::Private::Tests;
335 Объявляет — const FMediaSequenceInfo SeqInfo = MakeSequenceInfo();
338 Объявляет — FMediaTileVisibilityRequest OutRequest;
339 Объявляет — FMediaTileSelection PreSeed = FMediaTileSelection::CreateForTargetMipLevel( SeqInfo.Dim, SeqInfo.TilingDescription.TileSize, 0, false);
341 Вызывает PreSeed.SetVisible(3, 3)
342 Вызывает OutRequest.VisibleTiles.Add(0, MoveTemp(PreSeed))
345 Объявляет — FProviderPtr Provider = MakeProvider( FBox2D(FVector2D(0.0, 0.0), FVector2D(256.0, 256.0)), FVector2D(1024.0, 1024.0));
348 Вызывает Provider->GatherVisibleTiles(SeqInfo, OutRequest)
350 Вызывает ASSERT_THAT(IsTrue(OutRequest.VisibleTiles.Contains(0)))
351 Объявляет — const FMediaTileSelection& Sel = OutRequest.VisibleTiles[0];
355 Вызывает ASSERT_THAT(IsTrue(Sel.IsVisible(3, 3)))
357 Вызывает ASSERT_THAT(IsTrue(Sel.IsVisible(0, 0)))
```

<a id="sym-460351"></a>

## UE::MediaViewer::FMediaImageStatusBarExtender::AddExtension

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaImageStatusBarExtender.cpp, строка 8 · function

```
void UE::MediaViewer::FMediaImageStatusBarExtender::AddExtension(FName InExtensionHook,EExtensionHook::Position InHookPosition,const TSharedPtr<FUICommandList> & InCommands,const FMediaImageStatusBarExtension::FDelegate & InDelegate)
```

AST · строки 8–16

```
11 Объявляет — FMediaImageStatusBarExtension& Extension = Extensions.AddDefaulted_GetRef();
12 Записывает в Extension.Hook значение InExtensionHook
13 Записывает в Extension.HookPosition значение InHookPosition
14 Записывает в Extension.CommandList значение InCommands
15 Записывает в Extension.Delegate значение InDelegate
```

<a id="sym-460352"></a>

## UE::MediaViewer::FMediaImageStatusBarExtender::Apply

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaImageStatusBarExtender.cpp, строка 18 · function

```
void UE::MediaViewer::FMediaImageStatusBarExtender::Apply(FName InExtensionHook,EExtensionHook::Position InHookPosition,const TSharedRef<SHorizontalBox> & InHorizontalBox) const
```

AST · строки 18–28

```
21 Перебор — for (const FMediaImageStatusBarExtension& Extension : Extensions)
23   Если (Extension.Hook == InExtensionHook && Extension.HookPosition == InHookPosition)
25     Вызывает Extension.Delegate.ExecuteIfBound(InHorizontalBox)
```

<a id="sym-460353"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 31 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & InCollector,TArray<UE::MediaViewer::IMediaViewerLibrary::FGroupItem> & ItemsWithGeneratedWidgets,TSet<UE::MediaViewer::IMediaViewerLibrary::FGroupItem> & SelectedItems,TMap<const U *,UE::MediaViewer::IMediaViewerLibrary::FGroupItem> & WidgetToItemMap)
```

AST · строки 31–36

```
35 Пустое тело функции.
```

<a id="sym-460354"></a>

## TListTypeTraits::IsPtrValid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 38 · function

```
bool TListTypeTraits::IsPtrValid(const UE::MediaViewer::IMediaViewerLibrary::FGroupItem & InValue)
```

Возвращает результат InValue.GroupId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает InValue.GroupId.IsValid()
```

<a id="sym-460355"></a>

## TListTypeTraits::ResetPtr

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 43 · function

```
void TListTypeTraits::ResetPtr(UE::MediaViewer::IMediaViewerLibrary::FGroupItem & InValue)
```

AST · строки 43–47

```
45 Записывает в InValue.GroupId значение FGuid()
46 Записывает в InValue.ItemId значение FGuid()
```

<a id="sym-460356"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 49 · function

```
UE::MediaViewer::IMediaViewerLibrary::FGroupItem TListTypeTraits::MakeNullPtr()
```

AST · строки 49–52

```
51 Возвращает UE::MediaViewer::IMediaViewerLibrary::FGroupItem(FGuid(), FGuid())
```

<a id="sym-460357"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 54 · function

```
UE::MediaViewer::IMediaViewerLibrary::FGroupItem TListTypeTraits::NullableItemTypeConvertToItemType(const UE::MediaViewer::IMediaViewerLibrary::FGroupItem & InValue)
```

AST · строки 54–57

```
56 Возвращает InValue
```

<a id="sym-460358"></a>

## TListTypeTraits::DebugDump

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryGroupItem.h, строка 59 · function

```
FString TListTypeTraits::DebugDump(UE::MediaViewer::IMediaViewerLibrary::FGroupItem InValue)
```

AST · строки 59–62

```
61 Возвращает InValue.GroupId.ToString() + TEXT(": ") + InValue.ItemId.ToString()
```

<a id="sym-460359"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::FMediaViewerLibraryItemAssetDragDropOperation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.cpp, строка 23 · function

```
UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::FMediaViewerLibraryItemAssetDragDropOperation(const TSharedRef<IMediaViewerLibrary> & InLibrary,const IMediaViewerLibrary::FGroupItem & InGroupItem)
```

AST · строки 23–40

```
25 Инициализирует — : GroupItem(InGroupItem) , Decorator(SNew(SBorder))
28 Если (TSharedPtr<FMediaViewerLibraryItem> Item = InLibrary->GetItem(InGroupItem.ItemId))
30   Если (TOptional<FAssetData> ItemAssetData = Item->AsAsset())
33     Вызывает Init({ItemAssetData.GetValue()}, {}, nullptr)
36   Вызывает CreateDecorator(Item)
39 Вызывает Construct()
```

<a id="sym-460360"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetGroupItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.cpp, строка 42 · function

```
const IMediaViewerLibrary::FGroupItem & UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetGroupItem() const
```

Границы Ctags · строки 42–45

```
44 Возвращает GroupItem
```

<a id="sym-460361"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetDefaultDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.cpp, строка 47 · function

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetDefaultDecorator() const
```

AST · строки 47–50

```
49 Возвращает Decorator
```

<a id="sym-460362"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.cpp, строка 52 · function

```
FCursorReply UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-460363"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::CreateDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.cpp, строка 57 · function

```
void UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::CreateDecorator(const TSharedPtr<FMediaViewerLibraryItem> & InItem)
```

AST · строки 57–105

```
59 Если (!InItem.IsValid())
61   Завершает вызов без значения
64 Записывает в ThumbnailBrush значение InItem->CreateThumbnail()
66 Вызывает Decorator->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.f, 5.f, 5.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ThumbnailBrush.IsValid() ? ThumbnailBrush.Get() : nullptr) .DesiredSizeOverride(FVector2D(24.f)) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(3.f, 5.f, 5.f, 5.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->Name) .ToolTipText(InItem->ToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->GetItemTypeDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] )
```

<a id="sym-460364"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 28 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FMediaViewerLibraryItemAssetDragDropOperation,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-460365"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::~FMediaViewerLibraryItemAssetDragDropOperation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 33 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::~FMediaViewerLibraryItemAssetDragDropOperation()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460366"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetGroupItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 35 · prototype

```
const IMediaViewerLibrary::FGroupItem & UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetGroupItem() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460360)

<a id="sym-460367"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetDefaultDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 38 · prototype

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460361)

Комментарий исходника

```
~ Begin FDragDropOp
```

<a id="sym-460368"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 39 · prototype

```
FCursorReply UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0461.md#sym-460362)

<a id="sym-460369"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::CreateDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemAssetDragDropOperation.h, строка 47 · prototype

```
void UE::MediaViewer::Private::FMediaViewerLibraryItemAssetDragDropOperation::CreateDecorator(const TSharedPtr<FMediaViewerLibraryItem> & InItem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460363)

<a id="sym-460370"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::FMediaViewerLibraryItemDragDropOperation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.cpp, строка 23 · function

```
UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::FMediaViewerLibraryItemDragDropOperation(const TSharedRef<IMediaViewerLibrary> & InLibrary,const IMediaViewerLibrary::FGroupItem & InGroupItem)
```

AST · строки 23–30

```
25 Инициализирует — : GroupItem(InGroupItem) , Decorator(SNew(SBorder))
28 Вызывает CreateDecorator(InLibrary->GetItem(InGroupItem.ItemId))
29 Вызывает Construct()
```

<a id="sym-460371"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetGroupItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.cpp, строка 32 · function

```
const IMediaViewerLibrary::FGroupItem & UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetGroupItem() const
```

Границы Ctags · строки 32–35

```
34 Возвращает GroupItem
```

<a id="sym-460372"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetDefaultDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.cpp, строка 37 · function

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetDefaultDecorator() const
```

AST · строки 37–40

```
39 Возвращает Decorator
```

<a id="sym-460373"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.cpp, строка 42 · function

```
FCursorReply UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-460374"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::CreateDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.cpp, строка 47 · function

```
void UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::CreateDecorator(const TSharedPtr<FMediaViewerLibraryItem> & InItem)
```

AST · строки 47–95

```
49 Если (!InItem.IsValid())
51   Завершает вызов без значения
54 Записывает в ThumbnailBrush значение InItem->CreateThumbnail()
56 Вызывает Decorator->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.f, 5.f, 5.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ThumbnailBrush.IsValid() ? ThumbnailBrush.Get() : nullptr) .DesiredSizeOverride(FVector2D(24.f)) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(3.f, 5.f, 5.f, 5.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->Name) .ToolTipText(InItem->ToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->GetItemTypeDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] )
```

<a id="sym-460375"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 28 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FMediaViewerLibraryItemDragDropOperation,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-460376"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::~FMediaViewerLibraryItemDragDropOperation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 33 · prototype

```
UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::~FMediaViewerLibraryItemDragDropOperation()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460377"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetGroupItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 35 · prototype

```
const IMediaViewerLibrary::FGroupItem & UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetGroupItem() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460371)

<a id="sym-460378"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetDefaultDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 38 · prototype

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460372)

Комментарий исходника

```
~ Begin FDragDropOp
```

<a id="sym-460379"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 39 · prototype

```
FCursorReply UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0461.md#sym-460373)

<a id="sym-460380"></a>

## UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::CreateDecorator

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/MediaViewerLibraryItemDragDropOperation.h, строка 47 · prototype

```
void UE::MediaViewer::Private::FMediaViewerLibraryItemDragDropOperation::CreateDecorator(const TSharedPtr<FMediaViewerLibraryItem> & InItem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460374)

<a id="sym-460381"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::SMediaImageViewerDetails

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 17 · function

```
UE::MediaViewer::Private::SMediaImageViewerDetails::SMediaImageViewerDetails()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-460382"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 21 · function

```
void UE::MediaViewer::Private::SMediaImageViewerDetails::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-460383"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 25 · function

```
void UE::MediaViewer::Private::SMediaImageViewerDetails::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 25–72

```
28 Записывает в Position значение InPosition
29 Записывает в Delegates значение InDelegates
31 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
33 Если (!ImageViewer.IsValid())
35   Завершает вызов без значения
38 Объявляет — TSharedRef<SScrollBox> Container = SNew(SScrollBox) .Orientation(Orient_Vertical);
41 Если (TSharedPtr<SWidget> CustomSettingsWidget = CreateCustomSettings())
43   Операция — Container->AddSlot() .AutoSize() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CustomSettingsWidget.ToSharedRef() ]
52 Операция — Container->AddSlot() .AutoSize() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreatePaintSettings() ]
60 Операция — Container->AddSlot() .AutoSize() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreatePanelSettings() ]
68 Операция — ChildSlot [ Container ]
```

<a id="sym-460384"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePanelSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 74 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePanelSettings()
```

AST · строки 74–90

```
76 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
78 Если (!ImageViewer.IsValid())
80   Возвращает SNullWidget::NullWidget
83 Записывает в PanelDetailsView значение FMediaViewerUtils::CreateStructDetailsView( MakeShared<FStructOnScope>(FMediaImageViewerPanelSettings::StaticStruct(), reinterpret_cast<uint8*>(&ImageViewer->GetPanelSettings())), LOCTEXT("PanelSettings", "Panel"), ImageViewer.Get() )
89 Возвращает PanelDetailsView->GetWidget().ToSharedRef()
```

<a id="sym-460385"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePaintSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 92 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePaintSettings()
```

AST · строки 92–108

```
94 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
96 Если (!ImageViewer.IsValid())
98   Возвращает SNullWidget::NullWidget
101 Записывает в PaintDetailsView значение FMediaViewerUtils::CreateStructDetailsView( MakeShared<FStructOnScope>(FMediaImagePaintSettings::StaticStruct(), reinterpret_cast<uint8*>(&ImageViewer->GetPaintSettings())), LOCTEXT("PaintSettings", "Media (Base)"), ImageViewer.Get() )
107 Возвращает PaintDetailsView->GetWidget().ToSharedRef()
```

<a id="sym-460386"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreateCustomSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.cpp, строка 110 · function

```
TSharedPtr<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreateCustomSettings()
```

AST · строки 110–133

```
112 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
114 Если (!ImageViewer.IsValid())
116   Возвращает nullptr
119 Объявляет — TSharedPtr<FStructOnScope> CustomStruct = ImageViewer->GetCustomSettingsOnScope();
121 Если (!CustomStruct.IsValid())
123   Возвращает nullptr
126 Записывает в CustomDetailsView значение FMediaViewerUtils::CreateStructDetailsView( CustomStruct.ToSharedRef(), LOCTEXT("CustomSettings", "Media (Custom)"), ImageViewer.Get() )
132 Возвращает CustomDetailsView->GetWidget().ToSharedRef()
```

<a id="sym-460387"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 22 · function

```
UE::MediaViewer::Private::SMediaImageViewerDetails::SLATE_DECLARE_WIDGET(SMediaImageViewerDetails,SCompoundWidget)
```

Границы Ctags · строки 22–25

```
25 Пустое тело функции.
```

<a id="sym-460388"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::SMediaImageViewerDetails

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 29 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerDetails::SMediaImageViewerDetails()
```

[Разбор связанной реализации](symbols-0461.md#sym-460381)

<a id="sym-460389"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::~SMediaImageViewerDetails

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 30 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerDetails::~SMediaImageViewerDetails()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460390"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 32 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerDetails::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460383)

<a id="sym-460391"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePanelSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePanelSettings()
```

[Разбор связанной реализации](symbols-0461.md#sym-460384)

<a id="sym-460392"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePaintSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreatePaintSettings()
```

[Разбор связанной реализации](symbols-0461.md#sym-460385)

<a id="sym-460393"></a>

## UE::MediaViewer::Private::SMediaImageViewerDetails::CreateCustomSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerDetails.h, строка 46 · prototype

```
TSharedPtr<SWidget> UE::MediaViewer::Private::SMediaImageViewerDetails::CreateCustomSettings()
```

[Разбор связанной реализации](symbols-0461.md#sym-460386)

<a id="sym-460394"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SMediaImageViewerOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 35 · function

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::SMediaImageViewerOverlay()
```

AST · строки 35–42

```
36 Инициализирует — : CommandList(MakeShared<FUICommandList>()) , bComparisonView(false) , DragButtonName(NAME_None) , DragType(EDragType::None) , bOverlayEnabled(true)
41 Пустое тело функции.
```

<a id="sym-460395"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 44 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-460396"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 48 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 48–64

```
51 Записывает в Position значение InPosition
52 Записывает в Delegates значение InDelegates
53 Записывает в bComparisonView значение InArgs._bComparisonView
54 Записывает в bScaleToFit значение InArgs._bScaleToFit
56 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
58 Если (!ImageViewer.IsValid())
60   Завершает вызов без значения
63 Записывает в CachedItem значение ImageViewer->CreateLibraryItem()
```

<a id="sym-460397"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::PostConstruct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 66 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::PostConstruct()
```

AST · строки 66–98

```
68 Если (!Delegates.IsValid())
70   Завершает вызов без значения
73 Вызывает BindCommands()
75 Операция — ChildSlot [ SNew(SScissorRectBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateStatusBar(Delegates.ToSharedRef()) ] + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateOverlay(bComparisonView) ] ] ]
```

<a id="sym-460398"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 100 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewer() const
```

Возвращает результат Delegates->GetImageViewer.Execute с аргументами Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Delegates->GetImageViewer.Execute(Position)
```

<a id="sym-460399"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetCommandList

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 105 · function

```
const TSharedRef<FUICommandList> & UE::MediaViewer::Private::SMediaImageViewerOverlay::GetCommandList() const
```

Границы Ctags · строки 105–108

```
107 Возвращает CommandList
```

<a id="sym-460400"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 110 · function

```
FIntPoint UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates() const
```

AST · строки 110–118

```
112 Объявляет — const FVector2D CursorLocation = GetImageViewerPixelCoordinates_Exact();
114 Возвращает FIntPoint( FMath::RoundToInt(CursorLocation.X), FMath::RoundToInt(CursorLocation.Y) )
```

<a id="sym-460401"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates_Exact

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 120 · function

```
FVector2D UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates_Exact() const
```

AST · строки 120–141

```
122 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
124 Если (!ImageViewer.IsValid())
126   Возвращает FVector2D(-1, -1)
129 Объявляет — const FVector2D ViewerPosition = Delegates->GetViewerPosition.Execute();
130 Объявляет — const FVector2D ViewerSize = Delegates->GetViewerSize.Execute();
131 Объявляет — const FVector2D TopLeft = ImageViewer->GetPaintOffset(ViewerSize, Delegates->GetViewerPosition.Execute());
133 Объявляет — FVector2D CursorLocation = Delegates->GetCursorLocation.Execute() - ViewerPosition;
134 Обновляет CursorLocation.X операцией -= с TopLeft.X
135 Обновляет CursorLocation.Y операцией -= с TopLeft.Y
136 Обновляет CursorLocation.X операцией += с ViewerPosition.X
137 Обновляет CursorLocation.Y операцией += с ViewerPosition.Y
138 Обновляет CursorLocation операцией /= с ImageViewer->GetPaintSettings().Scale
140 Возвращает CursorLocation
```

<a id="sym-460402"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsCursorOverImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 143 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::IsCursorOverImageViewer() const
```

AST · строки 143–167

```
145 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
147 Если (!ImageViewer.IsValid())
149   Возвращает false
152 Объявляет — const FIntPoint PixelCoordinates = GetImageViewerPixelCoordinates();
154 Если (PixelCoordinates.X < 0 || PixelCoordinates.Y < 0)
156   Возвращает false
159 Объявляет — const FIntPoint& ImageSize = ImageViewer->GetInfo().Size;
161 Если (PixelCoordinates.X >= ImageSize.X || PixelCoordinates.Y >= ImageSize.Y)
163   Возвращает false
166 Возвращает true
```

<a id="sym-460403"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 169 · function

```
FCursorReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnCursorQuery(const FGeometry & InMyGeometry,const FPointerEvent & InCursorEvent) const
```

AST · строки 169–182

```
171 Если (DragType != EDragType::None)
173   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
176 Если (IsCursorOverImageViewer())
178   Возвращает FCursorReply::Cursor(EMouseCursor::Crosshairs)
181 Возвращает SCompoundWidget::OnCursorQuery(InMyGeometry, InCursorEvent)
```

<a id="sym-460404"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnKeyDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 184 · function

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 184–192

```
186 Если (CommandList->ProcessCommandBindings(InKeyEvent))
188   Возвращает FReply::Handled()
191 Возвращает SCompoundWidget::OnKeyDown(InMyGeometry, InKeyEvent)
```

<a id="sym-460405"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 194 · function

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 194–232

```
196 Если (DragType == EDragType::None)
198   Объявляет — const FVector2D CursorLocation = Delegates->GetCursorLocation.Execute();
200   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && InMouseEvent.IsAltDown()))
203     Записывает в DragStartCursor значение CursorLocation
204     Записывает в DragStartOffset значение GetOffset()
205     Записывает в DragButtonName значение InMouseEvent.GetEffectingButton().GetFName()
206     Записывает в DragType значение EDragType::Offset
207     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
209   Иначе
209     Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton && InMouseEvent.IsAltDown())
211       Записывает в DragStartCursor значение CursorLocation
212       Записывает в LastDragScaleValue значение GetScale()
213       Записывает в DragButtonName значение InMouseEvent.GetEffectingButton().GetFName()
214       Записывает в DragType значение EDragType::Scale
215       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
218   Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
220     Объявляет — const FInputEventState EventState(nullptr, InMouseEvent.GetEffectingButton(), IE_Pressed);
222     Если (ImageViewer->OnTrackingStarted(EventState, FIntPoint(FMath::RoundToInt(CursorLocation.X), FMath::RoundToInt(CursorLocation.Y))))
224       Записывает в DragButtonName значение InMouseEvent.GetEffectingButton().GetFName()
225       Записывает в DragType значение EDragType::External
226       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
231 Возвращает SCompoundWidget::OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-460406"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 234 · function

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 234–258

```
236 Если (DragType == EDragType::None)
238   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
240     Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), CreateMenu(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu )
248     Возвращает FReply::Handled()
251 Иначе
253   Вызывает OnDragButtonUp(InMouseEvent.GetEffectingButton().GetFName())
254   Возвращает SCompoundWidget::OnMouseButtonUp(InMyGeometry, InMouseEvent).ReleaseMouseCapture()
257 Возвращает SCompoundWidget::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-460407"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseWheel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 260 · function

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseWheel(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 260–278

```
262 Объявляет — const float ModifierScale = GetScaleModifier();
264 Объявляет — const float ScaleMultiplier = InMouseEvent.GetWheelDelta() > 0 ? ModifierScale : (1.f / ModifierScale);
268 Если (Delegates->AreTransformsLocked.Execute())
270   Вызывает Delegates->MultiplyScaleAroundCursorToAll.Execute(ScaleMultiplier)
272 Иначе
274   Вызывает MultiplyScaleAroundCursor(ScaleMultiplier)
277 Возвращает SCompoundWidget::OnMouseWheel(InMyGeometry, InMouseEvent)
```

<a id="sym-460408"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SupportsKeyboardFocus

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 280 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–283

```
282 Возвращает true
```

<a id="sym-460409"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 285 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 285–306

```
287 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
289 Если (bScaleToFit)
291   Объявляет — const FVector2D LocalSize = Delegates->GetViewerSize.Execute();
293   Если (FMath::IsNearlyZero(LocalSize.X) || FMath::IsNearlyZero(LocalSize.Y))
295     Завершает вызов без значения
298   Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
300   Если (ImageViewer.IsValid() && ImageViewer->GetInfo().Size.X > 2)
302     Вызывает ScaleToFit(/* Use transform lock */ false)
303     Записывает в bScaleToFit значение false
```

<a id="sym-460410"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateMouse

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 308 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateMouse(const TOptional<FVector2D> & InMousePosition)
```

AST · строки 308–340

```
310 Если (!DragButtonName.IsNone())
312   Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(DragButtonName))
314     Вызывает OnDragButtonUp(DragButtonName)
318 Выбор ветви — switch (DragType)
320   Ветка EDragType::Offset
321     Вызывает UpdateDragPosition()
322     Выходит из ближайшего цикла или switch — break;
324   Ветка EDragType::Scale
325     Вызывает UpdateDragScale()
326     Выходит из ближайшего цикла или switch — break;
328   Ветка EDragType::External
329     Вызывает UpdateDragExternal()
330     Выходит из ближайшего цикла или switch — break;
333 Если (InMousePosition.IsSet())
335   Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
337     Вызывает ImageViewer->OnMouseMove(InMousePosition.GetValue())
```

<a id="sym-460411"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnDragButtonUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 342 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::OnDragButtonUp(FName InKeyName)
```

AST · строки 342–370

```
344 Если (InKeyName != DragButtonName)
346   Завершает вызов без значения
349 Выбор ветви — switch (DragType)
351   Ветка EDragType::Offset
352     Вызывает UpdateDragPosition()
353     Выходит из ближайшего цикла или switch — break;
355   Ветка EDragType::Scale
356     Вызывает UpdateDragScale()
357     Выходит из ближайшего цикла или switch — break;
359   Ветка EDragType::External
360     Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
362       Объявляет — const FVector2D CursorLocation = Delegates->GetCursorLocation.Execute();
363       Вызывает ImageViewer->OnTrackingStopped(FIntPoint(FMath::RoundToInt(CursorLocation.X), FMath::RoundToInt(CursorLocation.Y)))
365     Выходит из ближайшего цикла или switch — break;
368 Записывает в DragType значение EDragType::None
369 Записывает в DragButtonName значение NAME_None
```

<a id="sym-460412"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragPosition

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 372 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragPosition()
```

AST · строки 372–386

```
374 Объявляет — const FVector2D CursorLocation = Delegates->GetCursorLocation.Execute();
376 Объявляет — FVector NewOffset = DragStartOffset;
377 Обновляет NewOffset.X операцией += с CursorLocation.X - DragStartCursor.X
378 Обновляет NewOffset.Y операцией += с CursorLocation.Y - DragStartCursor.Y
380 Объявляет — const FVector OffsetDiff = NewOffset - GetOffset();
382 Если (!OffsetDiff.IsNearlyZero())
384   Вызывает Try_AddOffset(OffsetDiff)
```

<a id="sym-460413"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 388 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragScale()
```

AST · строки 388–417

```
390 Объявляет — static const float DragMultiplier = 0.001f;
391 Объявляет — static const float NormalMultiplier = 1.f;
392 Объявляет — static const float FastMultiplier = 4.f;
393 Объявляет — static const float SlowMultiplier = 0.25f;
395 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
397 Объявляет — const float ModifierScale = ModifierKeys.IsLeftShiftDown() ? FastMultiplier : ((ModifierKeys.IsLeftControlDown() || ModifierKeys.IsLeftCommandDown()) ? SlowMultiplier : NormalMultiplier);
403 Объявляет — const FVector2D CursorLocation = Delegates->GetCursorLocation.Execute();
404 Объявляет — const float Difference = (CursorLocation - DragStartCursor).Y;
405 Объявляет — const float NewScale = LastDragScaleValue - Difference * ModifierScale * DragMultiplier;
407 Если (FMath::IsNearlyEqual(NewScale, GetScale()))
409   Завершает вызов без значения
413 Записывает в DragStartCursor значение CursorLocation
414 Записывает в LastDragScaleValue значение NewScale
416 Вызывает Try_SetScale(NewScale)
```

<a id="sym-460414"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragExternal

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 419 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragExternal()
```

AST · строки 419–426

```
421 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
423   Объявляет — const FVector2D CursorLocation = Delegates->GetCursorLocation.Execute();
424   Вызывает ImageViewer->OnMouseMove(CursorLocation)
```

<a id="sym-460415"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetDragDescriptionVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 428 · function

```
EVisibility UE::MediaViewer::Private::SMediaImageViewerOverlay::GetDragDescriptionVisibility() const
```

AST · строки 428–433

```
430 Возвращает FSlateApplication::Get().IsDragDropping() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-460416"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 435 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::BindCommands()
```

AST · строки 435–551

```
437 Если (Delegates.IsValid() && Delegates->GetCommandList.IsBound())
439   Если (TSharedPtr<FUICommandList> ParentCommandList = Delegates->GetCommandList.Execute())
441     Вызывает CommandList->Append(ParentCommandList.ToSharedRef())
445 Объявляет — const FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
447 Вызывает CommandList->MapAction(Commands.MoveLeft, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector(-10, 0, 0)))
448 Вызывает CommandList->MapAction(Commands.MoveRight, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector( 10, 0, 0)))
449 Вызывает CommandList->MapAction(Commands.MoveUp, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector( 0, -10, 0)))
450 Вызывает CommandList->MapAction(Commands.MoveDown, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector( 0, 10, 0)))
451 Вызывает CommandList->MapAction(Commands.MoveForward, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector( 0, 0, -10)))
452 Вызывает CommandList->MapAction(Commands.MoveBackward, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddOffset, FVector( 0, 0, 10)))
454 Вызывает CommandList->MapAction(Commands.RotateMinusPitch, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator(-10, 0, 0)))
455 Вызывает CommandList->MapAction(Commands.RotatePlusPitch, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator( 10, 0, 0)))
456 Вызывает CommandList->MapAction(Commands.RotateMinusYaw, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator( 0, -10, 0)))
457 Вызывает CommandList->MapAction(Commands.RotatePlusYaw, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator( 0, 10, 0)))
458 Вызывает CommandList->MapAction(Commands.RotateMinusRoll, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator( 0, 0, -10)))
459 Вызывает CommandList->MapAction(Commands.RotatePlusRoll, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_AddRotation, FRotator( 0, 0, 10)))
461 Вызывает CommandList->MapAction(Commands.ScaleUp, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ScaleUp))
462 Вызывает CommandList->MapAction(Commands.ScaleDown, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ScaleDown))
464 Вызывает CommandList->MapAction( Commands.ToggleAutoFiltering, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ToggleAutoFiltering), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::IsAutoFilteringEnabled) )
471 Вызывает CommandList->MapAction( Commands.TogglePixelGrid, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::TogglePixelGrid), FCanExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::CanTogglePixelGrid), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::IsPixelGridEnabled) )
478 Вызывает CommandList->MapAction( Commands.ToggleMipOverride, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ToggleMipOverride), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::GetMipOverrideState) )
485 Вызывает CommandList->MapAction(Commands.IncreaseMipLevel, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::IncreaseMipLevel))
486 Вызывает CommandList->MapAction(Commands.DecreaseMipLevel, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::DecreaseMipLevel))
488 Вызывает CommandList->MapAction( Commands.ScaleToFit, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ScaleToFit, /* Use transform lock */ true) )
493 Вызывает CommandList->MapAction(Commands.Scale12, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 0.125f))
494 Вызывает CommandList->MapAction(Commands.Scale25, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 0.25f))
495 Вызывает CommandList->MapAction(Commands.Scale50, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 0.5f))
496 Вызывает CommandList->MapAction(Commands.Scale100, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 1.0f))
497 Вызывает CommandList->MapAction(Commands.Scale200, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 2.0f))
498 Вызывает CommandList->MapAction(Commands.Scale400, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 4.0f))
499 Вызывает CommandList->MapAction(Commands.Scale800, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 8.0f))
500 Вызывает CommandList->MapAction(Commands.Scale1000, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_SetScale, 10.0f))
502 Вызывает CommandList->MapAction( Commands.ResetTransform, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_ResetTransform) )
507 Вызывает CommandList->MapAction( Commands.ResetAllTransforms, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::ResetAllTransforms), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SMediaImageViewerOverlay::CanResetAllTransforms) )
515 Вызывает CommandList->MapAction( Commands.CopyTransform, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::CopyTransform), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SMediaImageViewerOverlay::CanCopyTransform) )
523 Вызывает CommandList->MapAction( Commands.MirrorHorizonal, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_Mirror, EMediaImageMirrorPlane::Horizontal), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::GetMirroredState, EMediaImageMirrorPlane::Horizontal) )
530 Вызывает CommandList->MapAction( Commands.MirrorVertical, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_Mirror, EMediaImageMirrorPlane::Vertical), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::GetMirroredState, EMediaImageMirrorPlane::Vertical) )
537 Вызывает CommandList->MapAction( Commands.MirrorDepth, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::Try_Mirror, EMediaImageMirrorPlane::Depth), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaImageViewerOverlay::GetMirroredState, EMediaImageMirrorPlane::Depth) )
544 Вызывает CommandList->MapAction(Commands.CopyColor, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::CopyColor))
546 Вызывает CommandList->MapAction( Commands.AddToLibrary, FExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::AddToLibrary), FCanExecuteAction::CreateSP(this, &SMediaImageViewerOverlay::CanAddToLibrary) )
```

<a id="sym-460417"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 553 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateOverlay(bool bInComparisonView)
```

AST · строки 553–678

```
555 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
557 Если (!ImageViewer.IsValid())
559   Возвращает SNullWidget::NullWidget
562 Записывает в Overlay значение SNew(SOverlay)
564 Объявляет — TSharedPtr<SWidget> ImageViewerOverlay = ImageViewer.IsValid() ? ImageViewer->GetOverlayWidget(Position, Delegates) : nullptr;
568 Операция — Overlay->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(SMediaImageViewerOverlay::HintText_GetVisibility()) .Text(LOCTEXT("DropTargetMessage", "Drop supported asset or library item here.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .TextStyle(FAppStyle::Get(), "HintText") .Tag(IgnoreOverlayToggle) ]
580 Если (bInComparisonView)
582   Операция — Overlay->AddSlot() [ SNew(SMediaViewerDropTarget, Delegates.ToSharedRef()) .Position(Position) .bComparisonView(bInComparisonView) .Tag(IgnoreOverlayToggle) ]
590 Иначе
592   Операция — Overlay->AddSlot() [ SNew(SHorizontalBox) .Tag(IgnoreOverlayToggle) + SHorizontalBox::Slot() .FillWidth(0.25f) .Padding(0.f, 0.f, 0.f, 20.f) [ SNew(SMediaViewerDropTarget, Delegates.ToSharedRef()) .Position(EMediaImageViewerPosition::First) .bComparisonView(bInComparisonView) .bForceComparisonView(true) ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(10.f, 0.f, 10.f, 20.f) [ SNew(SMediaViewerDropTarget, Delegates.ToSharedRef()) .Position(EMediaImageViewerPosition::First) .bComparisonView(bInComparisonView) ] + SHorizontalBox::Slot() .FillWidth(0.25f) .Padding(0.f, 0.f, 0.f, 20.f) [ SNew(SMediaViewerDropTarget, Delegates.ToSharedRef()) .Position(EMediaImageViewerPosition::Second) .bComparisonView(bInComparisonView) ] ]
624 Если (ImageViewerOverlay.IsValid())
626   Операция — Overlay->AddSlot() [ ImageViewerOverlay.ToSharedRef() ]
632 Если (bInComparisonView)
634   Объявляет — const EHorizontalAlignment HAlign = (Position == EMediaImageViewerPosition::First && Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both && Delegates->GetABOrientation.Execute() == Orient_Horizontal) ? HAlign_Right : HAlign_Left;
640   Операция — Overlay->AddSlot() [ SNew(SBox) .HAlign(HAlign) .VAlign(VAlign_Top) .Padding(5.f) .Visibility(EVisibility::HitTestInvisible) .Tag(IgnoreOverlayToggle) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(Position == EMediaImageViewerPosition::First ? INVTEXT("A") : INVTEXT("B")) ] ]
659 Операция — Overlay->AddSlot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(5.f) .Visibility(EVisibility::HitTestInvisible) .Tag(IgnoreOverlayToggle) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(ImageViewer->GetInfo().DisplayName) ] ]
677 Возвращает Overlay.ToSharedRef()
```

<a id="sym-460418"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 680 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateStatusBar(const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

Возвращает результат SAssignNew с аргументами StatusBar, SMediaImageViewerStatusBar, Position, InDelegates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает SAssignNew(StatusBar, SMediaImageViewerStatusBar, Position, InDelegates)
```

<a id="sym-460419"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsOverlayEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 685 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::IsOverlayEnabled() const
```

AST · строки 685–688

```
687 Возвращает bOverlayEnabled
```

<a id="sym-460420"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 690 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleOverlay()
```

AST · строки 690–714

```
692 Записывает в bOverlayEnabled значение !bOverlayEnabled
693 Объявляет — const EVisibility NewVisibility = bOverlayEnabled ? EVisibility::Visible : EVisibility::Collapsed;
695 Если (StatusBar.IsValid())
697   Вызывает StatusBar->SetVisibility(NewVisibility)
700 Если (Overlay.IsValid())
702   Объявляет — FChildren* Children = Overlay->GetChildren();
704   Цикл — for (int32 Index = 0; Index < Children->Num(); ++Index)
706     Объявляет — TSharedRef<SWidget> Child = Children->GetChildAt(Index);
708     Если (Child->GetTag() != IgnoreOverlayToggle)
710       Вызывает Child->SetVisibility(NewVisibility)
```

<a id="sym-460421"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScaleAroundCursor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 716 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScaleAroundCursor(float InMultipler)
```

AST · строки 716–735

```
718 Объявляет — const FVector2D CursorLocationBefore = GetImageViewerPixelCoordinates_Exact();
720 Вызывает SetScale(GetScale() * InMultipler)
722 Объявляет — const FVector2D CursorLocationAfter = GetImageViewerPixelCoordinates_Exact();
724 Если (!(CursorLocationBefore - CursorLocationAfter).IsNearlyZero())
726   Объявляет — FVector Offset;
727   Записывает в Offset.X значение CursorLocationAfter.X - CursorLocationBefore.X
728   Записывает в Offset.Y значение CursorLocationAfter.Y - CursorLocationBefore.Y
729   Записывает в Offset.Z значение 0
731   Обновляет Offset операцией *= с GetScale()
733   Вызывает AddOffset(Offset)
```

<a id="sym-460422"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 737 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetTransform()
```

AST · строки 737–742

```
739 Вызывает SetOffset(FVector::ZeroVector)
740 Вызывает SetRotation(FRotator::ZeroRotator)
741 Вызывает ScaleToFit(/* Use transform lock */ false)
```

<a id="sym-460423"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanResetAllTransforms

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 744 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanResetAllTransforms()
```

AST · строки 744–747

```
746 Возвращает Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both
```

<a id="sym-460424"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetAllTransforms

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 749 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetAllTransforms()
```

Передаёт управление Delegates->ResetTransformToAll.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает Delegates->ResetTransformToAll.Execute()
```

<a id="sym-460425"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 754 · function

```
FVector UE::MediaViewer::Private::SMediaImageViewerOverlay::GetOffset() const
```

AST · строки 754–762

```
756 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
758   Возвращает ImageViewer->GetPaintSettings().Offset
761 Возвращает FVector::ZeroVector
```

<a id="sym-460426"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 764 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddOffset(FVector InOffset)
```

AST · строки 764–774

```
766 Если (Delegates->AreTransformsLocked.Execute())
768   Вызывает Delegates->AddOffsetToAll.Execute(InOffset)
770 Иначе
772   Вызывает AddOffset(InOffset)
```

<a id="sym-460427"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 776 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddOffset(const FVector & InOffset)
```

AST · строки 776–779

```
778 Вызывает SetOffset(GetOffset() + InOffset)
```

<a id="sym-460428"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 781 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetOffset(const FVector & InOffset)
```

AST · строки 781–787

```
783 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
785   Записывает в ImageViewer->GetPaintSettings().Offset значение InOffset
```

<a id="sym-460429"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 789 · function

```
FRotator UE::MediaViewer::Private::SMediaImageViewerOverlay::GetRotation() const
```

AST · строки 789–797

```
791 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
793   Возвращает ImageViewer->GetPaintSettings().Rotation
796 Возвращает FRotator::ZeroRotator
```

<a id="sym-460430"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 799 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddRotation(FRotator InRotation)
```

AST · строки 799–809

```
801 Если (Delegates->AreTransformsLocked.Execute())
803   Вызывает Delegates->AddRotationToAll.Execute(InRotation)
805 Иначе
807   Вызывает AddRotation(InRotation)
```

<a id="sym-460431"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 811 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddRotation(const FRotator & InRotation)
```

AST · строки 811–814

```
813 Вызывает SetRotation(GetRotation() + InRotation)
```

<a id="sym-460432"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 816 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetRotation(const FRotator & InRotation)
```

AST · строки 816–822

```
818 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
820   Записывает в ImageViewer->GetPaintSettings().Rotation значение InRotation
```

<a id="sym-460433"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 824 · function

```
float UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScale() const
```

AST · строки 824–832

```
826 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
828   Возвращает ImageViewer->GetPaintSettings().Scale
831 Возвращает 1.f
```

<a id="sym-460434"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 834 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetScale(float InScale)
```

AST · строки 834–844

```
836 Если (Delegates->AreTransformsLocked.Execute())
838   Вызывает Delegates->MultiplyScaleToAll.Execute(InScale / GetScale())
840 Иначе
842   Вызывает SetScale(InScale)
```

<a id="sym-460435"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 846 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetScale(float InScale)
```

AST · строки 846–852

```
848 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
850   Записывает в ImageViewer->GetPaintSettings().Scale значение FMath::Clamp(InScale, SMediaViewer::MinScale, SMediaViewer::MaxScale)
```

<a id="sym-460436"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScaleModifier

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 854 · function

```
float UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScaleModifier()
```

AST · строки 854–867

```
856 Объявляет — static const float NormalMultiplier = FMath::Pow(2.0, 0.125);
857 Объявляет — static const float FastMultiplier = FMath::Pow(2.0, 0.5);
858 Объявляет — static const float SlowMultiplier = FMath::Pow(2.0, 0.03125);
860 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
862 Возвращает ModifierKeys.IsLeftShiftDown() ? FastMultiplier : ((ModifierKeys.IsLeftControlDown() || ModifierKeys.IsLeftCommandDown()) ? SlowMultiplier : NormalMultiplier)
```

<a id="sym-460437"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 869 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleUp()
```

AST · строки 869–872

```
871 Вызывает Try_MultipyScale(GetScaleModifier())
```

<a id="sym-460438"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 874 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleDown()
```

AST · строки 874–877

```
876 Вызывает Try_MultipyScale(1.f / GetScaleModifier())
```

<a id="sym-460439"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_MultipyScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 879 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_MultipyScale(float InMultiple)
```

AST · строки 879–889

```
881 Если (Delegates->AreTransformsLocked.Execute())
883   Вызывает Delegates->MultiplyScaleToAll.Execute(InMultiple)
885 Иначе
887   Вызывает SetScale(GetScale() * InMultiple)
```

<a id="sym-460440"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 891 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScale(float InMultiple)
```

AST · строки 891–894

```
893 Вызывает SetScale(GetScale() * InMultiple)
```

<a id="sym-460441"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleToFit

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 896 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleToFit(bool bInUseTransformLock)
```

AST · строки 896–941

```
898 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
900 Если (!ImageViewer.IsValid())
902   Завершает вызов без значения
905 Вызывает SetOffset(FVector::ZeroVector)
907 Объявляет — const FVector2D LocalSize = Delegates->GetViewerSize.Execute();
909 Если (FMath::IsNearlyZero(LocalSize.X) || FMath::IsNearlyZero(LocalSize.Y))
911   Завершает вызов без значения
914 Объявляет — const FIntPoint& ImageSize = ImageViewer->GetInfo().Size;
916 Объявляет — const float ScaleX = LocalSize.X / static_cast<float>(ImageSize.X);
917 Объявляет — const float ScaleY = LocalSize.Y / static_cast<float>(ImageSize.Y);
919 Если (ScaleX < ScaleY)
921   Если (bInUseTransformLock)
923     Вызывает Try_SetScale(ScaleX)
925   Иначе
927     Вызывает SetScale(ScaleX)
930 Иначе
932   Если (bInUseTransformLock)
934     Вызывает Try_SetScale(ScaleY)
936   Иначе
938     Вызывает SetScale(ScaleY)
```

<a id="sym-460442"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsAutoFilteringEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 943 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::IsAutoFilteringEnabled() const
```

AST · строки 943–953

```
945 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
947   Возвращает ImageViewer->GetPaintSettings().bAutoFilteringEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
952 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-460443"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleAutoFiltering

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 955 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleAutoFiltering()
```

AST · строки 955–961

```
957 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
959   Записывает в ImageViewer->GetPaintSettings().bAutoFilteringEnabled значение !ImageViewer->GetPaintSettings().bAutoFilteringEnabled
```

<a id="sym-460444"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanTogglePixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 963 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanTogglePixelGrid() const
```

AST · строки 963–971

```
965 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
967   Возвращает ImageViewer->GetPaintSettings().bAutoFilteringEnabled
970 Возвращает false
```

<a id="sym-460445"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsPixelGridEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 973 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::IsPixelGridEnabled() const
```

AST · строки 973–983

```
975 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
977   Возвращает ImageViewer->GetPaintSettings().bPixelGridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
982 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-460446"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::TogglePixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 985 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::TogglePixelGrid()
```

AST · строки 985–991

```
987 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
989   Записывает в ImageViewer->GetPaintSettings().bPixelGridEnabled значение !ImageViewer->GetPaintSettings().bPixelGridEnabled
```

<a id="sym-460447"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipOverrideState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 993 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipOverrideState() const
```

AST · строки 993–1003

```
995 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
997   Возвращает ImageViewer->GetPaintSettings().bEnableMipOverride ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1002 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-460448"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleMipOverride

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1005 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleMipOverride()
```

AST · строки 1005–1011

```
1007 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1009   Записывает в ImageViewer->GetPaintSettings().bEnableMipOverride значение !ImageViewer->GetPaintSettings().bEnableMipOverride
```

<a id="sym-460449"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IncreaseMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1013 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::IncreaseMipLevel()
```

AST · строки 1013–1022

```
1015 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1017   Если (ImageViewer->GetPaintSettings().MipOverride < 10)
1019     Операция — ImageViewer->GetPaintSettings().MipOverride++
```

<a id="sym-460450"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::DecreaseMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1024 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::DecreaseMipLevel()
```

AST · строки 1024–1033

```
1026 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1028   Если (ImageViewer->GetPaintSettings().MipOverride > 0)
1030     Операция — ImageViewer->GetPaintSettings().MipOverride--
```

<a id="sym-460451"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_ResetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1035 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_ResetTransform()
```

AST · строки 1035–1045

```
1037 Если (Delegates->AreTransformsLocked.Execute())
1039   Вызывает Delegates->ResetTransformToAll.Execute()
1041 Иначе
1043   Вызывает ResetTransform()
```

<a id="sym-460452"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1047 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetTransform(FVector InOffset,FRotator InRotation,float InScale)
```

AST · строки 1047–1059

```
1049 Если (Delegates->AreTransformsLocked.Execute())
1051   Вызывает Delegates->SetTransformToAll.Execute(InOffset, InRotation, InScale)
1053 Иначе
1055   Вызывает SetOffset(InOffset)
1056   Вызывает SetRotation(InRotation)
1057   Вызывает SetScale(InScale)
```

<a id="sym-460453"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanCopyTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1061 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanCopyTransform()
```

AST · строки 1061–1064

```
1063 Возвращает Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both
```

<a id="sym-460454"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1066 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyTransform()
```

AST · строки 1066–1069

```
1068 Вызывает Delegates->SetTransformToAll.Execute(GetOffset(), GetRotation(), GetScale())
```

<a id="sym-460455"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1071 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_Mirror(EMediaImageMirrorPlane InPlane)
```

AST · строки 1071–1084

```
1073 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1075   Если (Delegates->AreTransformsLocked.Execute())
1077     Вызывает Delegates->MirrorAll.Execute(InPlane, !ImageViewer->IsMirrored(InPlane))
1079   Иначе
1081     Вызывает Mirror(InPlane)
```

<a id="sym-460456"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMirroredState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1086 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMirroredState(EMediaImageMirrorPlane InPlane) const
```

AST · строки 1086–1096

```
1088 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1090   Возвращает ImageViewer->IsMirrored(InPlane) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1095 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-460457"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1098 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Mirror(EMediaImageMirrorPlane InPlane)
```

AST · строки 1098–1104

```
1100 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1102   Вызывает ImageViewer->SetMirrored(InPlane, !ImageViewer->IsMirrored(InPlane))
```

<a id="sym-460458"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1106 · function

```
uint8 UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipLevel() const
```

AST · строки 1106–1114

```
1108 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1110   Возвращает ImageViewer->GetPaintSettings().GetMipLevel()
1113 Возвращает 0
```

<a id="sym-460459"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AdjustMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1116 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AdjustMipLevel(int8 InAdjustment)
```

AST · строки 1116–1128

```
1118 Объявляет — const uint8 CurrentMipLevel = GetMipLevel();
1120 Если (-InAdjustment > CurrentMipLevel)
1122   Вызывает SetMipLevel(0)
1124 Иначе
1126   Вызывает SetMipLevel(CurrentMipLevel + InAdjustment)
```

<a id="sym-460460"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1130 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetMipLevel(uint8 InMipLevel)
```

AST · строки 1130–1139

```
1132 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
1134   Если (InMipLevel < ImageViewer->GetInfo().MipCount)
1136     Записывает в ImageViewer->GetPaintSettings().MipOverride значение InMipLevel
```

<a id="sym-460461"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1141 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyColor()
```

AST · строки 1141–1182

```
1143 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
1145 Если (!ImageViewer.IsValid() || !ImageViewer->IsValid())
1147   Завершает вызов без значения
1150 Объявляет — const FIntPoint PixelCoordinates = Delegates->GetPixelCoordinates.Execute(Position);
1152 Если (PixelCoordinates.X < 0 || PixelCoordinates.Y < 0)
1154   Завершает вызов без значения
1157 Объявляет — const FIntPoint& ImageSize = ImageViewer->GetInfo().Size;
1159 Если (PixelCoordinates.X >= ImageSize.X || PixelCoordinates.Y >= ImageSize.Y)
1161   Завершает вызов без значения
1164 Объявляет — const TOptional<TVariant<FColor, FLinearColor>> PixelColor = ImageViewer->GetPixelColor(PixelCoordinates, ImageViewer->GetPaintSettings().GetMipLevel());
1166 Если (!PixelColor.IsSet())
1168   Завершает вызов без значения
1171 Объявляет — const TVariant<FColor, FLinearColor>& PixelColorValue = PixelColor.GetValue();
1173 Если (const FColor* Color = PixelColorValue.TryGet<FColor>())
1175   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Color->ToString())
1178 Если (const FLinearColor* ColorLinear = PixelColorValue.TryGet<FLinearColor>())
1180   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ColorLinear->ToString())
```

<a id="sym-460462"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanAddToLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1184 · function

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanAddToLibrary() const
```

AST · строки 1184–1192

```
1186 Если (!CachedItem.IsValid())
1188   Возвращает false
1191 Возвращает !Delegates->GetLibrary.Execute()->GetItemGroup(CachedItem->GetId()).IsValid()
```

<a id="sym-460463"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddToLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1194 · function

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddToLibrary()
```

AST · строки 1194–1204

```
1196 Если (!CachedItem.IsValid())
1198   Завершает вызов без значения
1201 Объявляет — TSharedRef<IMediaViewerLibrary> Library = Delegates->GetLibrary.Execute();
1203 Вызывает Library->AddItemToGroup(CachedItem.ToSharedRef())
```

<a id="sym-460464"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1206 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu()
```

AST · строки 1206–1305

```
1208 Объявляет — FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
1210 Объявляет — FMenuBuilder MenuBuilder(true, CommandList, nullptr, false, &FAppStyle::Get(), false);
1212 Если (GetImageViewer() != FNullImageViewer::GetNullImageViewer())
1214   Вызывает MenuBuilder.BeginSection(TEXT("Image"), LOCTEXT("Image", "Image"))
1216   Вызывает MenuBuilder.AddMenuEntry(Commands.ResetTransform)
1217   Вызывает MenuBuilder.AddMenuEntry(Commands.CopyTransform)
1218   Вызывает MenuBuilder.AddMenuEntry(Commands.AddToLibrary)
1219   Вызывает MenuBuilder.AddSeparator()
1220   Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleAutoFiltering)
1221   Вызывает MenuBuilder.AddMenuEntry(Commands.TogglePixelGrid)
1222   Вызывает MenuBuilder.AddSeparator()
1223   Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleMipOverride)
1224   Вызывает MenuBuilder.AddMenuEntry(Commands.IncreaseMipLevel)
1225   Вызывает MenuBuilder.AddMenuEntry(Commands.DecreaseMipLevel)
1226   Вызывает MenuBuilder.AddSeparator()
1227   Вызывает MenuBuilder.AddMenuEntry(Commands.MirrorHorizonal)
1228   Вызывает MenuBuilder.AddMenuEntry(Commands.MirrorVertical)
1232   Вызывает MenuBuilder.EndSection()
1235 Вызывает MenuBuilder.BeginSection(TEXT("Media Viewer"), LOCTEXT("MediaViewer", "Media Viewer"))
1237 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleOverlay)
1238 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleLockedTransform)
1239 Вызывает MenuBuilder.AddMenuEntry(Commands.ResetAllTransforms)
1240 Вызывает MenuBuilder.AddMenuEntry(Commands.SwapAB)
1242 Вызывает MenuBuilder.EndSection()
1244 Объявляет — FNewMenuDelegate LoadBookmarksMenu = FNewMenuDelegate::CreateLambda( [](FMenuBuilder& InMenuBuilder) { FMediaViewerCommands& Commands = FMediaViewerCommands::Get(); InMenuBuilder.BeginSection(TEXT("OpenBookmarks"), LOCTEXT("Bookmarks", "Bookmarks")); { InMenuBuilder.AddMenuEntry(Commands.OpenBookmark1); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark2); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark3); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark4); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark5); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark6); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark7); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark8); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark9); InMenuBuilder.AddMenuEntry(Commands.OpenBookmark10); } InMenuBuilder.EndSection(); } );
1266 Объявляет — FNewMenuDelegate SaveBookmarksMenu = FNewMenuDelegate::CreateLambda( [](FMenuBuilder& InMenuBuilder) { FMediaViewerCommands& Commands = FMediaViewerCommands::Get(); InMenuBuilder.BeginSection(TEXT("SaveBookmarks"), LOCTEXT("Bookmarks", "Bookmarks")); { InMenuBuilder.AddMenuEntry(Commands.SaveBookmark1); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark2); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark3); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark4); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark5); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark6); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark7); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark8); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark9); InMenuBuilder.AddMenuEntry(Commands.SaveBookmark10); } InMenuBuilder.EndSection(); } );
1288 Вызывает MenuBuilder.BeginSection(TEXT("Bookmarks"), LOCTEXT("Bookmarks", "Bookmarks"))
1290 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("OpenBookmarkMenu", "Open Bookmark"), LOCTEXT("OpenBookmarkMenuTooltip", "Load a saved bookmark."), LoadBookmarksMenu )
1296 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SaveBookmarkMenu", "Save Bookmark"), LOCTEXT("SaveBookmarkMenuTooltip", "Save a bookmark of the current state."), SaveBookmarksMenu )
1302 Вызывает MenuBuilder.EndSection()
1304 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-460465"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu::__anon08f3bff20102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1246 · function

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu::__anon08f3bff20102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1246–1263

```
1245 Захват лямбды — []
1247 Объявляет — FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
1249 Вызывает InMenuBuilder.BeginSection(TEXT("OpenBookmarks"), LOCTEXT("Bookmarks", "Bookmarks"))
1251 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark1)
1252 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark2)
1253 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark3)
1254 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark4)
1255 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark5)
1256 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark6)
1257 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark7)
1258 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark8)
1259 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark9)
1260 Вызывает InMenuBuilder.AddMenuEntry(Commands.OpenBookmark10)
1262 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-460466"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu::__anon08f3bff20202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1268 · function

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu::__anon08f3bff20202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1268–1285

```
1267 Захват лямбды — []
1269 Объявляет — FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
1271 Вызывает InMenuBuilder.BeginSection(TEXT("SaveBookmarks"), LOCTEXT("Bookmarks", "Bookmarks"))
1273 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark1)
1274 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark2)
1275 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark3)
1276 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark4)
1277 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark5)
1278 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark6)
1279 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark7)
1280 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark8)
1281 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark9)
1282 Вызывает InMenuBuilder.AddMenuEntry(Commands.SaveBookmark10)
1284 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-460467"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::HintText_GetVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.cpp, строка 1307 · function

```
EVisibility UE::MediaViewer::Private::SMediaImageViewerOverlay::HintText_GetVisibility() const
```

AST · строки 1307–1319

```
1309 Если (FSlateApplication::Get().IsDragDropping())
1311   Возвращает EVisibility::Collapsed
1314 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = GetImageViewer();
1316 Возвращает (ImageViewer.IsValid() && ImageViewer->GetInfo().Id != FNullImageViewer::GetNullImageViewer()->GetInfo().Id) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-460468"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 31 · function

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::SLATE_DECLARE_WIDGET(SMediaImageViewerOverlay,SCompoundWidget)
```

Границы Ctags · строки 31–36

```
36 Пустое тело функции.
```

<a id="sym-460469"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SMediaImageViewerOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 42 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::SMediaImageViewerOverlay()
```

[Разбор связанной реализации](symbols-0461.md#sym-460394)

<a id="sym-460470"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::~SMediaImageViewerOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 44 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerOverlay::~SMediaImageViewerOverlay()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460471"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 46 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460396)

<a id="sym-460472"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::PostConstruct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 48 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::PostConstruct()
```

[Разбор связанной реализации](symbols-0461.md#sym-460397)

<a id="sym-460473"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 50 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460398)

<a id="sym-460474"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetCommandList

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 52 · prototype

```
const TSharedRef<FUICommandList> & UE::MediaViewer::Private::SMediaImageViewerOverlay::GetCommandList() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460399)

<a id="sym-460475"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 55 · prototype

```
FIntPoint UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460400)

Комментарий исходника

```
Gets the pixel coordinate of mouse on the image. May be outside of the image.
```

<a id="sym-460476"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates_Exact

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 58 · prototype

```
FVector2D UE::MediaViewer::Private::SMediaImageViewerOverlay::GetImageViewerPixelCoordinates_Exact() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460401)

Комментарий исходника

```
Gets the pixel coordinate of mouse on the image. May be outside of the image. Subpixel accuracy
```

<a id="sym-460477"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsCursorOverImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 60 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::IsCursorOverImageViewer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460402)

<a id="sym-460478"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateMouse

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 63 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateMouse(const TOptional<FVector2D> & InMousePosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460410)

Комментарий исходника

```
Triggers a mouse update.
```

<a id="sym-460479"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsOverlayEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 65 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::IsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460419)

<a id="sym-460480"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 66 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleOverlay()
```

[Разбор связанной реализации](symbols-0461.md#sym-460420)

<a id="sym-460481"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScaleAroundCursor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 69 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScaleAroundCursor(float InMultipler)
```

[Разбор связанной реализации](symbols-0461.md#sym-460421)

Комментарий исходника

```
Zooms the view in or out and maintains the cursor in the same relative position.
```

<a id="sym-460482"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleToFit

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 72 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleToFit(bool bInUseTransformLock)
```

[Разбор связанной реализации](symbols-0461.md#sym-460441)

Комментарий исходника

```
Scales the image to fit the viewer.
```

<a id="sym-460483"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 75 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_Mirror(EMediaImageMirrorPlane InPlane)
```

[Разбор связанной реализации](symbols-0461.md#sym-460455)

Комментарий исходника

```
Either mirror this viewer or all viewers if transforms are locked.
```

<a id="sym-460484"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnCursorQuery

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 78 · prototype

```
FCursorReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnCursorQuery(const FGeometry & InMyGeometry,const FPointerEvent & InCursorEvent) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460403)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-460485"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnKeyDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 79 · prototype

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460404)

<a id="sym-460486"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 80 · prototype

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460405)

<a id="sym-460487"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 81 · prototype

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460406)

<a id="sym-460488"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseWheel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 82 · prototype

```
FReply UE::MediaViewer::Private::SMediaImageViewerOverlay::OnMouseWheel(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460407)

<a id="sym-460489"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SupportsKeyboardFocus

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 83 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460408)

<a id="sym-460490"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 84 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0461.md#sym-460409)

<a id="sym-460491"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 120 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::BindCommands()
```

[Разбор связанной реализации](symbols-0461.md#sym-460416)

<a id="sym-460492"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 122 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateOverlay(bool bInComparisonView)
```

[Разбор связанной реализации](symbols-0461.md#sym-460417)

<a id="sym-460493"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 124 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateStatusBar(const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460418)

<a id="sym-460494"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::OnDragButtonUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 126 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::OnDragButtonUp(FName InKeyName)
```

[Разбор связанной реализации](symbols-0461.md#sym-460411)

<a id="sym-460495"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragPosition

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 127 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragPosition()
```

[Разбор связанной реализации](symbols-0461.md#sym-460412)

<a id="sym-460496"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 128 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragScale()
```

[Разбор связанной реализации](symbols-0461.md#sym-460413)

<a id="sym-460497"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragExternal

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 129 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::UpdateDragExternal()
```

[Разбор связанной реализации](symbols-0461.md#sym-460414)

<a id="sym-460498"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetDragDescriptionVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 131 · prototype

```
EVisibility UE::MediaViewer::Private::SMediaImageViewerOverlay::GetDragDescriptionVisibility() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460415)

<a id="sym-460499"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 134 · prototype

```
FVector UE::MediaViewer::Private::SMediaImageViewerOverlay::GetOffset() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460425)

Комментарий исходника

```
Interact with the image viewer's offset.
```

<a id="sym-460500"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 135 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddOffset(FVector InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460426)

<a id="sym-460501"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 136 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460427)

<a id="sym-460502"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 137 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460428)

<a id="sym-460503"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 140 · prototype

```
FRotator UE::MediaViewer::Private::SMediaImageViewerOverlay::GetRotation() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460429)

Комментарий исходника

```
Interact with the image viewer's rotation.
```

<a id="sym-460504"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 141 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_AddRotation(FRotator InRotation)
```

[Разбор связанной реализации](symbols-0461.md#sym-460430)

<a id="sym-460505"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 142 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0461.md#sym-460431)

<a id="sym-460506"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetRotation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 143 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0461.md#sym-460432)

<a id="sym-460507"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 146 · prototype

```
float UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScale() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460433)

Комментарий исходника

```
Interact with the image viewer's scale.
```

<a id="sym-460508"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 147 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetScale(float InScale)
```

[Разбор связанной реализации](symbols-0461.md#sym-460434)

<a id="sym-460509"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 148 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetScale(float InScale)
```

[Разбор связанной реализации](symbols-0461.md#sym-460435)

<a id="sym-460510"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScaleModifier

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 149 · prototype

```
float UE::MediaViewer::Private::SMediaImageViewerOverlay::GetScaleModifier()
```

[Разбор связанной реализации](symbols-0461.md#sym-460436)

<a id="sym-460511"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 150 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleUp()
```

[Разбор связанной реализации](symbols-0461.md#sym-460437)

<a id="sym-460512"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 151 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ScaleDown()
```

[Разбор связанной реализации](symbols-0461.md#sym-460438)

<a id="sym-460513"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_MultipyScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 152 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_MultipyScale(float InMultiple)
```

[Разбор связанной реализации](symbols-0461.md#sym-460439)

<a id="sym-460514"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 153 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::MultiplyScale(float InMultiple)
```

[Разбор связанной реализации](symbols-0461.md#sym-460440)

<a id="sym-460515"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsAutoFilteringEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 155 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::IsAutoFilteringEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460442)

<a id="sym-460516"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleAutoFiltering

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 156 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleAutoFiltering()
```

[Разбор связанной реализации](symbols-0461.md#sym-460443)

<a id="sym-460517"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanTogglePixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 158 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanTogglePixelGrid() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460444)

<a id="sym-460518"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IsPixelGridEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 159 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::IsPixelGridEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460445)

<a id="sym-460519"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::TogglePixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 160 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::TogglePixelGrid()
```

[Разбор связанной реализации](symbols-0461.md#sym-460446)

<a id="sym-460520"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipOverrideState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 162 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipOverrideState() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460447)

<a id="sym-460521"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleMipOverride

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 163 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ToggleMipOverride()
```

[Разбор связанной реализации](symbols-0461.md#sym-460448)

<a id="sym-460522"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::IncreaseMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 164 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::IncreaseMipLevel()
```

[Разбор связанной реализации](symbols-0461.md#sym-460449)

<a id="sym-460523"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::DecreaseMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 165 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::DecreaseMipLevel()
```

[Разбор связанной реализации](symbols-0461.md#sym-460450)

<a id="sym-460524"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 168 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetTransform()
```

[Разбор связанной реализации](symbols-0461.md#sym-460422)

Комментарий исходника

```
Interact with the image viewer's entire transform.
```

<a id="sym-460525"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanResetAllTransforms

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 169 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanResetAllTransforms()
```

[Разбор связанной реализации](symbols-0461.md#sym-460423)

<a id="sym-460526"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetAllTransforms

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 170 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::ResetAllTransforms()
```

[Разбор связанной реализации](symbols-0461.md#sym-460424)

<a id="sym-460527"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_ResetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 171 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_ResetTransform()
```

[Разбор связанной реализации](symbols-0461.md#sym-460451)

<a id="sym-460528"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 172 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Try_SetTransform(FVector InOffset,FRotator InRotation,float InScale)
```

[Разбор связанной реализации](symbols-0461.md#sym-460452)

<a id="sym-460529"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanCopyTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 173 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanCopyTransform()
```

[Разбор связанной реализации](symbols-0461.md#sym-460453)

<a id="sym-460530"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 174 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyTransform()
```

[Разбор связанной реализации](symbols-0461.md#sym-460454)

<a id="sym-460531"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMirroredState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 177 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMirroredState(EMediaImageMirrorPlane InPlane) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460456)

Комментарий исходника

```
Interact with the image viewer's mirror settings.
```

<a id="sym-460532"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 178 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::Mirror(EMediaImageMirrorPlane InPlane)
```

[Разбор связанной реализации](symbols-0461.md#sym-460457)

<a id="sym-460533"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 181 · prototype

```
uint8 UE::MediaViewer::Private::SMediaImageViewerOverlay::GetMipLevel() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460458)

Комментарий исходника

```
Interact with the image viewer's mip level.
```

<a id="sym-460534"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AdjustMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 182 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AdjustMipLevel(int8 InAdjustment)
```

[Разбор связанной реализации](symbols-0461.md#sym-460459)

<a id="sym-460535"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::SetMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 183 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::SetMipLevel(uint8 InMipLevel)
```

[Разбор связанной реализации](symbols-0461.md#sym-460460)

<a id="sym-460536"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 186 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::CopyColor()
```

[Разбор связанной реализации](symbols-0461.md#sym-460461)

Комментарий исходника

```
Copies the color under the cursor, if possible.
```

<a id="sym-460537"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CanAddToLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 189 · prototype

```
bool UE::MediaViewer::Private::SMediaImageViewerOverlay::CanAddToLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460462)

Комментарий исходника

```
For adding the active image viewer to the library, if it can.
```

<a id="sym-460538"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::AddToLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 190 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerOverlay::AddToLibrary()
```

[Разбор связанной реализации](symbols-0461.md#sym-460463)

<a id="sym-460539"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 192 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerOverlay::CreateMenu()
```

[Разбор связанной реализации](symbols-0461.md#sym-460464)

<a id="sym-460540"></a>

## UE::MediaViewer::Private::SMediaImageViewerOverlay::HintText_GetVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerOverlay.h, строка 194 · prototype

```
EVisibility UE::MediaViewer::Private::SMediaImageViewerOverlay::HintText_GetVisibility() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460467)

<a id="sym-460541"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::SMediaImageViewerStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 23 · function

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::SMediaImageViewerStatusBar()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-460542"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 27 · function

```
void UE::MediaViewer::Private::SMediaImageViewerStatusBar::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-460543"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 31 · function

```
void UE::MediaViewer::Private::SMediaImageViewerStatusBar::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 31–42

```
34 Записывает в Position значение InPosition
35 Записывает в Delegates значение InDelegates
36 Вызывает check(Delegates->GetPixelCoordinates.IsBound())
38 Операция — ChildSlot [ BuildStatusBar() ]
```

<a id="sym-460544"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar()
```

AST · строки 44–127

```
46 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
48 Если (!ImageViewer.IsValid())
50   Возвращает SNullWidget::NullWidget
53 Объявляет — FMediaImageStatusBarExtender StatusBarExtender;
54 Вызывает ImageViewer->ExtendStatusBar(StatusBarExtender)
56 Объявляет — const FMargin SlotPadding(6.0f, 2.0f);
57 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
59 Объявляет — auto ApplyHook = [this, &StatusBarExtender , &HorizontalBox](const FName& ExtensionHook, EExtensionHook::Position HookPosition) { if (ExtensionHook != NAME_None) { StatusBarExtender.Apply(ExtensionHook, HookPosition, HorizontalBox); } };
67 Объявляет — using namespace UE::MediaViewer;
69 Вызывает ApplyHook(StatusBarSections::StatusBarLeft, EExtensionHook::Before)
71 Операция — HorizontalBox->AddSlot() .Padding(SlotPadding) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMediaImageViewerStatusBar::GetResolutionLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) ]
85 Вызывает ApplyHook(StatusBarSections::StatusBarLeft, EExtensionHook::After)
87 Вызывает ApplyHook(StatusBarSections::StatusBarCenter, EExtensionHook::Before)
89 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Center) [ SNullWidget::NullWidget // This is deliberately left empty. ]
97 Вызывает ApplyHook(StatusBarSections::StatusBarCenter, EExtensionHook::After)
99 Вызывает ApplyHook(StatusBarSections::StatusBarRight, EExtensionHook::Before)
101 Операция — HorizontalBox->AddSlot() .Padding(SlotPadding) .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(this, &SMediaImageViewerStatusBar::GetColorPickerLabel) .DecoratorStyleSet(&FMediaViewerStyle::Get()) ]
112 Операция — HorizontalBox->AddSlot() .Padding(SlotPadding) .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Size(FVector2D(12)) .Color(this, &SMediaImageViewerStatusBar::GetColorBlockColor) .UseSRGB(false) ]
124 Вызывает ApplyHook(StatusBarSections::StatusBarRight, EExtensionHook::After)
126 Возвращает HorizontalBox
```

<a id="sym-460545"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar::__anon863b4e890102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 60 · function

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar::__anon863b4e890102(const FName& ExtensionHook, EExtensionHook::Position HookPosition)
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — [this, &StatusBarExtender , &HorizontalBox]
61 Если (ExtensionHook != NAME_None)
63   Вызывает StatusBarExtender.Apply(ExtensionHook, HookPosition, HorizontalBox)
```

<a id="sym-460546"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetResolutionLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 129 · function

```
FText UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetResolutionLabel() const
```

AST · строки 129–141

```
131 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position))
133   Возвращает FText::Format( LOCTEXT("Size", "{0} x {1}"), FText::AsNumber(ImageViewer->GetInfo().Size.X), FText::AsNumber(ImageViewer->GetInfo().Size.Y) )
140 Возвращает INVTEXT("-")
```

<a id="sym-460547"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 143 · function

```
FText UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel() const
```

AST · строки 143–211

```
145 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
147 Если (!ImageViewer.IsValid() || !ImageViewer->IsValid())
149   Возвращает INVTEXT("-")
152 Объявляет — const FIntPoint PixelCoordinates = Delegates->GetPixelCoordinates.Execute(Position);
154 Если (PixelCoordinates.X < 0 || PixelCoordinates.Y < 0)
156   Возвращает INVTEXT("-")
159 Объявляет — const FIntPoint& ImageSize = ImageViewer->GetInfo().Size;
161 Если (PixelCoordinates.X >= ImageSize.X || PixelCoordinates.Y >= ImageSize.Y)
163   Возвращает INVTEXT("-")
166 Объявляет — const TOptional<TVariant<FColor, FLinearColor>> PixelColor = ImageViewer->GetPixelColor(PixelCoordinates, ImageViewer->GetPaintSettings().GetMipLevel());
168 Если (!PixelColor.IsSet())
170   Возвращает FText::Format( LOCTEXT("CoordinatesWithoutColor", "<RichTextBlock.Normal>[{0}, {1}]</>"), FText::AsNumber(PixelCoordinates.X + 1), FText::AsNumber(PixelCoordinates.Y + 1) )
177 Объявляет — auto CoordsAndColorText = [&PixelCoordinates](const auto* Color, const FNumberFormattingOptions& Formatting) { return FText::Format( LOCTEXT("CoordinatesWithColor", "<RichTextBlock.Normal>[{0}, {1}]</> <RichTextBlock.Red>{2}</> <RichTextBlock.Green>{3}</> <RichTextBlock.Blue>{4}</> <RichTextBlock.Normal>{5}</>"), FText::AsNumber(PixelCoordinates.X + 1), FText::AsNumber(PixelCoordinates.Y + 1), FText::AsNumber(Color->R, &Formatting), FText::AsNumber(Color->G, &Formatting), FText::AsNumber(Color->B, &Formatting), FText::AsNumber(Color->A, &Formatting) ); };
190 Объявляет — const TVariant<FColor, FLinearColor>& PixelColorValue = PixelColor.GetValue();
192 Если (const FColor* Color = PixelColorValue.TryGet<FColor>())
194   Объявляет — FNumberFormattingOptions FormattingByte;
195   Вызывает FormattingByte.SetMinimumIntegralDigits(3)
197   Возвращает CoordsAndColorText(Color, FormattingByte)
200 Если (const FLinearColor* ColorLinear = PixelColorValue.TryGet<FLinearColor>())
202   Объявляет — FNumberFormattingOptions FormattingFloat;
203   Вызывает FormattingFloat.SetMinimumFractionalDigits(3)
204   Вызывает FormattingFloat.SetMaximumFractionalDigits(3)
206   Возвращает CoordsAndColorText(ColorLinear, FormattingFloat)
210 Возвращает FText::GetEmpty()
```

<a id="sym-460548"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel::__anon863b4e890202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 178 · function

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel::__anon863b4e890202(const auto* Color, const FNumberFormattingOptions& Formatting)
```

Лямбда AST · строки 178–188

```
177 Захват лямбды — [&PixelCoordinates]
179 Возвращает FText::Format( LOCTEXT("CoordinatesWithColor", "<RichTextBlock.Normal>[{0}, {1}]</> <RichTextBlock.Red>{2}</> <RichTextBlock.Green>{3}</> <RichTextBlock.Blue>{4}</> <RichTextBlock.Normal>{5}</>"), FText::AsNumber(PixelCoordinates.X + 1), FText::AsNumber(PixelCoordinates.Y + 1), FText::AsNumber(Color->R, &Formatting), FText::AsNumber(Color->G, &Formatting), FText::AsNumber(Color->B, &Formatting), FText::AsNumber(Color->A, &Formatting) )
```

<a id="sym-460549"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorBlockColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.cpp, строка 213 · function

```
FLinearColor UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorBlockColor() const
```

AST · строки 213–256

```
215 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(Position);
217 Если (!ImageViewer.IsValid() || !ImageViewer->IsValid())
219   Возвращает FLinearColor::Black
222 Объявляет — const FIntPoint PixelCoordinates = Delegates->GetPixelCoordinates.Execute(Position);
224 Если (PixelCoordinates.X < 0 || PixelCoordinates.Y < 0)
226   Возвращает FLinearColor::Black
229 Объявляет — const FIntPoint& ImageSize = ImageViewer->GetInfo().Size;
231 Если (PixelCoordinates.X >= ImageSize.X || PixelCoordinates.Y >= ImageSize.Y)
233   Возвращает FLinearColor::Black
236 Объявляет — const TOptional<TVariant<FColor, FLinearColor>> PixelColor = ImageViewer->GetPixelColor(PixelCoordinates, ImageViewer->GetPaintSettings().GetMipLevel());
238 Если (!PixelColor.IsSet())
240   Возвращает FLinearColor::Black
243 Объявляет — const TVariant<FColor, FLinearColor>& PixelColorValue = PixelColor.GetValue();
245 Если (const FLinearColor* ColorLinear = PixelColorValue.TryGet<FLinearColor>())
247   Возвращает *ColorLinear
250 Если (const FColor* Color = PixelColorValue.TryGet<FColor>())
252   Возвращает Color->ReinterpretAsLinear()
255 Возвращает FLinearColor::Black
```

<a id="sym-460550"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 22 · function

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::SLATE_DECLARE_WIDGET(SMediaImageViewerStatusBar,SCompoundWidget)
```

Границы Ctags · строки 22–25

```
25 Пустое тело функции.
```

<a id="sym-460551"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::SMediaImageViewerStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 29 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::SMediaImageViewerStatusBar()
```

[Разбор связанной реализации](symbols-0461.md#sym-460541)

<a id="sym-460552"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::~SMediaImageViewerStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 31 · prototype

```
UE::MediaViewer::Private::SMediaImageViewerStatusBar::~SMediaImageViewerStatusBar()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460553"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 33 · prototype

```
void UE::MediaViewer::Private::SMediaImageViewerStatusBar::Construct(const FArguments & InArgs,EMediaImageViewerPosition InPosition,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460543)

<a id="sym-460554"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaImageViewerStatusBar::BuildStatusBar()
```

[Разбор связанной реализации](symbols-0461.md#sym-460544)

<a id="sym-460555"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetResolutionLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 41 · prototype

```
FText UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetResolutionLabel() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460546)

<a id="sym-460556"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 43 · prototype

```
FText UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorPickerLabel() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460547)

<a id="sym-460557"></a>

## UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorBlockColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaImageViewerStatusBar.h, строка 45 · prototype

```
FLinearColor UE::MediaViewer::Private::SMediaImageViewerStatusBar::GetColorBlockColor() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460549)

<a id="sym-460558"></a>

## UE::MediaViewer::Private::MediaSourceOverlay::GetKeybindText

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 57 · function

```
FText UE::MediaViewer::Private::MediaSourceOverlay::GetKeybindText(const TSharedPtr<FUICommandInfo> & InCommand)
```

AST · строки 57–70

```
59 Если (InCommand.IsValid())
61   Объявляет — const TSharedRef<const FInputChord>& Chord = InCommand->GetFirstValidChord();
63   Если (Chord->IsValidChord())
65     Возвращает Chord->GetInputText(/* Long display name */ false)
69 Возвращает FText::GetEmpty()
```

<a id="sym-460559"></a>

## UE::MediaViewer::Private::MediaSourceOverlay::AddKeybind

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 72 · function

```
FText UE::MediaViewer::Private::MediaSourceOverlay::AddKeybind(const FText & InToolTip,const TSharedPtr<FUICommandInfo> & InCommand)
```

AST · строки 72–82

```
74 Объявляет — const FText KeybindText = GetKeybindText(InCommand);
76 Если (!KeybindText.IsEmpty())
78   Возвращает FText::Format(LOCTEXT("AddKeybind", "{0}\nKeybind: {1}"), InToolTip, KeybindText)
81 Возвращает InToolTip
```

<a id="sym-460560"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 85 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-460561"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 89 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::Construct(const FArguments & InArgs,const TSharedRef<FMediaSourceImageViewer> & InImageViewer,EMediaImageViewerPosition InPosition,const TSharedPtr<FMediaViewerDelegates> & InDelegates)
```

AST · строки 89–131

```
92 Записывает в ImageViewerWeak значение InImageViewer
93 Записывает в Position значение InPosition
94 Записывает в RateWhenScrubEventReceived значение {}
96 Если (InDelegates.IsValid())
98   Записывает в Delegates значение InDelegates
99   Вызывает Delegates->ImageViewerEvent.AddSP(this, &SMediaSourceOverlay::ReceiveEvent)
102 Вызывает BindCommands()
104 Вызывает TrySetFrameRate()
106 Операция — ChildSlot [ SAssignNew(Container, SBox) [ SNew(SBorder) .Padding(5.f) .BorderImage(FAppStyle::GetBrush("ToolTip.Background")) .BorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, 0.75f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateSlider() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 2.f, 0.f, 0.f) [ CreateControls() ] ] ] ]
```

<a id="sym-460562"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 133 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 133–160

```
135 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
137 Если (!Container.IsValid())
139   Завершает вызов без значения
142 Объявляет — const bool bMouseOver = Delegates.IsValid() ? Delegates->IsOverViewer.Execute() : true;
144 Если (LastInteractionTime < 0 || bMouseOver)
146   Записывает в LastInteractionTime значение InCurrentTime
148   Если (Container->GetVisibility() != EVisibility::Visible)
150     Вызывает Container->SetVisibility(EVisibility::Visible)
153 Иначе
153   Если (InCurrentTime > (LastInteractionTime + FadeTime))
155     Если (Container->GetVisibility() != EVisibility::Hidden)
157       Вызывает Container->SetVisibility(EVisibility::Hidden)
```

<a id="sym-460563"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStream

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 162 · function

```
UMediaStream * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStream() const
```

AST · строки 162–170

```
164 Если (TSharedPtr<FMediaSourceImageViewer> ImageViewer = ImageViewerWeak.Pin())
166   Возвращает ImageViewer->GetMediaStream()
169 Возвращает nullptr
```

<a id="sym-460564"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStreamPlayer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 172 · function

```
IMediaStreamPlayer * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStreamPlayer() const
```

AST · строки 172–180

```
174 Если (UMediaStream* MediaStream = GetMediaStream())
176   Возвращает MediaStream->GetPlayer().GetInterface()
179 Возвращает nullptr
```

<a id="sym-460565"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaPlayer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 182 · function

```
UMediaPlayer * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaPlayer() const
```

AST · строки 182–190

```
184 Если (IMediaStreamPlayer* MediaStreamPlayer = GetMediaStreamPlayer())
186   Возвращает MediaStreamPlayer->GetPlayer()
189 Возвращает nullptr
```

<a id="sym-460566"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::TrySetFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 192 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::TrySetFrameRate()
```

AST · строки 192–204

```
194 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
197   Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
199   Если (!FMath::IsNearlyZero(FrameRate))
201     Записывает в FrameRateFloat значение FrameRate
```

<a id="sym-460567"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 206 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::BindCommands()
```

AST · строки 206–229

```
208 Если (!Delegates.IsValid() || !Delegates->GetCommandListForPosition.IsBound())
210   Завершает вызов без значения
213 Объявляет — TSharedPtr<FUICommandList> CommandList = Delegates->GetCommandListForPosition.Execute(Position);
215 Если (!CommandList.IsValid())
217   Завершает вызов без значения
220 Объявляет — const FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
222 Вызывает CommandList->MapAction(Commands.QuickRewindVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Time, -10.f))
223 Вызывает CommandList->MapAction(Commands.RewindVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Time, -1.f))
224 Вызывает CommandList->MapAction(Commands.StepBackVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Frame, -1))
225 Вызывает CommandList->MapAction(Commands.ToggleVideoPlay, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::TogglePlay))
226 Вызывает CommandList->MapAction(Commands.StepForwardVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Frame, 1))
227 Вызывает CommandList->MapAction(Commands.FastForwardVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Time, 1.f))
228 Вызывает CommandList->MapAction(Commands.QuickFastForwardVideo, FExecuteAction::CreateSP(this, &SMediaSourceOverlay::AddOffset_Time, 10.f))
```

<a id="sym-460568"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::CreateSlider

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 231 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaSourceOverlay::CreateSlider()
```

AST · строки 231–257

```
233 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
235 Если (!MediaPlayer)
237   Возвращает SNullWidget::NullWidget
240 Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
242 Если (!MediaPlayerEditorModule)
244   Возвращает SNullWidget::NullWidget
247 Объявляет — TArray<TWeakObjectPtr<UMediaPlayer>> MediaPlayerList;
248 Вызывает MediaPlayerList.Add(MediaPlayer)
250 Объявляет — const TSharedRef<IMediaPlayerSlider> MediaPlayerSlider = MediaPlayerEditorModule->CreateMediaPlayerSliderWidget(MediaPlayerList);
252 Вызывает MediaPlayerSlider->SetSliderHandleColor(FSlateColor(EStyleColor::AccentBlue))
253 Вызывает MediaPlayerSlider->SetVisibleWhenInactive(EVisibility::Visible)
254 Вызывает MediaPlayerSlider->GetScrubEvent().AddSP(this, &SMediaSourceOverlay::OnScrub)
256 Возвращает MediaPlayerSlider
```

<a id="sym-460569"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::CreateControls

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 259 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaSourceOverlay::CreateControls()
```

AST · строки 259–566

```
261 Объявляет — const FMediaViewerCommands& MediaViewerCommands = FMediaViewerCommands::Get();
263 Объявляет — const FText RelatedKeybindsText = LOCTEXT("RelatedKeybinds", "Related Keybinds:");
265 Объявляет — TArray<FText> BackwardsKeybinds;
266 Вызывает BackwardsKeybinds.Reserve(4)
268 Объявляет — const FText StepBackKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.StepBackVideo);
269 Объявляет — const FText RewindKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.RewindVideo);
270 Объявляет — const FText QuickRewindKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.QuickRewindVideo);
272 Если (!StepBackKeybind.IsEmpty() || !RewindKeybind.IsEmpty() || !QuickRewindKeybind.IsEmpty())
274   Вызывает BackwardsKeybinds.Add(RelatedKeybindsText)
276   Если (!StepBackKeybind.IsEmpty())
278     Вызывает BackwardsKeybinds.Add(FText::Format( LOCTEXT("StepBackKeybind", "- Step Back: {0}"), StepBackKeybind ))
284   Если (!RewindKeybind.IsEmpty())
286     Вызывает BackwardsKeybinds.Add(FText::Format( LOCTEXT("RewindKeybind", "- Rewind 1s: {0}"), RewindKeybind ))
292   Если (!QuickRewindKeybind.IsEmpty())
294     Вызывает BackwardsKeybinds.Add(FText::Format( LOCTEXT("QuickRewindKeybind", "- Rewind 10s: {0}"), QuickRewindKeybind ))
302 Объявляет — FText StepBackTooltip = LOCTEXT("StepBackward", "Step backward 1 frame.\n\nOnly available while paused.");
304 Если (!BackwardsKeybinds.IsEmpty())
306   Записывает в StepBackTooltip значение FText::Format( INVTEXT("{0}\n\n{1}"), StepBackTooltip, FText::Join(INVTEXT("\n"), BackwardsKeybinds) )
313 Объявляет — TArray<FText> ForwardsKeybinds;
314 Вызывает ForwardsKeybinds.Reserve(4)
316 Объявляет — const FText StepForwardKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.StepForwardVideo);
317 Объявляет — const FText FastForwardKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.FastForwardVideo);
318 Объявляет — const FText QuickFastForwardKeybind = MediaSourceOverlay::GetKeybindText(MediaViewerCommands.QuickFastForwardVideo);
320 Если (!StepForwardKeybind.IsEmpty() || !FastForwardKeybind.IsEmpty() || !QuickFastForwardKeybind.IsEmpty())
322   Вызывает ForwardsKeybinds.Add(RelatedKeybindsText)
324   Если (!StepForwardKeybind.IsEmpty())
326     Вызывает ForwardsKeybinds.Add(FText::Format( LOCTEXT("StepForwardKeybind", "- Step Forward: {0}"), StepForwardKeybind ))
332   Если (!FastForwardKeybind.IsEmpty())
334     Вызывает ForwardsKeybinds.Add(FText::Format( LOCTEXT("FastForwardKeybind", "- Fast Forward 1s: {0}"), FastForwardKeybind ))
340   Если (!QuickFastForwardKeybind.IsEmpty())
342     Вызывает ForwardsKeybinds.Add(FText::Format( LOCTEXT("QuickFastForwardKeybind", "- Fast Forward 10s: {0}"), QuickFastForwardKeybind ))
350 Объявляет — FText StepForwardTooltip = LOCTEXT("StepForward", "Step forward 1 frame.\n\nOnly available while paused.");
352 Если (!ForwardsKeybinds.IsEmpty())
354   Записывает в StepForwardTooltip значение FText::Format( INVTEXT("{0}\n\n{1}"), StepForwardTooltip, FText::Join(INVTEXT("\n"), ForwardsKeybinds) )
361 Возвращает SNew(SHorizontalBox) // Current frame +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 5.f, 0.f) .FillWidth(1.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SMediaSourceOverlay::GetCurrentFrame) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(INVTEXT("/")) ] // Total fames + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 10.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SMediaSourceOverlay::GetTotalFrames) ] // Rewind button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::Rewind_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::Rewind_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Animation.Backward_End").GetIcon()) .ToolTipText(LOCTEXT("Rewind", "Rewind the media to the beginning")) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Step back button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::StepBack_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::StepBack_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Animation.Backward_Step").GetIcon()) .ToolTipText(StepBackTooltip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Reverse button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::Reverse_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::Reverse_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMediaSourceOverlay::Reverse_GetBrush) .ToolTipText(this, &SMediaSourceOverlay::Reverse_GetToolTip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Play button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::Play_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::Play_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMediaSourceOverlay::Play_GetBrush) .ToolTipText(this, &SMediaSourceOverlay::Play_GetToolTip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Step forward button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::StepForward_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::StepForward_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Animation.Forward_Step").GetIcon()) .ToolTipText(StepForwardTooltip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Fast Forward button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaSourceOverlay::Forward_IsEnabled) .OnClicked(this, &SMediaSourceOverlay::Forward_OnClicked) .ButtonStyle(FMediaViewerStyle::Get(), "MediaButtons") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Animation.Forward_End").GetIcon()) .ToolTipText(LOCTEXT("Forward", "Fast forward the media to the end.")) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Current time + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SMediaSourceOverlay::GetCurrentTime) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(INVTEXT("/")) ] // Total time + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) .FillWidth(1.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SMediaSourceOverlay::GetTotalTime) ]
```

<a id="sym-460570"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentFrame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 568 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentFrame() const
```

AST · строки 568–584

```
570 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
572   Если (!FrameRateFloat.IsSet())
574     Вызывает const_cast<SMediaSourceOverlay*>(this)->TrySetFrameRate()
577   Если (FrameRateFloat.IsSet())
579     Возвращает FText::AsNumber(FMath::FloorToInt(MediaPlayer->GetTime().GetTotalSeconds() * static_cast<double>(FrameRateFloat.GetValue())) + 1)
583 Возвращает INVTEXT("-")
```

<a id="sym-460571"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalFrames

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 586 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalFrames() const
```

AST · строки 586–607

```
588 Если (!TotalFrames.IsSet())
590   Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
592     Если (!FrameRateFloat.IsSet())
594       Вызывает const_cast<SMediaSourceOverlay*>(this)->TrySetFrameRate()
597     Если (FrameRateFloat.IsSet())
599       Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
601       Записывает в TotalFrames значение FText::AsNumber(FMath::FloorToInt(Duration.GetTotalSeconds() * static_cast<double>(FrameRateFloat.GetValue())))
606 Возвращает TotalFrames.Get(INVTEXT("-"))
```

<a id="sym-460572"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentTime

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 609 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentTime() const
```

AST · строки 609–629

```
611 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
613   Если (!FrameRateFloat.IsSet())
615     Вызывает const_cast<SMediaSourceOverlay*>(this)->TrySetFrameRate()
618   Если (FrameRateFloat.IsSet())
621     Объявляет — FFrameRate FrameRate(FMath::RoundToInt(1000000.f * FrameRateFloat.GetValue()), 1000000);
622     Объявляет — FTimecode Timecode(MediaPlayer->GetTime().GetTotalSeconds(), FrameRate, /* DropFrame */ false, /* Rollover */ false);
624     Возвращает FText::FromString(Timecode.ToString())
628 Возвращает INVTEXT("-")
```

<a id="sym-460573"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalTime

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 631 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalTime() const
```

AST · строки 631–654

```
633 Если (!TotalTime.IsSet())
635   Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
637     Если (!FrameRateFloat.IsSet())
639       Вызывает const_cast<SMediaSourceOverlay*>(this)->TrySetFrameRate()
642     Если (FrameRateFloat.IsSet())
645       Объявляет — const FFrameRate FrameRate(FMath::RoundToInt(1000000.f * FrameRateFloat.GetValue()), 1000000);
646       Объявляет — const FTimecode Timecode(MediaPlayer->GetDuration().GetTotalSeconds(), FrameRate, /* DropFrame */ false, /* Rollover */ false);
648       Записывает в TotalTime значение FText::FromString(Timecode.ToString())
653 Возвращает TotalTime.Get(INVTEXT("-"))
```

<a id="sym-460574"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 656 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_IsEnabled() const
```

AST · строки 656–666

```
658 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
660   Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking() && MediaPlayer->GetTime() > FTimespan::Zero()
665 Возвращает false
```

<a id="sym-460575"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 668 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_OnClicked()
```

AST · строки 668–679

```
670 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
672   Если (Command_Pause(MediaPlayer) && Command_Rewind(MediaPlayer))
674     Вызывает SendEvent(MediaSourceOverlay::Events::Rewind)
678 Возвращает FReply::Handled()
```

<a id="sym-460576"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 681 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_IsEnabled() const
```

AST · строки 681–689

```
683 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
685   Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true)
688 Возвращает false
```

<a id="sym-460577"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 691 · function

```
const FSlateBrush * UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetBrush() const
```

AST · строки 691–704

```
693 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
695   Объявляет — const float Rate = MediaPlayer->GetRate();
697   Если (Rate < 0 && !FMath::IsNearlyZero(Rate))
699     Возвращает FAppStyle::Get().GetBrush("Animation.Pause")
703 Возвращает FAppStyle::Get().GetBrush("Animation.Backward")
```

<a id="sym-460578"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetToolTip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 706 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetToolTip() const
```

AST · строки 706–719

```
708 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
710   Объявляет — const float Rate = MediaPlayer->GetRate();
712   Если (Rate < 0 && !FMath::IsNearlyZero(Rate))
714     Возвращает LOCTEXT("Reverse_Pause", "Pause media playback")
718 Возвращает LOCTEXT("Reverse_Reverse", "Play media in reverse.\n\nNot widely supported by media decoders.")
```

<a id="sym-460579"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 721 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_OnClicked()
```

AST · строки 721–744

```
723 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
725   Объявляет — const float Rate = MediaPlayer->GetRate();
727   Если (Rate > 0 || FMath::IsNearlyZero(Rate))
729     Если (Command_Reverse(MediaPlayer))
731       Вызывает SendEvent(MediaSourceOverlay::Events::Reverse)
734   Иначе
736     Если (Command_Pause(MediaPlayer))
738       Вызывает SendEvent(MediaSourceOverlay::Events::Pause)
743 Возвращает FReply::Handled()
```

<a id="sym-460580"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 746 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_IsEnabled() const
```

AST · строки 746–754

```
748 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
750   Возвращает MediaPlayer->IsReady() && MediaPlayer->IsPaused()
753 Возвращает false
```

<a id="sym-460581"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 756 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_OnClicked()
```

AST · строки 756–767

```
758 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
760   Если (Command_StepBack(MediaPlayer))
762     Вызывает SendEvent(MediaSourceOverlay::Events::StepBack)
766 Возвращает FReply::Handled()
```

<a id="sym-460582"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 769 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Play_IsEnabled() const
```

AST · строки 769–777

```
771 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
773   Возвращает MediaPlayer->IsReady()
776 Возвращает false
```

<a id="sym-460583"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 779 · function

```
const FSlateBrush * UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetBrush() const
```

AST · строки 779–792

```
781 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
783   Объявляет — const float Rate = MediaPlayer->GetRate();
785   Если (Rate > 0 && !FMath::IsNearlyZero(Rate))
787     Возвращает FAppStyle::Get().GetBrush("Animation.Pause")
791 Возвращает FAppStyle::Get().GetBrush("Animation.Forward")
```

<a id="sym-460584"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetToolTip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 794 · function

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetToolTip() const
```

AST · строки 794–815

```
796 Объявляет — const FMediaViewerCommands& MediaViewerCommands = FMediaViewerCommands::Get();
798 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
800   Объявляет — const float Rate = MediaPlayer->GetRate();
802   Если (Rate > 0 && !FMath::IsNearlyZero(Rate))
804     Возвращает MediaSourceOverlay::AddKeybind( LOCTEXT("Play_Pause", "Pause media playback.\n"), MediaViewerCommands.ToggleVideoPlay )
811 Возвращает MediaSourceOverlay::AddKeybind( LOCTEXT("Play_Play", "Play media forward.\n"), MediaViewerCommands.ToggleVideoPlay )
```

<a id="sym-460585"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 817 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Play_OnClicked()
```

AST · строки 817–840

```
819 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
821   Объявляет — const float Rate = MediaPlayer->GetRate();
823   Если (Rate < 0 || FMath::IsNearlyZero(Rate))
825     Если (Command_Play(MediaPlayer))
827       Вызывает SendEvent(MediaSourceOverlay::Events::Play)
830   Иначе
832     Если (Command_Pause(MediaPlayer))
834       Вызывает SendEvent(MediaSourceOverlay::Events::Pause)
839 Возвращает FReply::Handled()
```

<a id="sym-460586"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 842 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_IsEnabled() const
```

AST · строки 842–850

```
844 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
846   Возвращает MediaPlayer->IsReady() && MediaPlayer->IsPaused()
849 Возвращает false
```

<a id="sym-460587"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 852 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_OnClicked()
```

AST · строки 852–863

```
854 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
856   Если (Command_StepForward(MediaPlayer))
858     Вызывает SendEvent(MediaSourceOverlay::Events::StepForward)
862 Возвращает FReply::Handled()
```

<a id="sym-460588"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Forward_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 865 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Forward_IsEnabled() const
```

AST · строки 865–873

```
867 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
869   Возвращает MediaPlayer->IsReady()
872 Возвращает false
```

<a id="sym-460589"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Forward_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 875 · function

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Forward_OnClicked()
```

AST · строки 875–886

```
877 Если (UMediaPlayer* MediaPlayer = GetMediaPlayer())
879   Если (Command_Forward(MediaPlayer))
881     Вызывает SendEvent(MediaSourceOverlay::Events::Forward)
885 Возвращает FReply::Handled()
```

<a id="sym-460590"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::SendEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 888 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::SendEvent(FName InEventName)
```

AST · строки 888–905

```
890 Если (!Delegates.IsValid())
892   Завершает вызов без значения
895 Если (!Delegates->AreTransformsLocked.IsBound() || !Delegates->AreTransformsLocked.Execute())
897   Завершает вызов без значения
900 Объявляет — FMediaImageViewerEventParams Params;
901 Записывает в Params.FromViewer значение ImageViewerWeak.Pin()
902 Записывает в Params.EventName значение InEventName
904 Вызывает Delegates->ImageViewerEvent.Broadcast(Params)
```

<a id="sym-460591"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 907 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveEvent(const FMediaImageViewerEventParams & InEventParams)
```

AST · строки 907–962

```
909 Объявляет — TSharedPtr<FMediaSourceImageViewer> ImageViewer = ImageViewerWeak.Pin();
911 Если (!ImageViewer.IsValid())
913   Завершает вызов без значения
916 Если (InEventParams.FromViewer.Get() == ImageViewer.Get())
918   Завершает вызов без значения
921 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
923 Если (!MediaPlayer)
925   Завершает вызов без значения
928 Объявляет — using namespace MediaSourceOverlay;
930 Если (InEventParams.EventName == Events::Rewind)
932   Вызывает Command_Rewind(MediaPlayer)
934 Иначе
934   Если (InEventParams.EventName == Events::Reverse)
936     Вызывает Command_Reverse(MediaPlayer)
938   Иначе
938     Если (InEventParams.EventName == Events::StepBack)
940       Вызывает Command_StepBack(MediaPlayer)
942     Иначе
942       Если (InEventParams.EventName == Events::Play)
944         Вызывает Command_Play(MediaPlayer)
946       Иначе
946         Если (InEventParams.EventName == Events::Pause)
948           Вызывает Command_Pause(MediaPlayer)
950         Иначе
950           Если (InEventParams.EventName == Events::StepForward)
952             Вызывает Command_StepForward(MediaPlayer)
954           Иначе
954             Если (InEventParams.EventName == Events::Forward)
956               Вызывает Command_Forward(MediaPlayer)
958             Иначе
958               Если (InEventParams.EventName == Events::Scrub)
960                 Вызывает ReceiveScrub(static_cast<const MediaSourceOverlay::Events::FMediaImageViewerScrubEventParams&>(InEventParams))
```

<a id="sym-460592"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 964 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub(IMediaPlayerSlider::EScrubEventType InSliderEvent,TConstArrayView<UMediaPlayer * > InMediaPlayers,float InScrubPosition)
```

AST · строки 964–1075

```
966 Если (InMediaPlayers.Num() != 1 || !IsValid(InMediaPlayers[0]))
968   Завершает вызов без значения
971 Объявляет — UMediaPlayer* MediaPlayer = InMediaPlayers[0];
973 Если (!Delegates.IsValid())
975   Завершает вызов без значения
978 Если (!Delegates->AreTransformsLocked.IsBound() || !Delegates->GetSettings.IsBound())
980   Завершает вызов без значения
983 Если (!Delegates->AreTransformsLocked.Execute())
985   Завершает вызов без значения
988 Объявляет — using namespace MediaSourceOverlay::Events;
990 Объявляет — const EMediaViewerMediaSyncType MediaSyncType = Delegates->GetSettings.Execute()->MediaSyncType;
992 Объявляет — FMediaImageViewerScrubEventParams Params;
993 Записывает в Params.FromViewer значение ImageViewerWeak.Pin()
994 Записывает в Params.EventName значение Scrub
995 Записывает в Params.ScrubEvent значение InSliderEvent
997 Объявляет — auto SetScrubData = [this, MediaPlayer, MediaSyncType, InScrubPosition, &Params]() { switch (MediaSyncType) { case EMediaViewerMediaSyncType::RelativeTime: if (!SyncedScrubStartTime.IsType<FTimespan>()) { return false; } Params.ScrubData.Set<FTimespan>((MediaPlayer->GetDuration() * InScrubPosition) - SyncedScrubStartTime.Get<FTimespan>()); break; case EMediaViewerMediaSyncType::AbsoluteTime: Params.ScrubData.Set<FTimespan>(MediaPlayer->GetDuration() * InScrubPosition); break; case EMediaViewerMediaSyncType::RelativeProgress: if (!SyncedScrubStartTime.IsType<float>()) { return false; } Params.ScrubData.Set<float>(InScrubPosition - SyncedScrubStartTime.Get<float>()); break; case EMediaViewerMediaSyncType::AbsoluteProgress: Params.ScrubData.Set<float>(InScrubPosition); break; default: return false; } return true; };
1034 Выбор ветви — switch (InSliderEvent)
1036   Ветка IMediaPlayerSlider::EScrubEventType::Begin
1037     Выбор ветви — switch (MediaSyncType)
1039       Ветка EMediaViewerMediaSyncType::RelativeTime
1040         Вызывает SyncedScrubStartTime.Set<FTimespan>(MediaPlayer->GetDuration() * InScrubPosition)
1041         Выходит из ближайшего цикла или switch — break;
1043       Ветка EMediaViewerMediaSyncType::RelativeProgress
1044         Вызывает SyncedScrubStartTime.Set<float>(InScrubPosition)
1045         Выходит из ближайшего цикла или switch — break;
1047       Ветка default
1049         Выходит из ближайшего цикла или switch — break;
1050     Операция — ;
1052     Вызывает Delegates->ImageViewerEvent.Broadcast(Params)
1053     Выходит из ближайшего цикла или switch — break;
1055   Ветка IMediaPlayerSlider::EScrubEventType::Update
1056     Если (SetScrubData())
1058       Вызывает Delegates->ImageViewerEvent.Broadcast(Params)
1060     Выходит из ближайшего цикла или switch — break;
1062   Ветка IMediaPlayerSlider::EScrubEventType::End
1063     Если (SetScrubData())
1065       Вызывает Delegates->ImageViewerEvent.Broadcast(Params)
1068     Записывает в SyncedScrubStartTime значение {}
1069     Выходит из ближайшего цикла или switch — break;
1071   Ветка default
1073     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460593"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub::__anon57c5a32e0102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 998 · function

```
UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub::__anon57c5a32e0102()
```

Лямбда AST · строки 998–1032

```
997 Захват лямбды — [this, MediaPlayer, MediaSyncType, InScrubPosition, &Params]
999 Выбор ветви — switch (MediaSyncType)
1001   Ветка EMediaViewerMediaSyncType::RelativeTime
1002     Если (!SyncedScrubStartTime.IsType<FTimespan>())
1004       Возвращает false
1007     Вызывает Params.ScrubData.Set<FTimespan>((MediaPlayer->GetDuration() * InScrubPosition) - SyncedScrubStartTime.Get<FTimespan>())
1008     Выходит из ближайшего цикла или switch — break;
1010   Ветка EMediaViewerMediaSyncType::AbsoluteTime
1011     Вызывает Params.ScrubData.Set<FTimespan>(MediaPlayer->GetDuration() * InScrubPosition)
1012     Выходит из ближайшего цикла или switch — break;
1014   Ветка EMediaViewerMediaSyncType::RelativeProgress
1015     Если (!SyncedScrubStartTime.IsType<float>())
1017       Возвращает false
1020     Вызывает Params.ScrubData.Set<float>(InScrubPosition - SyncedScrubStartTime.Get<float>())
1021     Выходит из ближайшего цикла или switch — break;
1023   Ветка EMediaViewerMediaSyncType::AbsoluteProgress
1024     Вызывает Params.ScrubData.Set<float>(InScrubPosition)
1025     Выходит из ближайшего цикла или switch — break;
1027   Ветка default
1028     Возвращает false
1031 Возвращает true
```

<a id="sym-460594"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1077 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub(const MediaSourceOverlay::Events::FMediaImageViewerScrubEventParams & InEventParams)
```

AST · строки 1077–1231

```
1079 Объявляет — TSharedPtr<FMediaSourceImageViewer> ImageViewer = ImageViewerWeak.Pin();
1081 Если (!ImageViewer.IsValid())
1083   Завершает вызов без значения
1086 Объявляет — using namespace MediaSourceOverlay::Events;
1088 Если (InEventParams.FromViewer.Get() == ImageViewer.Get())
1090   Завершает вызов без значения
1093 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
1095 Если (!MediaPlayer)
1097   Завершает вызов без значения
1100 Если (!Delegates.IsValid())
1102   Завершает вызов без значения
1105 Если (!Delegates->GetSettings.IsBound())
1107   Завершает вызов без значения
1110 Если (!MediaPlayer->SupportsScrubbing())
1112   Завершает вызов без значения
1115 Объявляет — const EMediaViewerMediaSyncType MediaSyncType = Delegates->GetSettings.Execute()->MediaSyncType;
1117 Объявляет — auto UpdateScrub = [this, MediaPlayer, MediaSyncType, &InEventParams]() { switch (MediaSyncType) { case EMediaViewerMediaSyncType::RelativeTime: if (SyncedScrubStartTime.IsType<FTimespan>() && InEventParams.ScrubData.IsType<FTimespan>()) { MediaPlayer->Scrub(FTimespan::FromSeconds(FMath::Clamp( (SyncedScrubStartTime.Get<FTimespan>() + InEventParams.ScrubData.Get<FTimespan>()).GetTotalSeconds(), 0.0, MediaPlayer->GetDuration().GetTotalSeconds() ))); } break; case EMediaViewerMediaSyncType::AbsoluteTime: if (InEventParams.ScrubData.IsType<FTimespan>()) { MediaPlayer->Scrub(FTimespan::FromSeconds(FMath::Clamp( InEventParams.ScrubData.Get<FTimespan>().GetTotalSeconds(), 0.0, MediaPlayer->GetDuration().GetTotalSeconds() ))); } break; case EMediaViewerMediaSyncType::RelativeProgress: if (SyncedScrubStartTime.IsType<float>() && InEventParams.ScrubData.IsType<float>()) { MediaPlayer->Scrub(MediaPlayer->GetDuration() * FMath::Clamp( SyncedScrubStartTime.Get<float>() + InEventParams.ScrubData.Get<float>(), 0.0, 1.0 )); } break; case EMediaViewerMediaSyncType::AbsoluteProgress: if (InEventParams.ScrubData.IsType<float>()) { MediaPlayer->Scrub(MediaPlayer->GetDuration() * FMath::Clamp( InEventParams.ScrubData.Get<float>(), 0.0, 1.0 )); } break; default: // Do nothing break; } };
1171 Выбор ветви — switch (InEventParams.ScrubEvent)
1173   Ветка IMediaPlayerSlider::EScrubEventType::Begin
1175     Если (MediaPlayer->IsPlaying())
1177       Записывает в RateWhenScrubEventReceived значение MediaPlayer->GetRate()
1178       Вызывает Command_Pause(MediaPlayer)
1181     Выбор ветви — switch (MediaSyncType)
1183       Ветка EMediaViewerMediaSyncType::RelativeTime
1184         Вызывает SyncedScrubStartTime.Set<FTimespan>(MediaPlayer->GetTime())
1185         Выходит из ближайшего цикла или switch — break;
1187       Ветка EMediaViewerMediaSyncType::RelativeProgress
1189         Объявляет — const float MediaDuration = MediaPlayer->GetDuration().GetTotalSeconds();
1191         Если (MediaDuration > 0)
1193           Вызывает SyncedScrubStartTime.Set<float>(MediaPlayer->GetTime().GetTotalSeconds() / MediaDuration)
1196         Выходит из ближайшего цикла или switch — break;
1199       Ветка default
1201         Выходит из ближайшего цикла или switch — break;
1202     Операция — ;
1204     Выходит из ближайшего цикла или switch — break;
1207   Ветка IMediaPlayerSlider::EScrubEventType::Update
1209     Вызывает UpdateScrub()
1210     Выходит из ближайшего цикла или switch — break;
1213   Ветка IMediaPlayerSlider::EScrubEventType::End
1215     Вызывает UpdateScrub()
1216     Записывает в SyncedScrubStartTime значение {}
1218     Если (RateWhenScrubEventReceived.IsSet())
1220       Вызывает MediaPlayer->SetRate(RateWhenScrubEventReceived.GetValue())
1221       Записывает в RateWhenScrubEventReceived значение {}
1224     Выходит из ближайшего цикла или switch — break;
1227   Ветка default
1229     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460595"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub::__anon57c5a32e0202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1118 · function

```
UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub::__anon57c5a32e0202()
```

Лямбда AST · строки 1118–1169

```
1117 Захват лямбды — [this, MediaPlayer, MediaSyncType, &InEventParams]
1119 Выбор ветви — switch (MediaSyncType)
1121   Ветка EMediaViewerMediaSyncType::RelativeTime
1122     Если (SyncedScrubStartTime.IsType<FTimespan>() && InEventParams.ScrubData.IsType<FTimespan>())
1124       Вызывает MediaPlayer->Scrub(FTimespan::FromSeconds(FMath::Clamp( (SyncedScrubStartTime.Get<FTimespan>() + InEventParams.ScrubData.Get<FTimespan>()).GetTotalSeconds(), 0.0, MediaPlayer->GetDuration().GetTotalSeconds() )))
1130     Выходит из ближайшего цикла или switch — break;
1132   Ветка EMediaViewerMediaSyncType::AbsoluteTime
1133     Если (InEventParams.ScrubData.IsType<FTimespan>())
1135       Вызывает MediaPlayer->Scrub(FTimespan::FromSeconds(FMath::Clamp( InEventParams.ScrubData.Get<FTimespan>().GetTotalSeconds(), 0.0, MediaPlayer->GetDuration().GetTotalSeconds() )))
1141     Выходит из ближайшего цикла или switch — break;
1143   Ветка EMediaViewerMediaSyncType::RelativeProgress
1144     Если (SyncedScrubStartTime.IsType<float>() && InEventParams.ScrubData.IsType<float>())
1146       Вызывает MediaPlayer->Scrub(MediaPlayer->GetDuration() * FMath::Clamp( SyncedScrubStartTime.Get<float>() + InEventParams.ScrubData.Get<float>(), 0.0, 1.0 ))
1152     Выходит из ближайшего цикла или switch — break;
1154   Ветка EMediaViewerMediaSyncType::AbsoluteProgress
1155     Если (InEventParams.ScrubData.IsType<float>())
1157       Вызывает MediaPlayer->Scrub(MediaPlayer->GetDuration() * FMath::Clamp( InEventParams.ScrubData.Get<float>(), 0.0, 1.0 ))
1163     Выходит из ближайшего цикла или switch — break;
1165   Ветка default
1167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460596"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Rewind

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1233 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Rewind(UMediaPlayer * InMediaPlayer)
```

AST · строки 1233–1239

```
1235 Вызывает InMediaPlayer->SetRate(0.f)
1236 Вызывает InMediaPlayer->Rewind()
1238 Возвращает true
```

<a id="sym-460597"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Reverse

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1241 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Reverse(UMediaPlayer * InMediaPlayer)
```

AST · строки 1241–1246

```
1243 Вызывает InMediaPlayer->SetRate(-1.f)
1245 Возвращает true
```

<a id="sym-460598"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepBack

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1248 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepBack(UMediaPlayer * InMediaPlayer)
```

AST · строки 1248–1260

```
1250 Объявляет — const float FrameRate = InMediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
1252 Если (!FMath::IsNearlyZero(FrameRate))
1254   Вызывает InMediaPlayer->Seek(InMediaPlayer->GetTime() - FTimespan::FromSeconds(1.f / FrameRate))
1256   Возвращает true
1259 Возвращает false
```

<a id="sym-460599"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Play

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1262 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Play(UMediaPlayer * InMediaPlayer)
```

AST · строки 1262–1267

```
1264 Вызывает InMediaPlayer->SetRate(1.f)
1266 Возвращает true
```

<a id="sym-460600"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Pause

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1269 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Pause(UMediaPlayer * InMediaPlayer)
```

AST · строки 1269–1274

```
1271 Вызывает InMediaPlayer->SetRate(0.f)
1273 Возвращает true
```

<a id="sym-460601"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepForward

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1276 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepForward(UMediaPlayer * InMediaPlayer)
```

AST · строки 1276–1288

```
1278 Объявляет — const float FrameRate = InMediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
1280 Если (!FMath::IsNearlyZero(FrameRate))
1282   Вызывает InMediaPlayer->Seek(InMediaPlayer->GetTime() + FTimespan::FromSeconds(1.f / FrameRate))
1284   Возвращает true
1287 Возвращает false
```

<a id="sym-460602"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Forward

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1290 · function

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Forward(UMediaPlayer * InMediaPlayer)
```

AST · строки 1290–1309

```
1293 Объявляет — const double FrameRate = InMediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
1295 Если (!FMath::IsNearlyZero(FrameRate))
1297   Вызывает InMediaPlayer->SetRate(0.f)
1299   Объявляет — const double FrameTime = 1.0 / FrameRate;
1300   Объявляет — FTimespan SeekLocation = InMediaPlayer->GetDuration();
1301   Обновляет SeekLocation операцией -= с FTimespan::FromSeconds(FrameTime)
1303   Вызывает InMediaPlayer->Seek(SeekLocation)
1305   Возвращает true
1308 Возвращает false
```

<a id="sym-460603"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Time

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1311 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Time(float InOffset)
```

AST · строки 1311–1352

```
1313 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
1315 Если (!MediaPlayer)
1317   Завершает вызов без значения
1320 Объявляет — const float Duration = MediaPlayer->GetDuration().GetTotalSeconds();
1322 Если (FMath::IsNearlyZero(Duration))
1324   Завершает вызов без значения
1327 Объявляет — const float CurrentPosition = MediaPlayer->GetTime().GetTotalSeconds();
1329 Если (CurrentPosition < 0 || CurrentPosition > Duration)
1331   Завершает вызов без значения
1334 Объявляет — const float NewPosition = FMath::Clamp(CurrentPosition + InOffset, 0, Duration);
1336 Если (FMath::IsNearlyEqual(CurrentPosition, NewPosition))
1338   Завершает вызов без значения
1341 Вызывает MediaPlayer->Seek(FTimespan::FromSeconds(NewPosition))
1344 Объявляет — const float StartFraction = CurrentPosition / Duration;
1345 Объявляет — const float EndFraction = NewPosition / Duration;
1347 Объявляет — TArray<UMediaPlayer*, TInlineAllocator<1>> MediaPlayers = {MediaPlayer};
1349 Вызывает OnScrub(IMediaPlayerSlider::EScrubEventType::Begin, MediaPlayers, StartFraction)
1350 Вызывает OnScrub(IMediaPlayerSlider::EScrubEventType::Update, MediaPlayers, EndFraction)
1351 Вызывает OnScrub(IMediaPlayerSlider::EScrubEventType::End, MediaPlayers, EndFraction)
```

<a id="sym-460604"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Frame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1354 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Frame(int32 InOffset)
```

AST · строки 1354–1372

```
1356 Выбор ветви — switch (InOffset)
1358   Ветка 1
1359     Если (StepForward_IsEnabled())
1361       Вызывает StepForward_OnClicked()
1363     Выходит из ближайшего цикла или switch — break;
1365   Ветка -1
1366     Если (StepBack_IsEnabled())
1368       Вызывает StepBack_OnClicked()
1370     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460605"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::TogglePlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.cpp, строка 1374 · function

```
void UE::MediaViewer::Private::SMediaSourceOverlay::TogglePlay()
```

AST · строки 1374–1380

```
1376 Если (Play_IsEnabled())
1378   Вызывает Play_OnClicked()
```

<a id="sym-460606"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 39 · function

```
UE::MediaViewer::Private::SMediaSourceOverlay::SLATE_DECLARE_WIDGET(SMediaSourceOverlay,SCompoundWidget)
```

Границы Ctags · строки 39–42

```
42 Пустое тело функции.
```

<a id="sym-460607"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::~SMediaSourceOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 46 · prototype

```
UE::MediaViewer::Private::SMediaSourceOverlay::~SMediaSourceOverlay()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460608"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 48 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::Construct(const FArguments & InArgs,const TSharedRef<FMediaSourceImageViewer> & InImageViewer,EMediaImageViewerPosition InPosition,const TSharedPtr<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460561)

<a id="sym-460609"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 52 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0461.md#sym-460562)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-460610"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStream

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 81 · prototype

```
UMediaStream * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460563)

<a id="sym-460611"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStreamPlayer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 83 · prototype

```
IMediaStreamPlayer * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaStreamPlayer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460564)

<a id="sym-460612"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaPlayer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 85 · prototype

```
UMediaPlayer * UE::MediaViewer::Private::SMediaSourceOverlay::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460565)

<a id="sym-460613"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::TrySetFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 88 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::TrySetFrameRate()
```

[Разбор связанной реализации](symbols-0461.md#sym-460566)

Комментарий исходника

```
Attempt to store the frame rate of the currently playing media.
```

<a id="sym-460614"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 90 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::BindCommands()
```

[Разбор связанной реализации](symbols-0461.md#sym-460567)

<a id="sym-460615"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::CreateSlider

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 92 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaSourceOverlay::CreateSlider()
```

[Разбор связанной реализации](symbols-0461.md#sym-460568)

<a id="sym-460616"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::CreateControls

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 95 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaSourceOverlay::CreateControls()
```

[Разбор связанной реализации](symbols-0461.md#sym-460569)

Комментарий исходника

```
Create play controls. Play, pause, etc.
```

<a id="sym-460617"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentFrame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 97 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460570)

<a id="sym-460618"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalFrames

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 98 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalFrames() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460571)

<a id="sym-460619"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentTime

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 100 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460572)

<a id="sym-460620"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalTime

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 101 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::GetTotalTime() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460573)

<a id="sym-460621"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 103 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460574)

<a id="sym-460622"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 104 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Rewind_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460575)

<a id="sym-460623"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 106 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460576)

<a id="sym-460624"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 107 · prototype

```
const FSlateBrush * UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetBrush() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460577)

<a id="sym-460625"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetToolTip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 108 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_GetToolTip() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460578)

<a id="sym-460626"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 109 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Reverse_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460579)

<a id="sym-460627"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 111 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460580)

<a id="sym-460628"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 112 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::StepBack_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460581)

<a id="sym-460629"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 114 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Play_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460582)

<a id="sym-460630"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 115 · prototype

```
const FSlateBrush * UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetBrush() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460583)

<a id="sym-460631"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetToolTip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 116 · prototype

```
FText UE::MediaViewer::Private::SMediaSourceOverlay::Play_GetToolTip() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460584)

<a id="sym-460632"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Play_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 117 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Play_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460585)

<a id="sym-460633"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 119 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460586)

<a id="sym-460634"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 120 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::StepForward_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460587)

<a id="sym-460635"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Forward_IsEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 122 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Forward_IsEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460588)

<a id="sym-460636"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Forward_OnClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 123 · prototype

```
FReply UE::MediaViewer::Private::SMediaSourceOverlay::Forward_OnClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460589)

<a id="sym-460637"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::SendEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 126 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::SendEvent(FName InEventName)
```

[Разбор связанной реализации](symbols-0461.md#sym-460590)

Комментарий исходника

```
Broadcasts an event that can be received by others.
```

<a id="sym-460638"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 129 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveEvent(const FMediaImageViewerEventParams & InEventParams)
```

[Разбор связанной реализации](symbols-0461.md#sym-460591)

Комментарий исходника

```
Receive an event broadcast by somebody else.
```

<a id="sym-460639"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 132 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::OnScrub(IMediaPlayerSlider::EScrubEventType InScrubEvent,TConstArrayView<UMediaPlayer * > InMediaPlayers,float InScrubPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460592)

Комментарий исходника

```
Triggered when this player's scrub bar is manually moved.
```

<a id="sym-460640"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Rewind

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 135 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Rewind(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460596)

Комментарий исходника

```
Execute commands on the given media player.
```

<a id="sym-460641"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Reverse

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 136 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Reverse(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460597)

<a id="sym-460642"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepBack

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 137 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepBack(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460598)

<a id="sym-460643"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Play

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 138 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Play(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460599)

<a id="sym-460644"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Pause

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 139 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Pause(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460600)

<a id="sym-460645"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepForward

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 140 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_StepForward(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460601)

<a id="sym-460646"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::Command_Forward

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 141 · prototype

```
bool UE::MediaViewer::Private::SMediaSourceOverlay::Command_Forward(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460602)

<a id="sym-460647"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 144 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::ReceiveScrub(const MediaSourceOverlay::Events::FMediaImageViewerScrubEventParams & InEventParams)
```

[Разбор связанной реализации](symbols-0461.md#sym-460594)

Комментарий исходника

```
Triggered when a scrub event is received from someone else.
```

<a id="sym-460648"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Time

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 147 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Time(float InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460603)

Комментарий исходника

```
Add a offset to the current media. Optionally broadcasts it to others as a scrub event.
```

<a id="sym-460649"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Frame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 150 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::AddOffset_Frame(int32 InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460604)

Комментарий исходника

```
Add a offset to the current media. Optionally broadcasts it to others as a scrub event. Supports 1 and -1.
```

<a id="sym-460650"></a>

## UE::MediaViewer::Private::SMediaSourceOverlay::TogglePlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaSourceOverlay.h, строка 153 · prototype

```
void UE::MediaViewer::Private::SMediaSourceOverlay::TogglePlay()
```

[Разбор связанной реализации](symbols-0461.md#sym-460605)

Комментарий исходника

```
Toggles between play and pause. Forward only.
```

<a id="sym-460651"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::FLibraryDrawerConfig

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 58 · function

```
UE::MediaViewer::Private::FLibraryDrawerConfig::FLibraryDrawerConfig(TSharedRef<SMediaViewerLibraryPrivate> InLibraryWidget)
```

AST · строки 58–61

```
59 Инициализирует — : LibraryWidget(InLibraryWidget)
60 Пустое тело функции.
```

<a id="sym-460652"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::GetUniqueId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 63 · function

```
FName UE::MediaViewer::Private::FLibraryDrawerConfig::GetUniqueId() const
```

AST · строки 63–66

```
65 Возвращает DrawerId
```

<a id="sym-460653"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 68 · function

```
FName UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionId() const
```

AST · строки 68–71

```
70 Возвращает DrawerId
```

<a id="sym-460654"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionDisplayText

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 73 · function

```
FText UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "Library", "Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("Library", "Library")
```

<a id="sym-460655"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::ShouldShowSection

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 78 · function

```
bool UE::MediaViewer::Private::FLibraryDrawerConfig::ShouldShowSection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-460656"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionFillHeight

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 83 · function

```
TOptional<float> UE::MediaViewer::Private::FLibraryDrawerConfig::GetSectionFillHeight() const
```

AST · строки 83–86

```
85 Возвращает 1.f
```

<a id="sym-460657"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::GetSortOrder

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 88 · function

```
int32 UE::MediaViewer::Private::FLibraryDrawerConfig::GetSortOrder() const
```

AST · строки 88–91

```
90 Возвращает 0
```

<a id="sym-460658"></a>

## UE::MediaViewer::Private::FLibraryDrawerConfig::CreateContentWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 93 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::FLibraryDrawerConfig::CreateContentWidget()
```

AST · строки 93–96

```
95 Возвращает LibraryWidget
```

<a id="sym-460659"></a>

## UE::MediaViewer::Private::SMediaViewer::BackgroundColorBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 102 · prototype

```
const FSlateColorBrush UE::MediaViewer::Private::SMediaViewer::BackgroundColorBrush(FLinearColor::Black)
```

Реализация для этой записи пока не установлена.

<a id="sym-460660"></a>

## UE::MediaViewer::Private::SMediaViewer::SMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 104 · function

```
UE::MediaViewer::Private::SMediaViewer::SMediaViewer()
```

AST · строки 104–114

```
105 Инициализирует — : CommandList(MakeShared<FUICommandList>()) , BackgroundTextureBrush(static_cast<UObject*>(nullptr), FVector2D(1), FLinearColor::White, ESlateBrushTileType::NoTile) , ViewerSize(FVector2D::ZeroVector) , ViewerPosition(FVector2D::ZeroVector) , bInvalidated(true)
111 Вызывает FWorldDelegates::OnWorldCleanup.AddRaw(this, &SMediaViewer::OnWorldCleanUp)
112 Вызывает FEditorDelegates::OnPackageDeleted.AddRaw(this, &SMediaViewer::OnPackageDeleted)
113 Вызывает FEditorDelegates::OnAssetsPreDelete.AddRaw(this, &SMediaViewer::OnAssetsDeleted)
```

<a id="sym-460661"></a>

## UE::MediaViewer::Private::SMediaViewer::~SMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 116 · function

```
UE::MediaViewer::Private::SMediaViewer::~SMediaViewer()
```

AST · строки 116–121

```
118 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
119 Вызывает FEditorDelegates::OnPackageDeleted.RemoveAll(this)
120 Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
```

<a id="sym-460662"></a>

## UE::MediaViewer::Private::SMediaViewer::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 123 · function

```
void UE::MediaViewer::Private::SMediaViewer::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-460663"></a>

## UE::MediaViewer::Private::SMediaViewer::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 127 · function

```
void UE::MediaViewer::Private::SMediaViewer::Construct(const FArguments & InArgs,const TSharedRef<SMediaViewerTab> & InTab,const FMediaViewerArgs & InMediaViewerArgs,const TSharedRef<FMediaImageViewer> & InImageViewerFirst,const TSharedRef<FMediaImageViewer> & InImageViewerSecond)
```

AST · строки 127–218

```
132 Вызывает UE::MediaViewer::Private::FMediaViewerUtils::PreloadMaterialAssets()
134 Записывает в MediaViewerArgs значение InMediaViewerArgs
135 Записывает в Tab значение InTab
136 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)] значение InImageViewerFirst
137 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)] значение InImageViewerSecond
138 Записывает в ActiveView значение EMediaImageViewerActivePosition::Single
139 Записывает в RequestedView значение EMediaImageViewerActivePosition::Single
140 Записывает в ScaleToFit[static_cast<int32>(EMediaImageViewerPosition::First)] значение false
141 Записывает в ScaleToFit[static_cast<int32>(EMediaImageViewerPosition::Second)] значение false
142 Записывает в ContentSlot значение nullptr
143 Записывает в CursorLocalPosition значение {0, 0}
145 Вызывает BindCommands()
146 Вызывает CreateDelegates()
148 Записывает в Library значение SNew(SMediaViewerLibraryPrivate, Delegates.ToSharedRef())
150 Записывает в Layout значение SNew(SVerticalBox)
152 Если (MediaViewerArgs.bShowToolbar)
154   Операция — Layout->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .Expose(ToolbarSlot) [ SNullWidget::NullWidget ]
164 Операция — Layout->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.f) .Expose(ContentSlot) [ SNullWidget::NullWidget ]
173 Если (!MediaViewerArgs.bShowSidebar)
175   Операция — ChildSlot [ Layout.ToSharedRef() ]
180   Вызывает CreateView()
181   Завершает вызов без значения
184 Объявляет — TSharedRef<SSidebarContainer> SidebarContainer = SNew(SSidebarContainer);
186 Объявляет — TSharedRef<SSidebar> Sidebar = SNew(SSidebar, SidebarContainer) .TabLocation(ESidebarTabLocation::Left) .InitialDrawerSize(0.25f) .OnGetContent(FOnGetContent::CreateSPLambda( this, [this] { return Layout.ToSharedRef(); }) );
197 Объявляет — FSidebarState SidebarState;
198 Вызывает SidebarState.SetDrawerSizes(0.25f, 0.25f)
200 Вызывает SidebarContainer->RebuildSidebar(Sidebar, SidebarState)
202 Объявляет — FSidebarDrawerConfig LibraryDrawerConfig;
203 Записывает в LibraryDrawerConfig.UniqueId значение DrawerId
204 Записывает в LibraryDrawerConfig.ButtonText значение LOCTEXT("Library", "Library")
205 Записывает в LibraryDrawerConfig.ToolTipText значение LOCTEXT("LibraryTooltip", "Open the Library side bar.")
206 Записывает в LibraryDrawerConfig.Icon значение FAppStyle::GetBrush("Icons.FolderOpen")
207 Записывает в LibraryDrawerConfig.InitialState значение SidebarState.FindOrAddDrawerState(DrawerId.Resolve())
209 Вызывает Sidebar->RegisterDrawer(MoveTemp(LibraryDrawerConfig))
210 Вызывает Sidebar->RegisterDrawerSection(DrawerId, MakeShared<FLibraryDrawerConfig>(Library.ToSharedRef()))
212 Операция — ChildSlot [ SidebarContainer ]
217 Вызывает CreateView()
```

<a id="sym-460664"></a>

## UE::MediaViewer::Private::SMediaViewer::Construct::__anona3ae352d0102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 192 · function

```
UE::MediaViewer::Private::SMediaViewer::Construct::__anona3ae352d0102
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Возвращает Layout.ToSharedRef()
```

<a id="sym-460665"></a>

## UE::MediaViewer::Private::SMediaViewer::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 220 · function

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewer::GetLibrary() const
```

Возвращает результат Library->GetLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает Library->GetLibrary()
```

<a id="sym-460666"></a>

## UE::MediaViewer::Private::SMediaViewer::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 225 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::SMediaViewer::GetImageViewer(EMediaImageViewerPosition InPosition) const
```

AST · строки 225–228

```
227 Возвращает ImageViewers[static_cast<int32>(InPosition)]
```

<a id="sym-460667"></a>

## UE::MediaViewer::Private::SMediaViewer::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 230 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetImageViewer(EMediaImageViewerPosition InPosition,const TSharedRef<FMediaImageViewer> & InImageViewer)
```

AST · строки 230–253

```
232 Объявляет — const int32 Index = static_cast<int32>(InPosition);
234 Если (ImageViewers[Index].IsValid() && ImageViewers[Index]->GetInfo().Id == InImageViewer->GetInfo().Id)
236   Завершает вызов без значения
239 Записывает в ImageViewers[Index] значение InImageViewer
240 Записывает в ScaleToFit[Index] значение true
242 Если (InImageViewer != FNullImageViewer::GetNullImageViewer())
244   Вызывает Library->OnImageViewerOpened(InImageViewer)
247 Если (InPosition == EMediaImageViewerPosition::Second)
249   Записывает в RequestedView значение EMediaImageViewerActivePosition::Both
252 Вызывает InvalidateView()
```

<a id="sym-460668"></a>

## UE::MediaViewer::Private::SMediaViewer::ClearImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 255 · function

```
void UE::MediaViewer::Private::SMediaViewer::ClearImageViewer(EMediaImageViewerPosition InPosition)
```

AST · строки 255–258

```
257 Вызывает SetImageViewer(InPosition, FNullImageViewer::GetNullImageViewer())
```

<a id="sym-460669"></a>

## UE::MediaViewer::Private::SMediaViewer::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 260 · function

```
void UE::MediaViewer::Private::SMediaViewer::BindCommands()
```

AST · строки 260–346

```
262 Объявляет — const FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
264 Вызывает CommandList->MapAction( Commands.ToggleOverlay, FExecuteAction::CreateSP(this, &SMediaViewer::ToggleOverlays), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SMediaViewer::AreOverlaysEnabled) )
271 Вызывает CommandList->MapAction( Commands.ToggleLockedTransform, FExecuteAction::CreateSP(this, &SMediaViewer::ToggleLockedTransform), FCanExecuteAction::CreateSP(this, &SMediaViewer::IsShowingBothImageViewers), FGetActionCheckState::CreateSP(this, &SMediaViewer::AreLockedTransformEnabled) )
278 Вызывает CommandList->MapAction( Commands.SecondImageOpacityMinus, FExecuteAction::CreateSP(this, &SMediaViewer::AdjustSecondImageOpacity, -10.f), FCanExecuteAction::CreateSP(this, &SMediaViewer::IsShowingBothImageViewers) )
284 Вызывает CommandList->MapAction( Commands.SecondImageOpacityPlus, FExecuteAction::CreateSP(this, &SMediaViewer::AdjustSecondImageOpacity, 10.f), FCanExecuteAction::CreateSP(this, &SMediaViewer::IsShowingBothImageViewers) )
290 Вызывает CommandList->MapAction( Commands.SwapAB, FExecuteAction::CreateSP(this, &SMediaViewer::SwapABImageViewers), FCanExecuteAction::CreateSP(this, &SMediaViewer::IsShowingBothImageViewers) )
296 Вызывает CommandList->MapAction(Commands.ResetAllTransforms, FExecuteAction::CreateSP(this, &SMediaViewer::ResetTransformToAll))
298 Вызывает CommandList->MapAction( Commands.Snapshot, FExecuteAction::CreateSP(this, &SMediaViewer::TakeSnapshot), FCanExecuteAction::CreateSP(this, &SMediaViewer::CanTakeSnapshot) )
304 Вызывает CommandList->MapAction(Commands.OpenNewTab, FExecuteAction::CreateSP(this, &SMediaViewer::OpenNewTab))
306 Вызывает CommandList->MapAction( Commands.MirrorHorizonal, FExecuteAction::CreateSP(this, &SMediaViewer::Mirror, EMediaImageMirrorPlane::Horizontal) )
311 Вызывает CommandList->MapAction( Commands.MirrorVertical, FExecuteAction::CreateSP(this, &SMediaViewer::Mirror, EMediaImageMirrorPlane::Vertical) )
316 Вызывает CommandList->MapAction( Commands.MirrorDepth, FExecuteAction::CreateSP(this, &SMediaViewer::Mirror, EMediaImageMirrorPlane::Depth) )
321 Объявляет — auto BindBookmark = [this](const TSharedPtr<FUICommandInfo>& InOpenCommand, const TSharedPtr<FUICommandInfo>& InSaveCommand, int32 InIndex) { CommandList->MapAction( InOpenCommand, FExecuteAction::CreateSP(this, &SMediaViewer::OpenBookmark, InIndex), FCanExecuteAction::CreateSP(this, &SMediaViewer::CanOpenBookmark, InIndex) ); CommandList->MapAction( InSaveCommand, FExecuteAction::CreateSP(this, &SMediaViewer::SaveBookmark, InIndex), FCanExecuteAction::CreateSP(this, &SMediaViewer::CanSaveBookmark) ); };
336 Вызывает BindBookmark(Commands.OpenBookmark1, Commands.SaveBookmark1, 0)
337 Вызывает BindBookmark(Commands.OpenBookmark2, Commands.SaveBookmark2, 1)
338 Вызывает BindBookmark(Commands.OpenBookmark3, Commands.SaveBookmark3, 2)
339 Вызывает BindBookmark(Commands.OpenBookmark4, Commands.SaveBookmark4, 3)
340 Вызывает BindBookmark(Commands.OpenBookmark5, Commands.SaveBookmark5, 4)
341 Вызывает BindBookmark(Commands.OpenBookmark6, Commands.SaveBookmark6, 5)
342 Вызывает BindBookmark(Commands.OpenBookmark7, Commands.SaveBookmark7, 6)
343 Вызывает BindBookmark(Commands.OpenBookmark8, Commands.SaveBookmark8, 7)
344 Вызывает BindBookmark(Commands.OpenBookmark9, Commands.SaveBookmark9, 8)
345 Вызывает BindBookmark(Commands.OpenBookmark10, Commands.SaveBookmark10, 9)
```

<a id="sym-460670"></a>

## UE::MediaViewer::Private::SMediaViewer::BindCommands::__anona3ae352d0202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 322 · function

```
UE::MediaViewer::Private::SMediaViewer::BindCommands::__anona3ae352d0202(const TSharedPtr<FUICommandInfo>& InOpenCommand, const TSharedPtr<FUICommandInfo>& InSaveCommand, int32 InIndex)
```

Лямбда AST · строки 322–334

```
321 Захват лямбды — [this]
323 Вызывает CommandList->MapAction( InOpenCommand, FExecuteAction::CreateSP(this, &SMediaViewer::OpenBookmark, InIndex), FCanExecuteAction::CreateSP(this, &SMediaViewer::CanOpenBookmark, InIndex) )
329 Вызывает CommandList->MapAction( InSaveCommand, FExecuteAction::CreateSP(this, &SMediaViewer::SaveBookmark, InIndex), FCanExecuteAction::CreateSP(this, &SMediaViewer::CanSaveBookmark) )
```

<a id="sym-460671"></a>

## UE::MediaViewer::Private::SMediaViewer::IsShowingBothImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 348 · function

```
bool UE::MediaViewer::Private::SMediaViewer::IsShowingBothImageViewers() const
```

Результат определяет оператор == для левого операнда ActiveView и правого операнда EMediaImageViewerActivePosition::Both.

AST · строки 348–351

```
350 Возвращает ActiveView == EMediaImageViewerActivePosition::Both
```

<a id="sym-460672"></a>

## UE::MediaViewer::Private::SMediaViewer::SwapABImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 353 · function

```
void UE::MediaViewer::Private::SMediaViewer::SwapABImageViewers()
```

AST · строки 353–364

```
355 Объявляет — TSharedPtr<FMediaImageViewer> OldSecond = ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)];
356 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)] значение ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)]
357 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)] значение OldSecond
359 Объявляет — const FVector OldOffset = ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)]->GetPaintSettings().Offset;
360 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::First)]->GetPaintSettings().Offset значение ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)]->GetPaintSettings().Offset
361 Записывает в ImageViewers[static_cast<int32>(EMediaImageViewerPosition::Second)]->GetPaintSettings().Offset значение OldOffset
363 Вызывает InvalidateView()
```

<a id="sym-460673"></a>

## UE::MediaViewer::Private::SMediaViewer::SetSingleView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 366 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetSingleView()
```

AST · строки 366–376

```
368 Если (ActiveView == EMediaImageViewerActivePosition::Single)
370   Завершает вызов без значения
373 Записывает в RequestedView значение EMediaImageViewerActivePosition::Single
375 Вызывает InvalidateView()
```

<a id="sym-460674"></a>

## UE::MediaViewer::Private::SMediaViewer::SetABView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 378 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetABView()
```

AST · строки 378–388

```
380 Если (ActiveView == EMediaImageViewerActivePosition::Both)
382   Завершает вызов без значения
385 Записывает в RequestedView значение EMediaImageViewerActivePosition::Both
387 Вызывает InvalidateView()
```

<a id="sym-460675"></a>

## UE::MediaViewer::Private::SMediaViewer::SetABOrientation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 390 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetABOrientation(EOrientation InOrientation)
```

AST · строки 390–401

```
392 Если (MediaViewerSettings.ABOrientation == InOrientation && ActiveView == EMediaImageViewerActivePosition::Both)
395   Завершает вызов без значения
398 Записывает в MediaViewerSettings.ABOrientation значение InOrientation
399 Записывает в RequestedView значение EMediaImageViewerActivePosition::Both
400 Вызывает InvalidateView()
```

<a id="sym-460676"></a>

## UE::MediaViewer::Private::SMediaViewer::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 403 · function

```
void UE::MediaViewer::Private::SMediaViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 403–449

```
405 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
407 Объявляет — const FVector2D ScreenSpacePosition = FSlateApplication::Get().GetCursorPos();
408 Объявляет — const FVector2D LocalPosition = AllottedGeometry.AbsoluteToLocal(ScreenSpacePosition);
410 Объявляет — bool bNewLocation = (CursorLocalPosition - LocalPosition).IsNearlyZero() == false;
412 Если (bNewLocation)
414   Записывает в CursorLocalPosition значение LocalPosition
417 Объявляет — constexpr int32 TickCheckValue = 2;
418 Объявляет — constexpr int32 TickStopCheckValue = 3;
420 Если (TickCount < TickStopCheckValue)
422   Операция — ++TickCount
424   Если (TickCount == TickCheckValue)
426     Вызывает CheckLastOpenedState()
430 Если (bInvalidated)
432   Вызывает CreateView()
433   Завершает вызов без значения
436 Объявляет — const TOptional<FVector2D> UpdatedMousePosition = bNewLocation ? LocalPosition : TOptional<FVector2D>();
440 Если (TSharedPtr<SMediaImageViewerOverlay> FirstOverlay = GetOverlay(EMediaImageViewerPosition::First))
442   Вызывает FirstOverlay->UpdateMouse(UpdatedMousePosition)
445 Если (TSharedPtr<SMediaImageViewerOverlay> SecondOverlay = GetOverlay(EMediaImageViewerPosition::Second))
447   Вызывает SecondOverlay->UpdateMouse(UpdatedMousePosition)
```

<a id="sym-460677"></a>

## UE::MediaViewer::Private::SMediaViewer::OnPaint

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 451 · function

```
int32 UE::MediaViewer::Private::SMediaViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & InOutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 451–604

```
454 Объявляет — const FSlateLayoutTransform ViewerTransform = FSlateLayoutTransform(ViewerPosition);
455 Объявляет — const FPaintGeometry ViewerPaintGeometry = InAllottedGeometry.ToPaintGeometry(ViewerSize, ViewerTransform);
457 Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InLayerId, ViewerPaintGeometry, &BackgroundColorBrush, ESlateDrawEffect::NoPixelSnapping, MediaViewerSettings.ClearColor )
466 Операция — ++InLayerId
468 Если (UTexture* BackgroundTexture = MediaViewerSettings.Texture.LoadSynchronous())
470   Вызывает BackgroundTextureBrush.SetResourceObject(BackgroundTexture)
471   Записывает в BackgroundTextureBrush.ImageSize.X значение BackgroundTexture->GetSurfaceWidth()
472   Записывает в BackgroundTextureBrush.ImageSize.Y значение BackgroundTexture->GetSurfaceHeight()
474   Объявляет — const FVector2D ImageSize = BackgroundTextureBrush.ImageSize * MediaViewerSettings.Scale;
476   Объявляет — TArray<FSlateVertex> Verts;
477   Вызывает Verts.Reserve(4)
479   Объявляет — FSlateVertex BaseVert;
480   Записывает в BaseVert.Color значение FColor::White
481   Записывает в BaseVert.SecondaryColor значение FColor::White
482   Записывает в BaseVert.Position[0] значение ViewerPosition.X
483   Записывает в BaseVert.Position[1] значение ViewerPosition.Y
484   Записывает в BaseVert.TexCoords[0] значение 0.f
485   Записывает в BaseVert.TexCoords[1] значение 0.f
486   Записывает в BaseVert.TexCoords[2] значение 1.f
487   Записывает в BaseVert.TexCoords[3] значение 1.f
489   Объявляет — FSlateVertex& TopLeft = Verts.Add_GetRef(BaseVert);
491   Объявляет — FSlateVertex& TopRight = Verts.Add_GetRef(BaseVert);
492   Записывает в TopRight.TexCoords[0] значение 1.f
494   Объявляет — FSlateVertex& BottomLeft = Verts.Add_GetRef(BaseVert);
495   Записывает в BottomLeft.TexCoords[1] значение 1.f
497   Объявляет — FSlateVertex& BottomRight = Verts.Add_GetRef(BaseVert);
498   Записывает в BottomRight.TexCoords[0] значение 1.f
499   Записывает в BottomRight.TexCoords[1] значение 1.f
501   Цикл — for (int32 Index = 0; Index < Verts.Num(); ++Index)
503     Записывает в Verts[Index].MaterialTexCoords[0] значение Verts[Index].TexCoords[0]
504     Записывает в Verts[Index].MaterialTexCoords[1] значение Verts[Index].TexCoords[1]
507   Объявляет — TArray<SlateIndex> Indices = {0, 2, 3, 0, 3, 1};
509   Объявляет — FVector2D Offset = MediaViewerSettings.Offset;
510   Записывает в Offset.X значение FMath::Fmod(Offset.X, BackgroundTextureBrush.ImageSize.X)
511   Записывает в Offset.Y значение FMath::Fmod(Offset.Y, BackgroundTextureBrush.ImageSize.Y)
513   Объявляет — FVector2D Start = FVector2D::ZeroVector;
514   Записывает в Start.X значение (Offset.X > 0) ? (-BackgroundTextureBrush.ImageSize.X + Offset.X) : Offset.X
515   Записывает в Start.Y значение (Offset.Y > 0) ? (-BackgroundTextureBrush.ImageSize.Y + Offset.Y) : Offset.Y
517   Цикл — for (float X = Start.X; X < ViewerSize.X; X += ImageSize.X)
519     Цикл — for (float Y = Start.Y; Y < ViewerSize.Y; Y += ImageSize.Y)
521       Записывает в TopLeft.Position.X значение BaseVert.Position.X + X
522       Записывает в TopLeft.Position.Y значение BaseVert.Position.Y + Y
524       Записывает в TopRight.Position.X значение BaseVert.Position.X + X + ImageSize.X
525       Записывает в TopRight.Position.Y значение BaseVert.Position.Y + Y
527       Записывает в BottomLeft.Position.X значение BaseVert.Position.X + X
528       Записывает в BottomLeft.Position.Y значение BaseVert.Position.Y + Y + ImageSize.Y
530       Записывает в BottomRight.Position.X значение BaseVert.Position.X + X + ImageSize.X
531       Записывает в BottomRight.Position.Y значение BaseVert.Position.Y + Y + ImageSize.Y
533       Вызывает FSlateDrawElement::MakeCustomVerts( InOutDrawElements, InLayerId, BackgroundTextureBrush.GetRenderingResource(), Verts, Indices, nullptr, 0, 0, ESlateDrawEffect::NoPixelSnapping )
547   Операция — ++InLayerId
550 Объявляет — FFloatRange UVRange = FFloatRange(0.f, 1.f);
552 Объявляет — FMediaImageSlatePaintParams PaintParams = { InArgs, InAllottedGeometry, InMyCullingRect, InWidgetStyle, bInParentEnabled, UVRange, GetDPIScale(), MediaViewerSettings.ABOrientation, ViewerSize, ViewerPosition, 1.f, InLayerId, InOutDrawElements };
568 Объявляет — const float ABSplitterLocation = MediaViewerSettings.ABSplitterLocation / 100.f;
569 Объявляет — const float SecondImageOpacity = MediaViewerSettings.SecondImageOpacity / 100.f;
571 Выбор ветви — switch (ActiveView)
573   Ветка EMediaImageViewerActivePosition::Single
574     Вызывает GetImageViewer(EMediaImageViewerPosition::First)->Paint(PaintParams)
575     Выходит из ближайшего цикла или switch — break;
577   Ветка EMediaImageViewerActivePosition::Both
578     Вызывает UVRange.SetLowerBound(0.f)
579     Вызывает UVRange.SetUpperBound(1.f)
580     Вызывает GetImageViewer(EMediaImageViewerPosition::First)->Paint(PaintParams)
582     Если (!FMath::IsNearlyZero(ABSplitterLocation - 1.f))
584       Вызывает UVRange.SetLowerBound(ABSplitterLocation)
585       Вызывает UVRange.SetUpperBound(1.f)
586       Записывает в PaintParams.ImageOpacity значение SecondImageOpacity
587       Вызывает GetImageViewer(EMediaImageViewerPosition::Second)->Paint(PaintParams)
589     Выходит из ближайшего цикла или switch — break;
592 Объявляет — const int32 NewLayerId = SCompoundWidget::OnPaint(InArgs, InAllottedGeometry, InMyCullingRect, InOutDrawElements, PaintParams.LayerId, InWidgetStyle, bInParentEnabled);
595 Если (ContentSlot)
599   Записывает в ViewerPosition значение (ContentSlot->GetWidget()->GetTickSpaceGeometry().GetAbsolutePosition() - GetTickSpaceGeometry().GetAbsolutePosition()) / InAllottedGeometry.Scale
600   Записывает в ViewerSize значение ContentSlot->GetWidget()->GetTickSpaceGeometry().GetAbsoluteSize() / InAllottedGeometry.Scale
603 Возвращает NewLayerId
```

<a id="sym-460678"></a>

## UE::MediaViewer::Private::SMediaViewer::OnKeyDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 606 · function

```
FReply UE::MediaViewer::Private::SMediaViewer::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 606–614

```
608 Если (CommandList->ProcessCommandBindings(InKeyEvent))
610   Возвращает FReply::Handled()
613 Возвращает SCompoundWidget::OnKeyDown(InMyGeometry, InKeyEvent)
```

<a id="sym-460679"></a>

## UE::MediaViewer::Private::SMediaViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 616 · function

```
void UE::MediaViewer::Private::SMediaViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 616–622

```
618 Вызывает InCollector.AddPropertyReferencesWithStructARO( FMediaViewerSettings::StaticStruct(), &MediaViewerSettings )
```

<a id="sym-460680"></a>

## UE::MediaViewer::Private::SMediaViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 624 · function

```
FString UE::MediaViewer::Private::SMediaViewer::GetReferencerName() const
```

AST · строки 624–628

```
626 Объявляет — static const FString ReferencerName = TEXT("SMediaViewer");
627 Возвращает ReferencerName
```

<a id="sym-460681"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 630 · function

```
void UE::MediaViewer::Private::SMediaViewer::CreateDelegates()
```

AST · строки 630–671

```
632 Записывает в Delegates значение MakeShared<FMediaViewerDelegates>()
635 Вызывает Delegates->SetSingleView.BindSP(this, &SMediaViewer::SetSingleView)
636 Вызывает Delegates->SetABView.BindSP(this, &SMediaViewer::SetABView)
637 Вызывает Delegates->GetABOrientation.BindSPLambda(this, [this] { return MediaViewerSettings.ABOrientation; })
638 Вызывает Delegates->SetABOrientation.BindSP(this, &SMediaViewer::SetABOrientation)
639 Вызывает Delegates->GetActiveView.BindSPLambda(this, [this] { return ActiveView; })
640 Вызывает Delegates->GetSettings.BindSPLambda(this, [this]{ return &MediaViewerSettings; })
641 Вызывает Delegates->AreTransformsLocked.BindSPLambda(this, [this] { return MediaViewerSettings.bAreTransformsLocked; })
642 Вызывает Delegates->ToggleLockedTransform.BindSPLambda(this, [this] { MediaViewerSettings.bAreTransformsLocked = !MediaViewerSettings.bAreTransformsLocked; })
643 Вызывает Delegates->GetViewerSize.BindSPLambda(this, [this] { return FIntPoint(ViewerSize.X, ViewerSize.Y); })
644 Вызывает Delegates->GetViewerPosition.BindSPLambda(this, [this] { return FIntPoint(ViewerPosition.X, ViewerPosition.Y); })
645 Вызывает Delegates->SwapAB.BindSP(this, &SMediaViewer::SwapABImageViewers)
646 Вызывает Delegates->GetCursorLocation.BindSP(this, &SMediaViewer::GetLocalCursorPosition)
647 Вызывает Delegates->AddOffsetToAll.BindSP(this, &SMediaViewer::AddOffsetToAll)
648 Вызывает Delegates->AddRotationToAll.BindSP(this, &SMediaViewer::AddRotationToAll)
649 Вызывает Delegates->MultiplyScaleToAll.BindSP(this, &SMediaViewer::MultiplyScaleToAll)
650 Вызывает Delegates->MultiplyScaleAroundCursorToAll.BindSP(this, &SMediaViewer::MultiplyScaleAroundCursorToAll)
651 Вызывает Delegates->SetTransformToAll.BindSP(this, &SMediaViewer::SetTransformToAll)
652 Вызывает Delegates->ResetTransformToAll.BindSP(this, &SMediaViewer::ResetTransformToAll)
653 Вызывает Delegates->MirrorAll.BindSP(this, &SMediaViewer::MirrorAll)
654 Вызывает Delegates->GetSecondImageViewerOpacity.BindSPLambda(this, [this] { return MediaViewerSettings.SecondImageOpacity; })
655 Вызывает Delegates->SetSecondImageViewerOpacity.BindSPLambda(this, [this](float InValue) { MediaViewerSettings.SecondImageOpacity = InValue; })
656 Вызывает Delegates->GetABSplitterLocation.BindSPLambda(this, [this] { return MediaViewerSettings.ABSplitterLocation; })
657 Вызывает Delegates->SetABSplitterLocation.BindSPLambda(this, [this](float InValue) { OnABResized(InValue * 0.01f); })
658 Вызывает Delegates->GetLibrary.BindSPLambda(this, [this] { return Library->GetLibrary(); })
659 Вызывает Delegates->RefreshView.BindSPLambda(this, [this] { InvalidateView(); })
660 Вызывает Delegates->GetCommandList.BindSPLambda(this, [this] { return CommandList; })
661 Вызывает Delegates->IsOverViewer.BindSPLambda(this, [this] { return IsHovered(); })
664 Вызывает Delegates->GetImageViewer.BindSP(this, &SMediaViewer::GetImageViewer)
665 Вызывает Delegates->SetImageViewer.BindSP(this, &SMediaViewer::SetImageViewer)
666 Вызывает Delegates->ClearImageViewer.BindSP(this, &SMediaViewer::ClearImageViewer)
667 Вызывает Delegates->GetPixelCoordinates.BindSP(this, &SMediaViewer::GetPixelCoordinates)
668 Вызывает Delegates->IsOverImage.BindSP(this, &SMediaViewer::IsOverImage)
669 Вызывает Delegates->CopyTransformToAll.BindSP(this, &SMediaViewer::CopyTransformToAll)
670 Вызывает Delegates->GetCommandListForPosition.BindSP(this, &SMediaViewer::GetOverlayCommandList)
```

<a id="sym-460682"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 637 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0302
```

Лямбда AST · строки 637–637

```
637 Захват лямбды — [this]
637 Возвращает MediaViewerSettings.ABOrientation
```

<a id="sym-460683"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 639 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0402
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — [this]
639 Возвращает ActiveView
```

<a id="sym-460684"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0502

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 640 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0502
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — [this]
640 Возвращает &MediaViewerSettings
```

<a id="sym-460685"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0602

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 641 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0602
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [this]
641 Возвращает MediaViewerSettings.bAreTransformsLocked
```

<a id="sym-460686"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0702

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 642 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0702
```

Лямбда AST · строки 642–642

```
642 Захват лямбды — [this]
642 Записывает в MediaViewerSettings.bAreTransformsLocked значение !MediaViewerSettings.bAreTransformsLocked
```

<a id="sym-460687"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0802

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 643 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0802
```

Лямбда AST · строки 643–643

```
643 Захват лямбды — [this]
643 Возвращает FIntPoint(ViewerSize.X, ViewerSize.Y)
```

<a id="sym-460688"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0902

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 644 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0902
```

Лямбда AST · строки 644–644

```
644 Захват лямбды — [this]
644 Возвращает FIntPoint(ViewerPosition.X, ViewerPosition.Y)
```

<a id="sym-460689"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0a02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 654 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0a02
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [this]
654 Возвращает MediaViewerSettings.SecondImageOpacity
```

<a id="sym-460690"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0b02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 655 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0b02(float InValue)
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [this]
655 Записывает в MediaViewerSettings.SecondImageOpacity значение InValue
```

<a id="sym-460691"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0c02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 656 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0c02
```

Лямбда AST · строки 656–656

```
656 Захват лямбды — [this]
656 Возвращает MediaViewerSettings.ABSplitterLocation
```

<a id="sym-460692"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0d02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 657 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0d02(float InValue)
```

Лямбда AST · строки 657–657

```
657 Захват лямбды — [this]
657 Вызывает OnABResized(InValue * 0.01f)
```

<a id="sym-460693"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0e02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 658 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0e02
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [this]
658 Возвращает Library->GetLibrary()
```

<a id="sym-460694"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0f02

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 659 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d0f02
```

Лямбда AST · строки 659–659

```
659 Захват лямбды — [this]
659 Вызывает InvalidateView()
```

<a id="sym-460695"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d1002

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 660 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d1002
```

Лямбда AST · строки 660–660

```
660 Захват лямбды — [this]
660 Возвращает CommandList
```

<a id="sym-460696"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d1102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 661 · function

```
UE::MediaViewer::Private::SMediaViewer::CreateDelegates::__anona3ae352d1102
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [this]
661 Возвращает IsHovered()
```

<a id="sym-460697"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 673 · function

```
TSharedRef<SMediaImageViewerOverlay> UE::MediaViewer::Private::SMediaViewer::CreateOverlay(EMediaImageViewerPosition InPosition,bool bInComparisonView)
```

AST · строки 673–687

```
675 Объявляет — bool bScaleToFitImage = false;
676 Объявляет — const int32 Index = static_cast<int32>(InPosition);
678 Если (ScaleToFit[Index])
680   Записывает в bScaleToFitImage значение true
681   Записывает в ScaleToFit[Index] значение false
684 Возвращает SNew(SMediaImageViewerOverlay, InPosition, Delegates.ToSharedRef()) .bComparisonView(bInComparisonView) .bScaleToFit(bScaleToFitImage)
```

<a id="sym-460698"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 689 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewer::CreateToolbar()
```

AST · строки 689–701

```
691 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FStyleColors::Panel.GetSpecifiedColor()) ] + SOverlay::Slot() [ SNew(SMediaViewerToolbar, Delegates.ToSharedRef()) ]
```

<a id="sym-460699"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 703 · function

```
void UE::MediaViewer::Private::SMediaViewer::CreateView()
```

AST · строки 703–724

```
705 Записывает в ActiveView значение RequestedView
707 Выбор ветви — switch (ActiveView)
709   Ветка EMediaImageViewerActivePosition::Single
710     Вызывает CreateSingleView(EMediaImageViewerPosition::First)
711     Выходит из ближайшего цикла или switch — break;
713   Ветка EMediaImageViewerActivePosition::Both
714     Вызывает CreateABView()
715     Выходит из ближайшего цикла или switch — break;
718 Если (MediaViewerArgs.bShowToolbar)
720   Вызывает ToolbarSlot->AttachWidget(CreateToolbar())
723 Записывает в bInvalidated значение false
```

<a id="sym-460700"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateSingleView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 726 · function

```
void UE::MediaViewer::Private::SMediaViewer::CreateSingleView(EMediaImageViewerPosition InPosition)
```

AST · строки 726–734

```
728 Объявляет — TSharedRef<SMediaImageViewerOverlay> Overlay = CreateOverlay(InPosition, /* Show Panel Name */ false);
731 Вызывает ContentSlot->AttachWidget(Overlay)
733 Вызывает Overlay->PostConstruct()
```

<a id="sym-460701"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateABView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 736 · function

```
void UE::MediaViewer::Private::SMediaViewer::CreateABView()
```

AST · строки 736–771

```
738 Записывает в MediaViewerSettings.ABSplitterLocation значение 50.f
740 Объявляет — TSharedRef<SMediaImageViewerOverlay> First = CreateOverlay(EMediaImageViewerPosition::First, /* Show Panel Name */ true);
741 Объявляет — TSharedRef<SMediaImageViewerOverlay> Second = CreateOverlay(EMediaImageViewerPosition::Second, /* Show Panel Name */ true);
743 Вызывает ContentSlot->AttachWidget( SNew(SSplitter) .Orientation(MediaViewerSettings.ABOrientation) .PhysicalSplitterHandleSize(3.f) .HitDetectionSplitterHandleSize(3.f) + SSplitter::Slot() .Value(0.5f) .MinSize(10.f) .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .OnSlotResized(this, &SMediaViewer::OnABResized) [ First ] + SSplitter::Slot() .Value(0.5f) .MinSize(10.f) .Resizable(true) .SizeRule(SSplitter::FractionOfParent) [ Second ] )
769 Вызывает First->PostConstruct()
770 Вызывает Second->PostConstruct()
```

<a id="sym-460702"></a>

## UE::MediaViewer::Private::SMediaViewer::GetOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 773 · function

```
TSharedPtr<SMediaImageViewerOverlay> UE::MediaViewer::Private::SMediaViewer::GetOverlay(EMediaImageViewerPosition InPosition) const
```

AST · строки 773–800

```
775 Объявляет — TSharedRef<SWidget> ContentWidget = ContentSlot->GetWidget();
777 Выбор ветви — switch (ActiveView)
779   Ветка EMediaImageViewerActivePosition::Single
780     Если (InPosition == EMediaImageViewerPosition::First)
782       Возвращает StaticCastSharedRef<SMediaImageViewerOverlay>(ContentWidget)
784     Выходит из ближайшего цикла или switch — break;
786   Ветка EMediaImageViewerActivePosition::Both
788     Объявляет — TSharedRef<SSplitter> Splitter = StaticCastSharedRef<SSplitter>(ContentSlot->GetWidget());
790     Если (Splitter->NumSlots() == static_cast<int32>(EMediaImageViewerPosition::COUNT))
792       Возвращает StaticCastSharedRef<SMediaImageViewerOverlay>( Splitter->SlotAt(static_cast<int32>(InPosition)).GetWidget() )
799 Возвращает nullptr
```

<a id="sym-460703"></a>

## UE::MediaViewer::Private::SMediaViewer::GetDPIScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 802 · function

```
float UE::MediaViewer::Private::SMediaViewer::GetDPIScale() const
```

AST · строки 802–813

```
804 Если (const TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)))
806   Если (TopLevelWindow.IsValid())
808     Возвращает TopLevelWindow->GetDPIScaleFactor()
812 Возвращает 1.0f
```

<a id="sym-460704"></a>

## UE::MediaViewer::Private::SMediaViewer::OnABResized

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 815 · function

```
void UE::MediaViewer::Private::SMediaViewer::OnABResized(float InSize)
```

AST · строки 815–831

```
817 Если (ActiveView != EMediaImageViewerActivePosition::Single)
819   Если (TSharedPtr<SMediaImageViewerOverlay> FirstOverlay = GetOverlay(EMediaImageViewerPosition::First))
821     Вызывает StaticCastSharedRef<SSplitter>(ContentSlot->GetWidget())->SlotAt(0).SetSizeValue(InSize)
824   Если (TSharedPtr<SMediaImageViewerOverlay> FirstOverlay = GetOverlay(EMediaImageViewerPosition::Second))
826     Вызывает StaticCastSharedRef<SSplitter>(ContentSlot->GetWidget())->SlotAt(1).SetSizeValue(1.f - InSize)
830 Записывает в MediaViewerSettings.ABSplitterLocation значение InSize * 100.f
```

<a id="sym-460705"></a>

## UE::MediaViewer::Private::SMediaViewer::GetHoveredImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 833 · function

```
EMediaImageViewerPosition UE::MediaViewer::Private::SMediaViewer::GetHoveredImageViewer() const
```

AST · строки 833–850

```
835 Объявляет — const float ABSplitterLocation = MediaViewerSettings.ABSplitterLocation / 100.f;
837 Выбор ветви — switch (MediaViewerSettings.ABOrientation)
839   Ветка default
840   Ветка Orient_Horizontal
841     Возвращает (ABSplitterLocation * GetTickSpaceGeometry().GetLocalSize().X) < CursorLocalPosition.X ? EMediaImageViewerPosition::First : EMediaImageViewerPosition::Second
845   Ветка Orient_Vertical
846     Возвращает (ABSplitterLocation * GetTickSpaceGeometry().GetLocalSize().Y) < CursorLocalPosition.Y ? EMediaImageViewerPosition::First : EMediaImageViewerPosition::Second
```

<a id="sym-460706"></a>

## UE::MediaViewer::Private::SMediaViewer::GetLocalCursorPosition

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 852 · function

```
FVector2D UE::MediaViewer::Private::SMediaViewer::GetLocalCursorPosition() const
```

AST · строки 852–855

```
854 Возвращает CursorLocalPosition
```

<a id="sym-460707"></a>

## UE::MediaViewer::Private::SMediaViewer::GetDelegates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 857 · function

```
TSharedRef<FMediaViewerDelegates> UE::MediaViewer::Private::SMediaViewer::GetDelegates() const
```

Возвращает результат Delegates.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает Delegates.ToSharedRef()
```

<a id="sym-460708"></a>

## UE::MediaViewer::Private::SMediaViewer::GetState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 862 · function

```
FMediaViewerState UE::MediaViewer::Private::SMediaViewer::GetState() const
```

AST · строки 862–893

```
864 Объявляет — FMediaViewerState State;
865 Записывает в State.ViewerSettings значение MediaViewerSettings
866 Записывает в State.ActiveView значение ActiveView
868 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
870   Объявляет — bool bAdded = false;
872   Если (ImageViewers[Index].IsValid())
874     Если (TSharedPtr<FMediaViewerLibraryItem> LibraryItem = ImageViewers[Index]->CreateLibraryItem())
876       Вызывает State.Images.Add({ LibraryItem->GetItemType(), LibraryItem->GetStringValue(), ImageViewers[Index]->GetPanelSettings(), ImageViewers[Index]->GetPaintSettings() })
882       Записывает в bAdded значение true
886   Если (!bAdded)
888     Вызывает State.Images.Add({})
892 Возвращает State
```

<a id="sym-460709"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 895 · function

```
void UE::MediaViewer::Private::SMediaViewer::LoadState(const FMediaViewerState & InState)
```

AST · строки 895–939

```
897 Объявляет — TArray<TSharedPtr<FMediaViewerLibraryItem>> Items;
898 Вызывает Items.Reserve(InState.Images.Num())
899 Объявляет — bool bHasValidItem = false;
901 Цикл — for (int32 Index = 0; Index < InState.Images.Num(); ++Index)
903   Объявляет — TSharedPtr<FMediaViewerLibraryItem> Item = Library->GetLibrary()->FindItemByValue( InState.Images[Index].ImageType, InState.Images[Index].StringValue );
908   Вызывает Items.Add(Item)
910   Если (Item.IsValid())
912     Записывает в bHasValidItem значение true
916 Если (!bHasValidItem)
918   Завершает вызов без значения
921 Записывает в MediaViewerSettings значение InState.ViewerSettings
922 Записывает в RequestedView значение InState.ActiveView
924 Цикл — for (int32 Index = 0; Index < InState.Images.Num(); ++Index)
926   Если (Items[Index].IsValid())
928     Если (TSharedPtr<FMediaImageViewer> Viewer = Items[Index]->CreateImageViewer())
930       Записывает в ImageViewers[Index] значение Viewer.ToSharedRef()
931       Записывает в Viewer->GetPanelSettings() значение InState.Images[Index].PanelSettings
932       Записывает в Viewer->GetPaintSettings() значение InState.Images[Index].PaintSettings
933       Вызывает Viewer->InitBackgroundTexture()
938 Вызывает InvalidateView()
```

<a id="sym-460710"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 941 · function

```
void UE::MediaViewer::Private::SMediaViewer::SaveBookmark(int32 InIndex,bool bInSaveConfig)
```

AST · строки 941–950

```
943 Объявляет — UMediaViewerLibraryIni& Ini = UMediaViewerLibraryIni::Get();
944 Вызывает Ini.SetBookmark(InIndex, GetState())
946 Если (bInSaveConfig)
948   Вызывает Ini.SaveConfig()
```

<a id="sym-460711"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 952 · function

```
void UE::MediaViewer::Private::SMediaViewer::LoadBookmark(int32 InIndex)
```

AST · строки 952–962

```
954 Объявляет — TConstArrayView<FMediaViewerState> Bookmarks = UMediaViewerLibraryIni::Get().GetBookmarks();
956 Если (!Bookmarks.IsValidIndex(InIndex))
958   Завершает вызов без значения
961 Вызывает LoadState(Bookmarks[InIndex])
```

<a id="sym-460712"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 964 · function

```
void UE::MediaViewer::Private::SMediaViewer::SaveLastOpenedState(bool bInSaveConfig)
```

AST · строки 964–973

```
966 Объявляет — UMediaViewerLibraryIni& Ini = UMediaViewerLibraryIni::Get();
967 Вызывает Ini.SetLastOpenedState(GetState())
969 Если (bInSaveConfig)
971   Вызывает Ini.SaveConfig()
```

<a id="sym-460713"></a>

## UE::MediaViewer::Private::SMediaViewer::InvalidateView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 975 · function

```
void UE::MediaViewer::Private::SMediaViewer::InvalidateView()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 975–978

```
977 Записывает в bInvalidated значение true
```

<a id="sym-460714"></a>

## UE::MediaViewer::Private::SMediaViewer::IsImageViewerNull

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 980 · function

```
bool UE::MediaViewer::Private::SMediaViewer::IsImageViewerNull(EMediaImageViewerPosition InPosition) const
```

AST · строки 980–984

```
982 Возвращает !ImageViewers[static_cast<int32>(InPosition)].IsValid() || ImageViewers[static_cast<int32>(InPosition)]->GetInfo().Id == FNullImageViewer::GetNullImageViewer()->GetInfo().Id
```

<a id="sym-460715"></a>

## UE::MediaViewer::Private::SMediaViewer::AddOffsetToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 986 · function

```
void UE::MediaViewer::Private::SMediaViewer::AddOffsetToAll(const FVector & InOffset)
```

AST · строки 986–995

```
988 Перебор — for (const TSharedPtr<FMediaImageViewer>& ImageViewer : ImageViewers)
990   Если (ImageViewer.IsValid())
992     Обновляет ImageViewer->GetPaintSettings().Offset операцией += с InOffset
```

<a id="sym-460716"></a>

## UE::MediaViewer::Private::SMediaViewer::AddRotationToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 997 · function

```
void UE::MediaViewer::Private::SMediaViewer::AddRotationToAll(const FRotator & InRotation)
```

AST · строки 997–1006

```
999 Перебор — for (const TSharedPtr<FMediaImageViewer>& ImageViewer : ImageViewers)
1001   Если (ImageViewer.IsValid())
1003     Обновляет ImageViewer->GetPaintSettings().Rotation операцией += с InRotation
```

<a id="sym-460717"></a>

## UE::MediaViewer::Private::SMediaViewer::MultiplyScaleToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1008 · function

```
void UE::MediaViewer::Private::SMediaViewer::MultiplyScaleToAll(float InMultiple)
```

AST · строки 1008–1017

```
1010 Перебор — for (const TSharedPtr<FMediaImageViewer>& ImageViewer : ImageViewers)
1012   Если (ImageViewer.IsValid())
1014     Записывает в ImageViewer->GetPaintSettings().Scale значение FMath::Clamp(ImageViewer->GetPaintSettings().Scale * InMultiple, SMediaViewer::MinScale, SMediaViewer::MaxScale)
```

<a id="sym-460718"></a>

## UE::MediaViewer::Private::SMediaViewer::MultiplyScaleAroundCursorToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1019 · function

```
void UE::MediaViewer::Private::SMediaViewer::MultiplyScaleAroundCursorToAll(float InMultiple)
```

AST · строки 1019–1028

```
1021 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1023   Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(static_cast<EMediaImageViewerPosition>(Index)))
1025     Вызывает Overlay->MultiplyScaleAroundCursor(InMultiple)
```

<a id="sym-460719"></a>

## UE::MediaViewer::Private::SMediaViewer::SetTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1030 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetTransformToAll(const FVector & InOffset,const FRotator & InRotation,float InScale)
```

AST · строки 1030–1041

```
1032 Перебор — for (const TSharedPtr<FMediaImageViewer>& ImageViewer : ImageViewers)
1034   Если (ImageViewer.IsValid())
1036     Записывает в ImageViewer->GetPaintSettings().Offset значение InOffset
1037     Записывает в ImageViewer->GetPaintSettings().Rotation значение InRotation
1038     Записывает в ImageViewer->GetPaintSettings().Scale значение InScale
```

<a id="sym-460720"></a>

## UE::MediaViewer::Private::SMediaViewer::ResetTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1043 · function

```
void UE::MediaViewer::Private::SMediaViewer::ResetTransformToAll()
```

Передаёт управление SetTransformToAll с аргументами FVector::ZeroVector, FRotator::ZeroRotator, 1.f. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1046

```
1045 Вызывает SetTransformToAll(FVector::ZeroVector, FRotator::ZeroRotator, 1.f)
```

<a id="sym-460721"></a>

## UE::MediaViewer::Private::SMediaViewer::GetPixelCoordinates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1048 · function

```
FIntPoint UE::MediaViewer::Private::SMediaViewer::GetPixelCoordinates(EMediaImageViewerPosition InPosition) const
```

AST · строки 1048–1056

```
1050 Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(InPosition))
1052   Возвращает Overlay->GetImageViewerPixelCoordinates()
1055 Возвращает FIntPoint(-1, -1)
```

<a id="sym-460722"></a>

## UE::MediaViewer::Private::SMediaViewer::IsOverImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1058 · function

```
bool UE::MediaViewer::Private::SMediaViewer::IsOverImage(EMediaImageViewerPosition InPosition) const
```

AST · строки 1058–1066

```
1060 Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(InPosition))
1062   Возвращает Overlay->IsCursorOverImageViewer()
1065 Возвращает false
```

<a id="sym-460723"></a>

## UE::MediaViewer::Private::SMediaViewer::CopyTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1068 · function

```
void UE::MediaViewer::Private::SMediaViewer::CopyTransformToAll(EMediaImageViewerPosition InPosition) const
```

AST · строки 1068–1083

```
1070 Объявляет — const int32 SourceIndex = static_cast<int32>(InPosition);
1071 Объявляет — const FMediaImagePaintSettings& SourcePaintSettings = ImageViewers[SourceIndex]->GetPaintSettings();
1073 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1075   Если (Index != SourceIndex)
1077     Объявляет — FMediaImagePaintSettings& PaintSettings = ImageViewers[Index]->GetPaintSettings();
1078     Записывает в PaintSettings.Offset значение SourcePaintSettings.Offset
1079     Записывает в PaintSettings.Rotation значение SourcePaintSettings.Rotation
1080     Записывает в PaintSettings.Scale значение SourcePaintSettings.Scale
```

<a id="sym-460724"></a>

## UE::MediaViewer::Private::SMediaViewer::MirrorAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1085 · function

```
void UE::MediaViewer::Private::SMediaViewer::MirrorAll(EMediaImageMirrorPlane InPlane,bool bInSet)
```

AST · строки 1085–1091

```
1087 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1089   Вызывает ImageViewers[Index]->SetMirrored(InPlane, bInSet)
```

<a id="sym-460725"></a>

## UE::MediaViewer::Private::SMediaViewer::GetOverlayCommandList

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1093 · function

```
TSharedPtr<FUICommandList> UE::MediaViewer::Private::SMediaViewer::GetOverlayCommandList(EMediaImageViewerPosition InPosition) const
```

AST · строки 1093–1101

```
1095 Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(InPosition))
1097   Возвращает Overlay->GetCommandList()
1100 Возвращает nullptr
```

<a id="sym-460726"></a>

## UE::MediaViewer::Private::SMediaViewer::GetSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1103 · function

```
float UE::MediaViewer::Private::SMediaViewer::GetSecondImageOpacity() const
```

AST · строки 1103–1106

```
1105 Возвращает MediaViewerSettings.SecondImageOpacity
```

<a id="sym-460727"></a>

## UE::MediaViewer::Private::SMediaViewer::AdjustSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1108 · function

```
void UE::MediaViewer::Private::SMediaViewer::AdjustSecondImageOpacity(float InAdjustment)
```

AST · строки 1108–1111

```
1110 Вызывает SetSecondImageOpacity(GetSecondImageOpacity() + InAdjustment)
```

<a id="sym-460728"></a>

## UE::MediaViewer::Private::SMediaViewer::SetSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1113 · function

```
void UE::MediaViewer::Private::SMediaViewer::SetSecondImageOpacity(float InOpacity)
```

Выполняет присваивание MediaViewerSettings.SecondImageOpacity из InOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1113–1116

```
1115 Записывает в MediaViewerSettings.SecondImageOpacity значение InOpacity
```

<a id="sym-460729"></a>

## UE::MediaViewer::Private::SMediaViewer::AreOverlaysEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1118 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewer::AreOverlaysEnabled() const
```

AST · строки 1118–1132

```
1120 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1122   Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(static_cast<EMediaImageViewerPosition>(Index)))
1124     Если (Overlay->IsOverlayEnabled())
1126       Возвращает ECheckBoxState::Checked
1131 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-460730"></a>

## UE::MediaViewer::Private::SMediaViewer::ToggleOverlays

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1134 · function

```
void UE::MediaViewer::Private::SMediaViewer::ToggleOverlays()
```

AST · строки 1134–1143

```
1136 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1138   Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(static_cast<EMediaImageViewerPosition>(Index)))
1140     Вызывает Overlay->ToggleOverlay()
```

<a id="sym-460731"></a>

## UE::MediaViewer::Private::SMediaViewer::AreLockedTransformEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1145 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewer::AreLockedTransformEnabled() const
```

Выбирает возвращаемое выражение по условию MediaViewerSettings.bAreTransformsLocked. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1145–1150

```
1147 Возвращает MediaViewerSettings.bAreTransformsLocked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-460732"></a>

## UE::MediaViewer::Private::SMediaViewer::ToggleLockedTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1152 · function

```
void UE::MediaViewer::Private::SMediaViewer::ToggleLockedTransform()
```

AST · строки 1152–1155

```
1154 Записывает в MediaViewerSettings.bAreTransformsLocked значение !MediaViewerSettings.bAreTransformsLocked
```

<a id="sym-460733"></a>

## UE::MediaViewer::Private::SMediaViewer::CheckLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1157 · function

```
void UE::MediaViewer::Private::SMediaViewer::CheckLastOpenedState()
```

AST · строки 1157–1178

```
1159 Объявляет — const FGuid& NullImageId = FNullImageViewer::GetNullImageViewer()->GetInfo().Id;
1161 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1163   Если (ImageViewers[Index].IsValid() && ImageViewers[Index]->GetInfo().Id != NullImageId)
1165     Завершает вызов без значения
1169 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("LoadOldState", "Attempt to open previous images?") );
1174 Если (Result == EAppReturnType::Yes)
1176   Вызывает LoadLastOpenedState()
```

<a id="sym-460734"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1180 · function

```
void UE::MediaViewer::Private::SMediaViewer::LoadLastOpenedState()
```

AST · строки 1180–1190

```
1182 Объявляет — TOptional<FMediaViewerState> LastOpenedState = UMediaViewerLibraryIni::Get().GetLastOpenedState();
1184 Если (!LastOpenedState.IsSet())
1186   Завершает вызов без значения
1189 Вызывает LoadState(LastOpenedState.GetValue())
```

<a id="sym-460735"></a>

## UE::MediaViewer::Private::SMediaViewer::CanTakeSnapshot

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1192 · function

```
bool UE::MediaViewer::Private::SMediaViewer::CanTakeSnapshot() const
```

AST · строки 1192–1206

```
1194 Выбор ветви — switch (ActiveView)
1196   Ветка EMediaImageViewerActivePosition::Single
1197     Возвращает !IsImageViewerNull(EMediaImageViewerPosition::First)
1199   Ветка EMediaImageViewerActivePosition::Both
1200     Возвращает !IsImageViewerNull(EMediaImageViewerPosition::First) || !IsImageViewerNull(EMediaImageViewerPosition::Second)
1203   Ветка default
1204     Возвращает false
```

<a id="sym-460736"></a>

## UE::MediaViewer::Private::SMediaViewer::TakeSnapshot

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1208 · function

```
void UE::MediaViewer::Private::SMediaViewer::TakeSnapshot()
```

AST · строки 1208–1366

```
1210 Если (!ContentSlot)
1212   Завершает вызов без значения
1215 Если (IsImageViewerNull(EMediaImageViewerPosition::First) && IsImageViewerNull(EMediaImageViewerPosition::Second))
1218   Завершает вызов без значения
1221 Если (FMath::IsNearlyZero(ViewerSize.X) || FMath::IsNearlyZero(ViewerSize.Y))
1223   Завершает вызов без значения
1226 Объявляет — TStrongObjectPtr<UTextureRenderTarget2D> RenderTarget = TStrongObjectPtr<UTextureRenderTarget2D>(FMediaViewerUtils::CreateRenderTarget( FIntPoint( FMath::RoundToInt(ViewerSize.X), FMath::RoundToInt(ViewerSize.Y) ), /* Transparent */ true ));
1234 Если (!RenderTarget)
1236   Завершает вызов без значения
1240 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1241 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
1242 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : "/Game";
1244 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1245 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveSnapshotAs", "Save Snapshot As")
1246 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
1247 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
1248 Записывает в SaveAssetDialogConfig.DefaultAssetName значение LOCTEXT("MediaViewerSnapshot", "MediaViewerSnapshot").ToString()
1250 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1252   Если (TSharedPtr<FMediaImageViewer> ImageViewer = GetImageViewer(static_cast<EMediaImageViewerPosition>(Index)))
1254     Если (!ImageViewer->IsValid())
1256       Переходит к следующей итерации — continue;
1259     Обновляет SaveAssetDialogConfig.DefaultAssetName операцией += с TEXT("_")
1261     Объявляет — FString DisplayName = ImageViewer->GetInfo().DisplayName.ToString();
1263     Если (FPaths::FileExists(DisplayName))
1265       Записывает в DisplayName значение FPaths::GetCleanFilename(DisplayName)
1268     Обновляет SaveAssetDialogConfig.DefaultAssetName операцией += с UPackageTools::SanitizePackageName(DisplayName)
1272 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1273 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
1275 Если (SaveObjectPath.IsEmpty())
1277   Завершает вызов без значения
1280 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
1282 Объявляет — UCanvas* Canvas = NewObject<UCanvas>(GetTransientPackage());
1284 Объявляет — FCanvas RenderCanvas( RenderTargetResource, nullptr, FGameTime::CreateUndilated(0, 0), GEngine->GetDefaultWorldFeatureLevel() );
1291 Вызывает Canvas->Init(RenderTarget->SizeX, RenderTarget->SizeY, nullptr, &RenderCanvas)
1294 Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("CreateMediaViewerSnapshot", "CreateMediaViewerSnapshot: %s", RenderTarget->GetFName())
1296 Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
1302 Вызывает DrawImageViewers(Canvas)
1304 Вызывает RenderCanvas.Flush_GameThread()
1305 Записывает в Canvas->Canvas значение nullptr
1308 Вызывает RenderTarget->UpdateResourceImmediate(false)
1310 Вызывает ENQUEUE_RENDER_COMMAND(ResetSceneTextureExtentHistory)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->ResetSceneTextureExtentsHistory(); })
1317 Объявляет — const FString PackageName = FPaths::GetBaseFilename(*SaveObjectPath, false);
1318 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*SaveObjectPath, true);
1320 Объявляет — UTexture2D* Texture = RenderTarget->ConstructTexture2D(GetTransientPackage(), AssetName, RF_Public | RF_Standalone);
1322 Если (!Texture)
1324   Завершает вызов без значения
1327 Вызывает RenderTarget->ReleaseResource()
1330 Объявляет — UPackage* Package = CreatePackage(*PackageName);
1332 Если (!Package)
1334   Завершает вызов без значения
1337 Вызывает Texture->Rename(*AssetName, Package, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch | REN_NonTransactional)
1339 Вызывает FAssetRegistryModule::AssetCreated(Package)
1342 Объявляет — TSharedRef<FMediaViewerLibraryItem> SnapshotItem = MakeShared<FTexture2DImageViewer::FItem>( FText::FromString(AssetName), LOCTEXT("SnapshotTooltip", "Snapshot from Media Viewer"), /* Transient */ false, TNotNull<UTexture2D*>(Texture) );
1349 Объявляет — TSharedRef<IMediaViewerLibrary> LibraryActual = GetLibrary();
1350 Вызывает LibraryActual->AddItemToGroup(SnapshotItem, LibraryActual->GetSnapshotsGroupId())
1353 Объявляет — const FString HyperLinkText = FPaths::ConvertRelativePathToFull(SaveObjectPath);
1355 Объявляет — FNotificationInfo Info(LOCTEXT("SnapshotCreated", "Snapshot created."));
1357 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([](FString SourceFilePath) { FPlatformProcess::ExploreFolder(*(FPaths::GetPath(SourceFilePath))); }, HyperLinkText)
1362 Записывает в Info.HyperlinkText значение FText::FromString(HyperLinkText)
1363 Записывает в Info.ExpireDuration значение 3.0f
1365 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-460737"></a>

## UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1298 · function

```
UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1298–1300

```
1297 Захват лямбды — [RenderTargetResource]
1299 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-460738"></a>

## UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1312 · function

```
UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1312–1314

```
1311 Захват лямбды — [RenderTargetResource]
1313 Вызывает RenderTargetResource->ResetSceneTextureExtentsHistory()
```

<a id="sym-460739"></a>

## UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1358 · function

```
UE::MediaViewer::Private::SMediaViewer::TakeSnapshot::__anona3ae352d1402(FString SourceFilePath)
```

Лямбда AST · строки 1358–1360

```
1357 Захват лямбды — []
1359 Вызывает FPlatformProcess::ExploreFolder(*(FPaths::GetPath(SourceFilePath)))
```

<a id="sym-460740"></a>

## UE::MediaViewer::Private::SMediaViewer::DrawImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1368 · function

```
void UE::MediaViewer::Private::SMediaViewer::DrawImageViewers(UCanvas * InCanvas) const
```

AST · строки 1368–1420

```
1370 Если (UTexture* BackgroundTexture = MediaViewerSettings.Texture.LoadSynchronous())
1372   Объявляет — const float BackgroundWidth = BackgroundTexture->GetSurfaceWidth();
1373   Объявляет — const float BackgroundHeight = BackgroundTexture->GetSurfaceHeight();
1375   Вызывает InCanvas->DrawTile( BackgroundTexture, /* X */ 0, /* Y */ 0, /* XL */ BackgroundWidth, /* YL */ BackgroundHeight, /* U */ 0, /* V */ 0, /* UL */ static_cast<float>(InCanvas->SizeX) / BackgroundWidth, /* VL */ static_cast<float>(InCanvas->SizeY) / BackgroundHeight )
1388 Объявляет — FFloatRange UVRange = FFloatRange(0.f, 1.f);
1390 Объявляет — FMediaImageCanvasPaintParams PaintParams = { InCanvas, UVRange, MediaViewerSettings.ABOrientation, 1.f };
1397 Объявляет — const float ABSplitterLocation = MediaViewerSettings.ABSplitterLocation / 100.f;
1398 Объявляет — const float SecondImageOpacity = MediaViewerSettings.SecondImageOpacity / 100.f;
1400 Выбор ветви — switch (ActiveView)
1402   Ветка EMediaImageViewerActivePosition::Single
1403     Вызывает GetImageViewer(EMediaImageViewerPosition::First)->Paint(PaintParams)
1404     Выходит из ближайшего цикла или switch — break;
1406   Ветка EMediaImageViewerActivePosition::Both
1407     Вызывает UVRange.SetLowerBound(0.f)
1408     Вызывает UVRange.SetUpperBound(1.f)
1409     Вызывает GetImageViewer(EMediaImageViewerPosition::First)->Paint(PaintParams)
1411     Если (!FMath::IsNearlyZero(ABSplitterLocation - 1.f))
1413       Вызывает UVRange.SetLowerBound(ABSplitterLocation)
1414       Вызывает UVRange.SetUpperBound(1.f)
1415       Записывает в PaintParams.ImageOpacity значение SecondImageOpacity
1416       Вызывает GetImageViewer(EMediaImageViewerPosition::Second)->Paint(PaintParams)
1418     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460741"></a>

## UE::MediaViewer::Private::SMediaViewer::OpenNewTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1422 · function

```
void UE::MediaViewer::Private::SMediaViewer::OpenNewTab()
```

AST · строки 1422–1425

```
1424 Вызывает IMediaViewerModule::Get().OpenStandaloneTab()
```

<a id="sym-460742"></a>

## UE::MediaViewer::Private::SMediaViewer::CanOpenBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1427 · function

```
bool UE::MediaViewer::Private::SMediaViewer::CanOpenBookmark(int32 InIndex) const
```

AST · строки 1427–1445

```
1429 Объявляет — TConstArrayView<FMediaViewerState> Bookmarks = UMediaViewerLibraryIni::Get().GetBookmarks();
1431 Если (!Bookmarks.IsValidIndex(InIndex))
1433   Возвращает false
1436 Перебор — for (const FMediaViewerImageState& Image : Bookmarks[InIndex].Images)
1438   Если (!Image.StringValue.IsEmpty())
1440     Возвращает true
1444 Возвращает false
```

<a id="sym-460743"></a>

## UE::MediaViewer::Private::SMediaViewer::OpenBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1447 · function

```
void UE::MediaViewer::Private::SMediaViewer::OpenBookmark(int32 InIndex)
```

AST · строки 1447–1460

```
1449 Вызывает LoadBookmark(InIndex)
1451 Вызывает UE_LOGF(LogMediaViewer, Log, "Bookmark %i loaded.", InIndex + 1)
1453 Объявляет — const FText MessageFormat = LOCTEXT("BookmarkIndexLoaded", "[Media Viewer] Bookmark {0} loaded.");
1455 Объявляет — FNotificationInfo NotificationInfo(FText::Format(MessageFormat, FText::AsNumber(InIndex + 1)));
1456 Записывает в NotificationInfo.ExpireDuration значение 3.f
1457 Записывает в NotificationInfo.bFireAndForget значение true
1459 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-460744"></a>

## UE::MediaViewer::Private::SMediaViewer::CanSaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1462 · function

```
bool UE::MediaViewer::Private::SMediaViewer::CanSaveBookmark() const
```

AST · строки 1462–1465

```
1464 Возвращает !IsImageViewerNull(EMediaImageViewerPosition::First) || !IsImageViewerNull(EMediaImageViewerPosition::Second)
```

<a id="sym-460745"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1467 · function

```
void UE::MediaViewer::Private::SMediaViewer::SaveBookmark(int32 InIndex)
```

AST · строки 1467–1480

```
1469 Вызывает SaveBookmark(InIndex, /* Save config */ true)
1471 Вызывает UE_LOGF(LogMediaViewer, Log, "Bookmark %i saved.", InIndex + 1)
1473 Объявляет — const FText MessageFormat = LOCTEXT("BookmarkIndexSaved", "[Media Viewer] Bookmark {0} saved.");
1475 Объявляет — FNotificationInfo NotificationInfo(FText::Format(MessageFormat, FText::AsNumber(InIndex + 1)));
1476 Записывает в NotificationInfo.ExpireDuration значение 3.f
1477 Записывает в NotificationInfo.bFireAndForget значение true
1479 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-460746"></a>

## UE::MediaViewer::Private::SMediaViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1482 · function

```
void UE::MediaViewer::Private::SMediaViewer::OnOwnerCleanup(UObject * InOuter)
```

AST · строки 1482–1496

```
1484 Объявляет — const FGuid& NullImageId = FNullImageViewer::GetNullImageViewer()->GetInfo().Id;
1486 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1488   Если (ImageViewers[Index].IsValid() && ImageViewers[Index]->GetInfo().Id != NullImageId)
1490     Если (ImageViewers[Index]->OnOwnerCleanup(InOuter))
1492       Вызывает ClearImageViewer(static_cast<EMediaImageViewerPosition>(Index))
```

<a id="sym-460747"></a>

## UE::MediaViewer::Private::SMediaViewer::OnWorldCleanUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1498 · function

```
void UE::MediaViewer::Private::SMediaViewer::OnWorldCleanUp(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 1498–1504

```
1500 Если (bInCleanupResources)
1502   Вызывает OnOwnerCleanup(InWorld)
```

<a id="sym-460748"></a>

## UE::MediaViewer::Private::SMediaViewer::OnPackageDeleted

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1506 · function

```
void UE::MediaViewer::Private::SMediaViewer::OnPackageDeleted(UPackage * InPackage)
```

Передаёт управление OnOwnerCleanup с аргументами InPackage. Сам вызов записан как отдельная инструкция.

AST · строки 1506–1509

```
1508 Вызывает OnOwnerCleanup(InPackage)
```

<a id="sym-460749"></a>

## UE::MediaViewer::Private::SMediaViewer::OnAssetsDeleted

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1511 · function

```
void UE::MediaViewer::Private::SMediaViewer::OnAssetsDeleted(const TArray<UObject * > & InAssets)
```

AST · строки 1511–1517

```
1513 Перебор — for (UObject* Asset : InAssets)
1515   Вызывает OnOwnerCleanup(Asset)
```

<a id="sym-460750"></a>

## UE::MediaViewer::Private::SMediaViewer::Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.cpp, строка 1519 · function

```
void UE::MediaViewer::Private::SMediaViewer::Mirror(EMediaImageMirrorPlane InPlane)
```

AST · строки 1519–1531

```
1521 Объявляет — const FGuid& NullImageId = FNullImageViewer::GetNullImageViewer()->GetInfo().Id;
1523 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
1525   Если (TSharedPtr<SMediaImageViewerOverlay> Overlay = GetOverlay(static_cast<EMediaImageViewerPosition>(Index)))
1527     Вызывает Overlay->Try_Mirror(InPlane)
1528     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460751"></a>

## UE::MediaViewer::Private::SMediaViewer::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 54 · function

```
UE::MediaViewer::Private::SMediaViewer::SLATE_DECLARE_WIDGET(SMediaViewer,SCompoundWidget)
```

Границы Ctags · строки 54–58

```
58 Пустое тело функции.
```

<a id="sym-460752"></a>

## UE::MediaViewer::Private::SMediaViewer::SMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 66 · prototype

```
UE::MediaViewer::Private::SMediaViewer::SMediaViewer()
```

[Разбор связанной реализации](symbols-0461.md#sym-460660)

<a id="sym-460753"></a>

## UE::MediaViewer::Private::SMediaViewer::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 70 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::Construct(const FArguments & InArgs,const TSharedRef<SMediaViewerTab> & InTab,const FMediaViewerArgs & InMediaViewerArgs,const TSharedRef<FMediaImageViewer> & InImageViewerFirst,const TSharedRef<FMediaImageViewer> & InImageViewerSecond)
```

[Разбор связанной реализации](symbols-0461.md#sym-460663)

<a id="sym-460754"></a>

## UE::MediaViewer::Private::SMediaViewer::GetArgs

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 73 · function

```
const FMediaViewerArgs & UE::MediaViewer::Private::SMediaViewer::GetArgs() const
```

Границы Ctags · строки 73–73

```
73 Возвращает MediaViewerArgs
```

<a id="sym-460755"></a>

## UE::MediaViewer::Private::SMediaViewer::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 75 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewer::GetLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460665)

<a id="sym-460756"></a>

## UE::MediaViewer::Private::SMediaViewer::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 77 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::SMediaViewer::GetImageViewer(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460666)

<a id="sym-460757"></a>

## UE::MediaViewer::Private::SMediaViewer::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 79 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetImageViewer(EMediaImageViewerPosition InPosition,const TSharedRef<FMediaImageViewer> & InImageViewer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460667)

<a id="sym-460758"></a>

## UE::MediaViewer::Private::SMediaViewer::ClearImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 81 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::ClearImageViewer(EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460668)

<a id="sym-460759"></a>

## UE::MediaViewer::Private::SMediaViewer::IsShowingBothImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 83 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::IsShowingBothImageViewers() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460671)

<a id="sym-460760"></a>

## UE::MediaViewer::Private::SMediaViewer::SwapABImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 85 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SwapABImageViewers()
```

[Разбор связанной реализации](symbols-0461.md#sym-460672)

<a id="sym-460761"></a>

## UE::MediaViewer::Private::SMediaViewer::SetSingleView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 87 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetSingleView()
```

[Разбор связанной реализации](symbols-0461.md#sym-460673)

<a id="sym-460762"></a>

## UE::MediaViewer::Private::SMediaViewer::SetABView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 89 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetABView()
```

[Разбор связанной реализации](symbols-0461.md#sym-460674)

<a id="sym-460763"></a>

## UE::MediaViewer::Private::SMediaViewer::SetABOrientation

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 92 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetABOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0461.md#sym-460675)

Комментарий исходника

```
Sets the orientation of the A/B view.
```

<a id="sym-460764"></a>

## UE::MediaViewer::Private::SMediaViewer::GetHoveredImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 95 · prototype

```
EMediaImageViewerPosition UE::MediaViewer::Private::SMediaViewer::GetHoveredImageViewer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460705)

Комментарий исходника

```
Returns the position that the mouse is hovering based _only_ on the position of the mouse compared to the splitter.
```

<a id="sym-460765"></a>

## UE::MediaViewer::Private::SMediaViewer::GetLocalCursorPosition

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 98 · prototype

```
FVector2D UE::MediaViewer::Private::SMediaViewer::GetLocalCursorPosition() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460706)

Комментарий исходника

```
Returns the local position of the cursor on the viewer.
```

<a id="sym-460766"></a>

## UE::MediaViewer::Private::SMediaViewer::InvalidateView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 101 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::InvalidateView()
```

[Разбор связанной реализации](symbols-0461.md#sym-460713)

Комментарий исходника

```
Triggers a recreation of the view on tick.
```

<a id="sym-460767"></a>

## UE::MediaViewer::Private::SMediaViewer::GetDelegates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 104 · prototype

```
TSharedRef<FMediaViewerDelegates> UE::MediaViewer::Private::SMediaViewer::GetDelegates() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460707)

Комментарий исходника

```
Returns the bound delegates of this viewer.
```

<a id="sym-460768"></a>

## UE::MediaViewer::Private::SMediaViewer::GetState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 106 · prototype

```
FMediaViewerState UE::MediaViewer::Private::SMediaViewer::GetState() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460708)

<a id="sym-460769"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 108 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::LoadState(const FMediaViewerState & InState)
```

[Разбор связанной реализации](symbols-0461.md#sym-460709)

<a id="sym-460770"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 110 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SaveBookmark(int32 InIndex,bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-0461.md#sym-460710)

<a id="sym-460771"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 112 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::LoadBookmark(int32 InIndex)
```

[Разбор связанной реализации](symbols-0461.md#sym-460711)

<a id="sym-460772"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 114 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SaveLastOpenedState(bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-0461.md#sym-460712)

<a id="sym-460773"></a>

## UE::MediaViewer::Private::SMediaViewer::Tick

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 117 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0461.md#sym-460676)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-460774"></a>

## UE::MediaViewer::Private::SMediaViewer::OnPaint

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 118 · prototype

```
int32 UE::MediaViewer::Private::SMediaViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & InOutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460677)

<a id="sym-460775"></a>

## UE::MediaViewer::Private::SMediaViewer::OnKeyDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 120 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewer::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460678)

<a id="sym-460776"></a>

## UE::MediaViewer::Private::SMediaViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 124 · prototype

```
FString UE::MediaViewer::Private::SMediaViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460680)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-460777"></a>

## UE::MediaViewer::Private::SMediaViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 125 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0461.md#sym-460679)

<a id="sym-460778"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateDelegates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 175 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CreateDelegates()
```

[Разбор связанной реализации](symbols-0461.md#sym-460681)

Комментарий исходника

```
Create and assign the list of delegates.
```

<a id="sym-460779"></a>

## UE::MediaViewer::Private::SMediaViewer::BindCommands

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 178 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::BindCommands()
```

[Разбор связанной реализации](symbols-0461.md#sym-460669)

Комментарий исходника

```
Binds commands.
```

<a id="sym-460780"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 181 · prototype

```
TSharedRef<SMediaImageViewerOverlay> UE::MediaViewer::Private::SMediaViewer::CreateOverlay(EMediaImageViewerPosition InPosition,bool bInComparisonView)
```

[Разбор связанной реализации](symbols-0461.md#sym-460697)

Комментарий исходника

```
Create and overlay widget for the given position.
```

<a id="sym-460781"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 184 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewer::CreateToolbar()
```

[Разбор связанной реализации](symbols-0461.md#sym-460698)

Комментарий исходника

```
Creates the toolbar.
```

<a id="sym-460782"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 187 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CreateView()
```

[Разбор связанной реализации](symbols-0461.md#sym-460699)

Комментарий исходника

```
Examines the available images and creates an appropriate view.
```

<a id="sym-460783"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateSingleView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 190 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CreateSingleView(EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460700)

Комментарий исходника

```
Creates a view for a single image viewer.
```

<a id="sym-460784"></a>

## UE::MediaViewer::Private::SMediaViewer::CreateABView

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 193 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CreateABView()
```

[Разбор связанной реализации](symbols-0461.md#sym-460701)

Комментарий исходника

```
Creates a view comparing 2 images.
```

<a id="sym-460785"></a>

## UE::MediaViewer::Private::SMediaViewer::GetOverlay

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 196 · prototype

```
TSharedPtr<SMediaImageViewerOverlay> UE::MediaViewer::Private::SMediaViewer::GetOverlay(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460702)

Комментарий исходника

```
Returns the overlay for the given position, if it exists.
```

<a id="sym-460786"></a>

## UE::MediaViewer::Private::SMediaViewer::GetDPIScale

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 199 · prototype

```
float UE::MediaViewer::Private::SMediaViewer::GetDPIScale() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460703)

Комментарий исходника

```
Returns the DPI scale of the window.
```

<a id="sym-460787"></a>

## UE::MediaViewer::Private::SMediaViewer::OnABResized

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 202 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OnABResized(float InSize)
```

[Разбор связанной реализации](symbols-0461.md#sym-460704)

Комментарий исходника

```
When the splitter is resized, this is triggered to update @see ABSplitterLocation.
```

<a id="sym-460788"></a>

## UE::MediaViewer::Private::SMediaViewer::IsImageViewerNull

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 205 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::IsImageViewerNull(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460714)

Комментарий исходника

```
Returns trus if the image viewer is null or an FNullImageViewer.
```

<a id="sym-460789"></a>

## UE::MediaViewer::Private::SMediaViewer::AddOffsetToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 208 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::AddOffsetToAll(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-0461.md#sym-460715)

Комментарий исходника

```
Adds an offset to all image viewers.
```

<a id="sym-460790"></a>

## UE::MediaViewer::Private::SMediaViewer::AddRotationToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 211 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::AddRotationToAll(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0461.md#sym-460716)

Комментарий исходника

```
Adds a rotation to all image viewers.
```

<a id="sym-460791"></a>

## UE::MediaViewer::Private::SMediaViewer::MultiplyScaleToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 214 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::MultiplyScaleToAll(float InMultiple)
```

[Разбор связанной реализации](symbols-0461.md#sym-460717)

Комментарий исходника

```
Multiplays the scale of all image viewers by a value.
```

<a id="sym-460792"></a>

## UE::MediaViewer::Private::SMediaViewer::MultiplyScaleAroundCursorToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 217 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::MultiplyScaleAroundCursorToAll(float InMultiple)
```

[Разбор связанной реализации](symbols-0461.md#sym-460718)

Комментарий исходника

```
Multiplays the scale of all image viewers by a value keeping the cursor in the same relative position for each image.
```

<a id="sym-460793"></a>

## UE::MediaViewer::Private::SMediaViewer::SetTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 220 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetTransformToAll(const FVector & InOffset,const FRotator & InRotation,float InScale)
```

[Разбор связанной реализации](symbols-0461.md#sym-460719)

Комментарий исходника

```
Sets the transform of all image viewers to the given values.
```

<a id="sym-460794"></a>

## UE::MediaViewer::Private::SMediaViewer::ResetTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 223 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::ResetTransformToAll()
```

[Разбор связанной реализации](symbols-0461.md#sym-460720)

Комментарий исходника

```
Resets the transform of all image viewers to 0,0,0; 0,0,0; 1
```

<a id="sym-460795"></a>

## UE::MediaViewer::Private::SMediaViewer::CopyTransformToAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 226 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CopyTransformToAll(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460723)

Комментарий исходника

```
Copies the transform of the given image viewer to all other image viewers.
```

<a id="sym-460796"></a>

## UE::MediaViewer::Private::SMediaViewer::MirrorAll

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 229 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::MirrorAll(EMediaImageMirrorPlane InPlane,bool bInSet)
```

[Разбор связанной реализации](symbols-0461.md#sym-460724)

Комментарий исходника

```
Sets the mirror plane flag on all image viewers.
```

<a id="sym-460797"></a>

## UE::MediaViewer::Private::SMediaViewer::GetPixelCoordinates

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 235 · prototype

```
FIntPoint UE::MediaViewer::Private::SMediaViewer::GetPixelCoordinates(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460721)

Комментарий исходника

```
Returns the coordinates of the given image that the mousee is currently hovering.
May not be inside the image.
```

<a id="sym-460798"></a>

## UE::MediaViewer::Private::SMediaViewer::IsOverImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 238 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::IsOverImage(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460722)

Комментарий исходника

```
Returns if the mouse is currently hovering the given image. Inside the image.
```

<a id="sym-460799"></a>

## UE::MediaViewer::Private::SMediaViewer::GetOverlayCommandList

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 241 · prototype

```
TSharedPtr<FUICommandList> UE::MediaViewer::Private::SMediaViewer::GetOverlayCommandList(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460725)

Комментарий исходника

```
Returns the command list of the given overlay.
```

<a id="sym-460800"></a>

## UE::MediaViewer::Private::SMediaViewer::GetSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 244 · prototype

```
float UE::MediaViewer::Private::SMediaViewer::GetSecondImageOpacity() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460726)

Комментарий исходника

```
For dealing with the second/B image opacity.
```

<a id="sym-460801"></a>

## UE::MediaViewer::Private::SMediaViewer::AdjustSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 245 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::AdjustSecondImageOpacity(float InAdjustment)
```

[Разбор связанной реализации](symbols-0461.md#sym-460727)

<a id="sym-460802"></a>

## UE::MediaViewer::Private::SMediaViewer::SetSecondImageOpacity

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 246 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SetSecondImageOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0461.md#sym-460728)

<a id="sym-460803"></a>

## UE::MediaViewer::Private::SMediaViewer::AreOverlaysEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 249 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewer::AreOverlaysEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460729)

Комментарий исходника

```
For toggling off the status bar and custom overlays of the image viewers.
```

<a id="sym-460804"></a>

## UE::MediaViewer::Private::SMediaViewer::ToggleOverlays

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 250 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::ToggleOverlays()
```

[Разбор связанной реализации](symbols-0461.md#sym-460730)

<a id="sym-460805"></a>

## UE::MediaViewer::Private::SMediaViewer::AreLockedTransformEnabled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 253 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewer::AreLockedTransformEnabled() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460731)

Комментарий исходника

```
For locking the image viewer transforms.
```

<a id="sym-460806"></a>

## UE::MediaViewer::Private::SMediaViewer::ToggleLockedTransform

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 254 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::ToggleLockedTransform()
```

[Разбор связанной реализации](symbols-0461.md#sym-460732)

<a id="sym-460807"></a>

## UE::MediaViewer::Private::SMediaViewer::CheckLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 256 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::CheckLastOpenedState()
```

[Разбор связанной реализации](symbols-0461.md#sym-460733)

<a id="sym-460808"></a>

## UE::MediaViewer::Private::SMediaViewer::CanTakeSnapshot

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 258 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::CanTakeSnapshot() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460735)

<a id="sym-460809"></a>

## UE::MediaViewer::Private::SMediaViewer::TakeSnapshot

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 259 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::TakeSnapshot()
```

[Разбор связанной реализации](symbols-0461.md#sym-460736)

<a id="sym-460810"></a>

## UE::MediaViewer::Private::SMediaViewer::DrawImageViewers

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 261 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::DrawImageViewers(UCanvas * InCanvas) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460740)

<a id="sym-460811"></a>

## UE::MediaViewer::Private::SMediaViewer::OpenNewTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 263 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OpenNewTab()
```

[Разбор связанной реализации](symbols-0461.md#sym-460741)

<a id="sym-460812"></a>

## UE::MediaViewer::Private::SMediaViewer::LoadLastOpenedState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 265 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::LoadLastOpenedState()
```

[Разбор связанной реализации](symbols-0461.md#sym-460734)

<a id="sym-460813"></a>

## UE::MediaViewer::Private::SMediaViewer::CanOpenBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 267 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::CanOpenBookmark(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460742)

<a id="sym-460814"></a>

## UE::MediaViewer::Private::SMediaViewer::OpenBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 268 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OpenBookmark(int32 InIndex)
```

[Разбор связанной реализации](symbols-0461.md#sym-460743)

<a id="sym-460815"></a>

## UE::MediaViewer::Private::SMediaViewer::CanSaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 269 · prototype

```
bool UE::MediaViewer::Private::SMediaViewer::CanSaveBookmark() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460744)

<a id="sym-460816"></a>

## UE::MediaViewer::Private::SMediaViewer::SaveBookmark

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 270 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::SaveBookmark(int32 InIndex)
```

[Разбор связанной реализации](symbols-0461.md#sym-460745)

<a id="sym-460817"></a>

## UE::MediaViewer::Private::SMediaViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 272 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OnOwnerCleanup(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0461.md#sym-460746)

<a id="sym-460818"></a>

## UE::MediaViewer::Private::SMediaViewer::OnWorldCleanUp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 274 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OnWorldCleanUp(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0461.md#sym-460747)

<a id="sym-460819"></a>

## UE::MediaViewer::Private::SMediaViewer::OnPackageDeleted

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 276 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OnPackageDeleted(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0461.md#sym-460748)

<a id="sym-460820"></a>

## UE::MediaViewer::Private::SMediaViewer::OnAssetsDeleted

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 278 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::OnAssetsDeleted(const TArray<UObject * > & InAssets)
```

[Разбор связанной реализации](symbols-0461.md#sym-460749)

<a id="sym-460821"></a>

## UE::MediaViewer::Private::SMediaViewer::Mirror

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewer.h, строка 281 · prototype

```
void UE::MediaViewer::Private::SMediaViewer::Mirror(EMediaImageMirrorPlane InPlane)
```

[Разбор связанной реализации](symbols-0461.md#sym-460750)

Комментарий исходника

```
Forwards the mirror bind to the first valid viewer.
```

<a id="sym-460822"></a>

## UE::MediaViewer::Private::FindClosestCommonFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 54 · function

```
FFrameRate UE::MediaViewer::Private::FindClosestCommonFrameRate(float InRate)
```

AST · строки 54–77

```
56 Объявляет — FFrameRate BestMatch(24, 1);
58 Если (InRate <= 0.0f)
60   Возвращает BestMatch
63 Объявляет — float BestDiff = FMath::Abs(BestMatch.AsDecimal() - static_cast<double>(InRate));
65 Перебор — for (const FCommonFrameRateInfo& Info : FCommonFrameRates::GetAll())
67   Объявляет — const float Diff = FMath::Abs(Info.FrameRate.AsDecimal() - static_cast<double>(InRate));
69   Если (Diff < BestDiff)
71     Записывает в BestDiff значение Diff
72     Записывает в BestMatch значение Info.FrameRate
76 Возвращает BestMatch
```

<a id="sym-460823"></a>

## UE::MediaViewer::Private::GetFrameNumberAndStem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 79 · function

```
bool UE::MediaViewer::Private::GetFrameNumberAndStem(const FString & InFilename,const FString & InExtension,int32 & OutFrameNumber,FString & OutStem)
```

AST · строки 79–146

```
82 Объявляет — int32 Index = InFilename.Len() - 1 - InExtension.Len();
85 Если (Index >= 0 && InFilename[Index] == TEXT('.'))
87   Операция — --Index
91 Цикл — for (; Index >= 0; --Index)
93   Если (FChar::IsDigit(InFilename[Index]))
95     Выходит из ближайшего цикла или switch — break;
99 Если (Index < 0)
101   Возвращает false
104 Объявляет — const int32 LastDigitIndex = Index;
107 Цикл — for (; Index >= 0; --Index)
109   Если (!FChar::IsDigit(InFilename[Index]))
111     Выходит из ближайшего цикла или switch — break;
115 Операция — ++Index
117 Объявляет — const FString NumberString = InFilename.Mid(Index, LastDigitIndex - Index + 1);
122 Объявляет — int32 FirstNonZeroIndex = 0;
123 Цикл с условием — while (FirstNonZeroIndex < NumberString.Len() - 1 && NumberString[FirstNonZeroIndex] == TEXT('0'))
125   Операция — ++FirstNonZeroIndex
127 Объявляет — const int32 SignificantDigits = NumberString.Len() - FirstNonZeroIndex;
131 Если (SignificantDigits > 10)
133   Возвращает false
136 Объявляет — const int64 ParsedNumber = FCString::Atoi64(*NumberString);
137 Если (ParsedNumber < 0 || ParsedNumber > MAX_int32)
139   Возвращает false
142 Записывает в OutStem значение InFilename.Left(Index)
143 Записывает в OutFrameNumber значение static_cast<int32>(ParsedNumber)
145 Возвращает true
```

<a id="sym-460824"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_BEGIN_ARGS

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 157 · function

```
__anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_BEGIN_ARGS(SImageSequenceFrameRateDialog)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-460825"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 158 · function

```
__anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 158–239

```
162 Записывает в Window значение InWindow
163 Записывает в SelectedFrameRate значение InDefaultFrameRate
165 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("SelectFrameRateLabel", "Select a frame rate for this image sequence:")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SFrameRatePicker) .Value(this, &SImageSequenceFrameRateDialog::GetFrameRate) .OnValueChanged(this, &SImageSequenceFrameRateDialog::SetFrameRate) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Lambda([this]() -> FReply { CloseDialog(true); return FReply::Handled(); }) .Text(LOCTEXT("OkButtonLabel", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Lambda([this]() -> FReply { CloseDialog(false); return FReply::Handled(); }) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) ] ] ] ]
```

<a id="sym-460826"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS::__anon5da833e90202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 217 · function

```
FReply __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS::__anon5da833e90202()
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [this]
218 Вызывает CloseDialog(true)
219 Возвращает FReply::Handled()
```

<a id="sym-460827"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS::__anon5da833e90302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 230 · function

```
FReply __anon5da833e90111::SImageSequenceFrameRateDialog::SLATE_END_ARGS::__anon5da833e90302()
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [this]
231 Вызывает CloseDialog(false)
232 Возвращает FReply::Handled()
```

<a id="sym-460828"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::WasConfirmed

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 241 · function

```
bool __anon5da833e90111::SImageSequenceFrameRateDialog::WasConfirmed() const
```

AST · строки 241–244

```
243 Возвращает bConfirmed
```

<a id="sym-460829"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::GetFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 246 · function

```
FFrameRate __anon5da833e90111::SImageSequenceFrameRateDialog::GetFrameRate() const
```

AST · строки 246–249

```
248 Возвращает SelectedFrameRate
```

<a id="sym-460830"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::SetFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 252 · function

```
void __anon5da833e90111::SImageSequenceFrameRateDialog::SetFrameRate(FFrameRate InFrameRate)
```

Выполняет присваивание SelectedFrameRate из InFrameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в SelectedFrameRate значение InFrameRate
```

<a id="sym-460831"></a>

## __anon5da833e90111::SImageSequenceFrameRateDialog::CloseDialog

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 257 · function

```
void __anon5da833e90111::SImageSequenceFrameRateDialog::CloseDialog(bool bInConfirmed)
```

AST · строки 257–265

```
259 Записывает в bConfirmed значение bInConfirmed
261 Если (TSharedPtr<SWindow> PinnedWindow = Window.Pin())
263   Вызывает PinnedWindow->RequestDestroyWindow()
```

<a id="sym-460832"></a>

## __anon5da833e90111::HasSupportedImageExtension

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 277 · function

```
bool __anon5da833e90111::HasSupportedImageExtension(const FString & InFilePath)
```

AST · строки 277–310

```
281 Объявляет — static TSet<FString> SupportedExtensions;
282 Объявляет — static TSet<FString> UnsupportedExtensions;
284 Объявляет — const FString Extension = FPaths::GetExtension(InFilePath).ToLower();
286 Если (SupportedExtensions.Contains(Extension))
288   Возвращает true
291 Если (UnsupportedExtensions.Contains(Extension))
293   Возвращает false
297 Объявляет — UMediaSource* TestSource = UMediaSource::SpawnMediaSourceForString(InFilePath, GetTransientPackage());
298 Объявляет — const bool bIsImageSource = TestSource != nullptr && TestSource->IsA<UImgMediaSource>();
300 Если (bIsImageSource)
302   Вызывает SupportedExtensions.Add(Extension)
304 Иначе
306   Вызывает UnsupportedExtensions.Add(Extension)
309 Возвращает bIsImageSource
```

<a id="sym-460833"></a>

## __anon5da833e90111::FSequenceOpenHandler::Attach

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 332 · prototype

```
void __anon5da833e90111::FSequenceOpenHandler::Attach(UMediaPlayer * InPlayer,UImgMediaSource * InSource,int32 InSeekFrame,FShowDialogFn InShowDialog)
```

[Разбор связанной реализации](symbols-0461.md#sym-460839)

<a id="sym-460834"></a>

## __anon5da833e90111::FSequenceOpenHandler::FSequenceOpenHandler

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 335 · function

```
__anon5da833e90111::FSequenceOpenHandler::FSequenceOpenHandler(UMediaPlayer * InPlayer,UImgMediaSource * InSource,int32 InSeekFrame,FShowDialogFn InShowDialog)
```

AST · строки 335–340

```
336 Инициализирует — : WeakPlayer(InPlayer) , WeakSource(InSource) , SeekFrame(InSeekFrame) , ShowDialogFn(MoveTemp(InShowDialog))
340 Пустое тело функции.
```

<a id="sym-460835"></a>

## __anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 342 · prototype

```
void __anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent(EMediaEvent InEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460841)

<a id="sym-460836"></a>

## __anon5da833e90111::FSequenceOpenHandler::ShowDialogAndSeek

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 343 · prototype

```
void __anon5da833e90111::FSequenceOpenHandler::ShowDialogAndSeek()
```

[Разбор связанной реализации](symbols-0461.md#sym-460843)

<a id="sym-460837"></a>

## __anon5da833e90111::FSequenceOpenHandler::SeekToDroppedFrame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 344 · prototype

```
void __anon5da833e90111::FSequenceOpenHandler::SeekToDroppedFrame(UMediaPlayer & InPlayer,double InFramesPerSecond) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460844)

<a id="sym-460838"></a>

## __anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 345 · prototype

```
void __anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval()
```

[Разбор связанной реализации](symbols-0461.md#sym-460845)

<a id="sym-460839"></a>

## __anon5da833e90111::FSequenceOpenHandler::Attach

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 356 · function

```
void __anon5da833e90111::FSequenceOpenHandler::Attach(UMediaPlayer * InPlayer,UImgMediaSource * InSource,int32 InSeekFrame,FShowDialogFn InShowDialog)
```

AST · строки 356–370

```
358 Если (!InPlayer)
360   Завершает вызов без значения
363 Объявляет — TSharedRef<FSequenceOpenHandler> Handler = MakeShareable(new FSequenceOpenHandler(InPlayer, InSource, InSeekFrame, MoveTemp(InShowDialog)));
365 Записывает в Handler->EventHandle значение InPlayer->OnMediaEvent().AddLambda( [Handler](EMediaEvent InEvent) { Handler->HandleMediaEvent(InEvent); })
```

<a id="sym-460840"></a>

## __anon5da833e90111::FSequenceOpenHandler::Attach::__anon5da833e90402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 367 · function

```
__anon5da833e90111::FSequenceOpenHandler::Attach::__anon5da833e90402(EMediaEvent InEvent)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [Handler]
368 Вызывает Handler->HandleMediaEvent(InEvent)
```

<a id="sym-460841"></a>

## __anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 372 · function

```
void __anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent(EMediaEvent InEvent)
```

AST · строки 372–401

```
374 Если (InEvent != EMediaEvent::MediaOpened || bDone)
376   Завершает вызов без значения
379 Если (!bDialogShown)
381   Записывает в bDialogShown значение true
383   Если (GEditor)
387     Объявляет — TSharedRef<FSequenceOpenHandler> Self = AsShared();
388     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([Self]() { Self->ShowDialogAndSeek(); })
389     Завершает вызов без значения
394 Если (UMediaPlayer* Player = WeakPlayer.Get())
396   Объявляет — const float PlayerRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
397   Вызывает SeekToDroppedFrame(*Player, static_cast<double>(PlayerRate))
400 Вызывает ScheduleHandleRemoval()
```

<a id="sym-460842"></a>

## __anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent::__anon5da833e90502

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 388 · function

```
__anon5da833e90111::FSequenceOpenHandler::HandleMediaEvent::__anon5da833e90502()
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [Self]
388 Вызывает Self->ShowDialogAndSeek()
```

<a id="sym-460843"></a>

## __anon5da833e90111::FSequenceOpenHandler::ShowDialogAndSeek

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 403 · function

```
void __anon5da833e90111::FSequenceOpenHandler::ShowDialogAndSeek()
```

AST · строки 403–439

```
405 Объявляет — UMediaPlayer* Player = WeakPlayer.Get();
406 Если (!Player)
408   Завершает вызов без значения
411 Объявляет — const float PlayerRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
412 Объявляет — const FFrameRate DefaultFrameRate = UE::MediaViewer::Private::FindClosestCommonFrameRate(PlayerRate);
414 Объявляет — FFrameRate SelectedFrameRate;
416 Если (!ShowDialogFn(SelectedFrameRate, DefaultFrameRate))
419   Вызывает ScheduleHandleRemoval()
420   Завершает вызов без значения
425 Если (!FMath::IsNearlyEqual(SelectedFrameRate.AsDecimal(), DefaultFrameRate.AsDecimal(), 0.01))
427   Если (UImgMediaSource* Source = WeakSource.Get())
429     Записывает в Source->FrameRateOverride значение SelectedFrameRate
430     Вызывает Player->Close()
431     Вызывает Player->OpenSource(Source)
432     Завершает вызов без значения
437 Вызывает SeekToDroppedFrame(*Player, SelectedFrameRate.AsDecimal())
438 Вызывает ScheduleHandleRemoval()
```

<a id="sym-460844"></a>

## __anon5da833e90111::FSequenceOpenHandler::SeekToDroppedFrame

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 441 · function

```
void __anon5da833e90111::FSequenceOpenHandler::SeekToDroppedFrame(UMediaPlayer & InPlayer,double InFramesPerSecond) const
```

AST · строки 441–452

```
443 Если (SeekFrame <= 0 || InFramesPerSecond <= 0.0)
445   Завершает вызов без значения
450 Объявляет — const double SeekSeconds = (static_cast<double>(SeekFrame) + 0.5) / InFramesPerSecond;
451 Вызывает InPlayer.Seek(FTimespan::FromSeconds(SeekSeconds))
```

<a id="sym-460845"></a>

## __anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 454 · function

```
void __anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval()
```

AST · строки 454–471

```
456 Записывает в bDone значение true
458 Если (!GEditor)
460   Завершает вызов без значения
463 Объявляет — TSharedRef<FSequenceOpenHandler> Self = AsShared();
464 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([Self]() { if (UMediaPlayer* Player = Self->WeakPlayer.Get()) { Player->OnMediaEvent().Remove(Self->EventHandle); } })
```

<a id="sym-460846"></a>

## __anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval::__anon5da833e90602

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 465 · function

```
__anon5da833e90111::FSequenceOpenHandler::ScheduleHandleRemoval::__anon5da833e90602()
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — [Self]
466 Если (UMediaPlayer* Player = Self->WeakPlayer.Get())
468   Вызывает Player->OnMediaEvent().Remove(Self->EventHandle)
```

<a id="sym-460847"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 478 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 478–480

```
479 Пустое тело функции.
```

<a id="sym-460848"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 482 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 482–546

```
484 Записывает в Delegates значение InDelegates
485 Записывает в Position значение InArgs._Position
486 Записывает в bComparisonView значение InArgs._bComparisonView
487 Записывает в bForceComparisonView значение InArgs._bForceComparisonView
489 Объявляет — FText UpperMessage;
491 Если (bComparisonView || (Position == EMediaImageViewerPosition::First && !bForceComparisonView))
493   Записывает в UpperMessage значение LOCTEXT("ReplaceImage", "Replace Image")
495 Иначе
497   Записывает в UpperMessage значение LOCTEXT("CompareImage", "Compare Image")
500 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SDropTarget) .OnAllowDrop(this, &SMediaViewerDropTarget::OnAllowDrop) .OnIsRecognized(this, &SMediaViewerDropTarget::OnIsRecognized) .OnDropped(this, &SMediaViewerDropTarget::OnDropped) ] + SOverlay::Slot() [ InArgs._Content.Widget ] + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Visibility(this, &SMediaViewerDropTarget::GetDragDescriptionVisibility) .Text(UpperMessage) ] + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(5.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor()) .ShadowColorAndOpacity(FStyleColors::Panel.GetSpecifiedColor()) .ShadowOffset(FVector2D(1.f, 1.f)) .Visibility(this, &SMediaViewerDropTarget::GetDragDescriptionVisibility) .Text(LOCTEXT("DropTargetMessage", "Drop supported asset or library item here.")) .AutoWrapText(true) ] ] ]
```

<a id="sym-460849"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnDragLeave

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 548 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 548–557

```
550 Объявляет — TSharedPtr<FDragDropOperation> Operation = InDragDropEvent.GetOperation();
552 Если (Operation.IsValid() && Operation->IsOfType<FDecoratedDragDropOp>())
554   Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOp = StaticCastSharedPtr<FDecoratedDragDropOp>(Operation);
555   Вызывает DragDropOp->ResetToDefaultToolTip()
```

<a id="sym-460850"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::GetAssetsWithImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 559 · function

```
TArray<FAssetData> UE::MediaViewer::Private::SMediaViewerDropTarget::GetAssetsWithImageViewer(TConstArrayView<FAssetData> InAssets)
```

AST · строки 559–574

```
561 Объявляет — IMediaViewerModule& MediaViewerModule = IMediaViewerModule::Get();
563 Объявляет — TArray<FAssetData> ValidAssets;
565 Перебор — for (const FAssetData& AssetData : InAssets)
567   Если (MediaViewerModule.HasFactoryFor(AssetData))
569     Вызывает ValidAssets.Add(AssetData)
573 Возвращает ValidAssets
```

<a id="sym-460851"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::GetDragDescriptionVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 576 · function

```
EVisibility UE::MediaViewer::Private::SMediaViewerDropTarget::GetDragDescriptionVisibility() const
```

AST · строки 576–581

```
578 Возвращает FSlateApplication::Get().IsDragDropping() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-460852"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 583 · function

```
FReply UE::MediaViewer::Private::SMediaViewerDropTarget::OnDropped(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 583–612

```
585 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = InDragDropEvent.GetOperation();
587 Если (!DragDropOp.IsValid())
589   Возвращает FReply::Handled()
592 Если (TSharedPtr<FMediaViewerLibraryItemDragDropOperation> MediaViewerOp = InDragDropEvent.GetOperationAs<FMediaViewerLibraryItemDragDropOperation>())
594   Вызывает HandleDroppedMediaViewerOp(*MediaViewerOp)
595   Возвращает FReply::Handled()
598 Если (TSharedPtr<FExternalDragOperation> FileOp = InDragDropEvent.GetOperationAs<FExternalDragOperation>())
600   Вызывает HandleDroppedFileOp(*FileOp)
601   Возвращает FReply::Handled()
604 Объявляет — TArray<FAssetData> DroppedAssets = AssetUtil::ExtractAssetDataFromDrag(DragDropOp);
606 Если (!DroppedAssets.IsEmpty())
608   Вызывает HandleDroppedAssets(DroppedAssets)
611 Возвращает FReply::Handled()
```

<a id="sym-460853"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedMediaViewerOp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 614 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedMediaViewerOp(const FMediaViewerLibraryItemDragDropOperation & InMediaViewerOp)
```

AST · строки 614–633

```
616 Объявляет — TSharedRef<IMediaViewerLibrary> Library = Delegates->GetLibrary.Execute();
618 Если (TSharedPtr<FMediaViewerLibraryItem> LibraryItem = Library->GetItem(InMediaViewerOp.GetGroupItem().ItemId))
620   Если (TSharedPtr<FMediaImageViewer> ImageViewer = LibraryItem->CreateImageViewer())
623     Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
625       Вызывает Delegates->SwapAB.Execute()
626       Вызывает Delegates->SetABView.Execute()
627       Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
630     Вызывает Delegates->SetImageViewer.Execute(Position, ImageViewer.ToSharedRef())
```

<a id="sym-460854"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 635 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedAssets(const TArrayView<FAssetData> InDroppedAssets)
```

AST · строки 635–677

```
637 Объявляет — IMediaViewerModule& MediaViewerModule = IMediaViewerModule::Get();
639 Объявляет — const TArray<FAssetData> ValidAssets = GetAssetsWithImageViewer(InDroppedAssets);
640 Объявляет — TArray<TSharedRef<FMediaImageViewer>> ImageViewers;
642 Перебор — for (const FAssetData& AssetData : ValidAssets)
644   Если (TSharedPtr<FMediaViewerLibraryItem> LibraryItem = MediaViewerModule.CreateLibraryItem(AssetData))
646     Если (TSharedPtr<FMediaImageViewer> ImageViewer = LibraryItem->CreateImageViewer())
648       Вызывает ImageViewers.Add(ImageViewer.ToSharedRef())
650       Если (ImageViewers.Num() == static_cast<int32>(EMediaImageViewerPosition::COUNT))
652         Выходит из ближайшего цикла или switch — break;
658 Если (ImageViewers.Num() > 1)
660   Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
662     Вызывает Delegates->SetImageViewer.Execute(static_cast<EMediaImageViewerPosition>(Index), ImageViewers[Index])
665 Иначе
665   Если (ImageViewers.Num() == 1)
668     Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
670       Вызывает Delegates->SwapAB.Execute()
671       Вызывает Delegates->SetABView.Execute()
672       Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
675     Вызывает Delegates->SetImageViewer.Execute(Position, ImageViewers[0])
```

<a id="sym-460855"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedFileOp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 679 · function

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedFileOp(const FExternalDragOperation & InFileDragDropOp)
```

AST · строки 679–734

```
681 Если (CreateAndSetImageSequence(InFileDragDropOp))
683   Завершает вызов без значения
686 Объявляет — UMediaPlayer* TestMediaPlayer = NewObject<UMediaPlayer>(GetTransientPackage());
687 Объявляет — TArray<UFileMediaSource*, TInlineAllocator<2>> Sources;
689 Перебор — for (const FString& FileName : InFileDragDropOp.GetFiles())
691   Если (!TestMediaPlayer->OpenFile(FileName))
693     Переходит к следующей итерации — continue;
696   Объявляет — UFileMediaSource* FileMediaSource = NewObject<UFileMediaSource>(GetTransientPackage());
697   Вызывает FileMediaSource->SetFilePath(FileName)
699   Вызывает Sources.Add(FileMediaSource)
701   Если (Sources.Num() == 2)
703     Выходит из ближайшего цикла или switch — break;
707 Вызывает TestMediaPlayer->Close()
709 Если (Sources.Num() > 1)
711   Цикл — for (int32 Index = 0; Index < Sources.Num(); ++Index)
713     Вызывает Delegates->SetImageViewer.Execute( static_cast<EMediaImageViewerPosition>(Index), MakeShared<FMediaSourceImageViewer>(Sources[Index], FText::FromString(Sources[Index]->GetFilePath())) )
719 Иначе
719   Если (Sources.Num() == 1)
722     Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
724       Вызывает Delegates->SwapAB.Execute()
725       Вызывает Delegates->SetABView.Execute()
726       Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
729     Вызывает Delegates->SetImageViewer.Execute( Position, MakeShared<FMediaSourceImageViewer>(Sources[0], FText::FromString(Sources[0]->GetFilePath())) )
```

<a id="sym-460856"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 736 · function

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence(const FExternalDragOperation & InFileDragDropOp)
```

AST · строки 736–958

```
738 Объявляет — FString ImageSequencePath;
739 Объявляет — const TArray<FString>& Files = InFileDragDropOp.GetFiles();
741 Если (Files.IsEmpty())
743   Возвращает false
746 Объявляет — bool bSingleFrameDrop = false;
749 Если (Files.Num() == 1 && FPaths::DirectoryExists(Files[0]))
751   Записывает в ImageSequencePath значение Files[0]
754 Иначе
754   Если (Files.Num() == 1 && HasSupportedImageExtension(Files[0]))
756     Записывает в ImageSequencePath значение FPaths::GetPath(Files[0])
757     Записывает в bSingleFrameDrop значение true
760   Иначе
760     Если (Files.Num() > 2)
762       Записывает в ImageSequencePath значение FPaths::GetPath(Files[0])
765       Если (!FPaths::DirectoryExists(ImageSequencePath))
767         Возвращает false
770       Если (!HasSupportedImageExtension(Files[0]))
772         Возвращает false
775       Цикл — for (int32 Index = 1; Index < Files.Num(); ++Index)
778         Если (!FPaths::GetPath(Files[Index]).Equals(ImageSequencePath))
780           Возвращает false
783         Если (!HasSupportedImageExtension(Files[Index]))
785           Возвращает false
789     Иначе
791       Возвращает false
794 Если (bSingleFrameDrop)
796   Объявляет — int32 DroppedFrameNumber = 0;
797   Объявляет — int32 FirstFrameNumber = 0;
798   Объявляет — const bool bIsSequenceFrame = DetectImageSequence(Files[0], DroppedFrameNumber, FirstFrameNumber);
803   Если (!bIsSequenceFrame)
805     Объявляет — UTexture2D* Texture = FImageUtils::ImportFileAsTexture2D(Files[0]);
807     Если (!Texture)
809       Возвращает false
815     Объявляет — const FText DisplayName = FText::FromString(FPaths::GetCleanFilename(Files[0]));
816     Объявляет — TSharedRef<FTexture2DImageViewer> ImageViewer = MakeShared<FTexture2DImageViewer>(Texture, DisplayName);
819     Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
821       Вызывает Delegates->SwapAB.Execute()
822       Вызывает Delegates->SetABView.Execute()
823       Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
826     Вызывает Delegates->SetImageViewer.Execute(Position, ImageViewer)
828     Возвращает true
832   Объявляет — const int32 SeekFrame = DroppedFrameNumber - FirstFrameNumber;
836   Объявляет — UMediaSource* MediaSource = UMediaSource::SpawnMediaSourceForString(Files[0], GetTransientPackage());
837   Объявляет — UImgMediaSource* ImgSource = Cast<UImgMediaSource>(MediaSource);
839   Если (!ImgSource)
841     Возвращает false
844   Вызывает ImgSource->ClearFlags(RF_Transactional)
845   Вызывает ImgSource->SetFlags(RF_Transient)
847   Объявляет — const FText DisplayName = FText::FromString(FPaths::GetCleanFilename(ImageSequencePath));
848   Объявляет — TSharedRef<FMediaSourceImageViewer> ImageViewer = MakeShared<FMediaSourceImageViewer>(ImgSource, DisplayName);
850   Если (UMediaStream* MediaStream = ImageViewer->GetMediaStream())
852     Если (IMediaStreamPlayer* StreamPlayer = MediaStream->GetPlayer().GetInterface())
855       Объявляет — FMediaStreamPlayerConfig Config = StreamPlayer->GetPlayerConfig();
856       Записывает в Config.bPlayOnOpen значение false
857       Вызывает StreamPlayer->SetPlayerConfig(Config)
859       Если (UMediaPlayer* Player = StreamPlayer->GetPlayer())
861         Вызывает FSequenceOpenHandler::Attach(Player, ImgSource, SeekFrame, [](FFrameRate& OutRate, const FFrameRate& InDefault) { return ShowFrameRatePickerDialog(OutRate, InDefault); })
871   Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
873     Вызывает Delegates->SwapAB.Execute()
874     Вызывает Delegates->SetABView.Execute()
875     Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
878   Вызывает Delegates->SetImageViewer.Execute(Position, ImageViewer)
880   Возвращает true
884 Объявляет — const EAppReturnType::Type Return = FMessageDialog::Open( EAppMsgType::OkCancel, LOCTEXT("ImportAsImageSequence", "Import as Image Media Source?") );
889 Если (Return != EAppReturnType::Ok)
891   Возвращает false
894 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
895 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("CreateAssetDialogTitle", "Save As Image Media Source")
896 Записывает в SaveAssetDialogConfig.DefaultPath значение "/Game"
897 Записывает в SaveAssetDialogConfig.DefaultAssetName значение "ImageMediaSource"
898 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
900 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
901 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
903 Если (SaveObjectPath.IsEmpty())
905   Возвращает false
908 Объявляет — const FString PackagePath = FPaths::GetBaseFilename(*SaveObjectPath, false);
910 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
912 Если (!Package)
914   Возвращает false
917 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*SaveObjectPath, true);
919 Объявляет — UImgMediaSource* ImageSequence = NewObject<UImgMediaSource>(Package, *AssetName, RF_Public | RF_Standalone | RF_Transactional);
921 Если (!ImageSequence)
923   Возвращает false
926 Вызывает ImageSequence->SetSequencePath(ImageSequencePath)
928 Вызывает FAssetRegistryModule::AssetCreated(ImageSequence)
930 Объявляет — IMediaViewerModule& MediaViewerModule = IMediaViewerModule::Get();
931 Объявляет — TSharedPtr<FMediaViewerLibraryItem> LibraryItem = MediaViewerModule.CreateLibraryItem(TNotNull<UObject*>(ImageSequence));
933 Если (!LibraryItem.IsValid())
935   Возвращает false
938 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = LibraryItem->CreateImageViewer();
940 Если (!ImageViewer.IsValid())
942   Возвращает false
945 Вызывает Package->MarkPackageDirty()
948 Если (bForceComparisonView && Position == EMediaImageViewerPosition::First)
950   Вызывает Delegates->SwapAB.Execute()
951   Вызывает Delegates->SetABView.Execute()
952   Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
955 Вызывает Delegates->SetImageViewer.Execute(Position, ImageViewer.ToSharedRef())
957 Возвращает true
```

<a id="sym-460857"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence::__anon5da833e90702

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 863 · function

```
UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence::__anon5da833e90702(FFrameRate& OutRate, const FFrameRate& InDefault)
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — []
864 Возвращает ShowFrameRatePickerDialog(OutRate, InDefault)
```

<a id="sym-460858"></a>

## UE::MediaViewer::Private::DetectImageSequence

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 960 · function

```
bool UE::MediaViewer::Private::DetectImageSequence(const FString & InFilePath,int32 & OutDroppedFrameNumber,int32 & OutFirstFrameNumber)
```

AST · строки 960–1016

```
962 Если (!HasSupportedImageExtension(InFilePath))
964   Возвращает false
967 Объявляет — const FString Extension = FPaths::GetExtension(InFilePath).ToLower();
968 Объявляет — const FString DroppedFilename = FPaths::GetCleanFilename(InFilePath);
969 Объявляет — const FString DirectoryPath = FPaths::GetPath(InFilePath);
971 Объявляет — int32 DroppedFrameNumber = 0;
972 Объявляет — FString DroppedStem;
973 Если (!GetFrameNumberAndStem(DroppedFilename, Extension, DroppedFrameNumber, DroppedStem))
975   Возвращает false
978 Объявляет — TArray<FString> FoundFiles;
979 Вызывает IFileManager::Get().FindFiles(FoundFiles, *DirectoryPath, *Extension)
981 Объявляет — int32 MatchCount = 0;
982 Объявляет — int32 FirstFrameNumber = DroppedFrameNumber;
984 Перебор — for (const FString& File : FoundFiles)
990   Объявляет — int32 SiblingFrameNumber = 0;
991   Объявляет — FString SiblingStem;
993   Если (!GetFrameNumberAndStem(File, Extension, SiblingFrameNumber, SiblingStem))
995     Возвращает false
998   Если (!SiblingStem.Equals(DroppedStem, ESearchCase::IgnoreCase))
1000     Возвращает false
1003   Операция — ++MatchCount
1004   Записывает в FirstFrameNumber значение FMath::Min(FirstFrameNumber, SiblingFrameNumber)
1008 Если (MatchCount < 2)
1010   Возвращает false
1013 Записывает в OutDroppedFrameNumber значение DroppedFrameNumber
1014 Записывает в OutFirstFrameNumber значение FirstFrameNumber
1015 Возвращает true
```

<a id="sym-460859"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::ShowFrameRatePickerDialog

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 1018 · function

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::ShowFrameRatePickerDialog(FFrameRate & OutFrameRate,const FFrameRate & InDefaultFrameRate)
```

AST · строки 1018–1045

```
1020 Если (!GEditor)
1022   Возвращает false
1025 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("ImageSequenceFrameRateTitle", "Image Sequence Frame Rate")) .ClientSize(FVector2D(350, 130)) .SupportsMinimize(false) .SupportsMaximize(false);
1031 Объявляет — TSharedRef<SImageSequenceFrameRateDialog> Dialog = SNew(SImageSequenceFrameRateDialog, Window, InDefaultFrameRate);
1034 Вызывает Window->SetContent(Dialog)
1036 Вызывает GEditor->EditorAddModalWindow(Window)
1038 Если (Dialog->WasConfirmed())
1040   Записывает в OutFrameRate значение Dialog->GetFrameRate()
1041   Возвращает true
1044 Возвращает false
```

<a id="sym-460860"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnAllowDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 1047 · function

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::OnAllowDrop(TSharedPtr<FDragDropOperation> InDragDropOperation) const
```

AST · строки 1047–1092

```
1049 Если (!InDragDropOperation.IsValid())
1051   Возвращает false
1054 Если (InDragDropOperation->IsOfType<FMediaViewerLibraryItemDragDropOperation>())
1056   Объявляет — TSharedPtr<FMediaViewerLibraryItemDragDropOperation> LibraryItemDragDropOp = StaticCastSharedPtr<FMediaViewerLibraryItemDragDropOperation>(InDragDropOperation);
1058   Если (!Delegates->GetLibrary.Execute()->GetItem(LibraryItemDragDropOp->GetGroupItem().ItemId).IsValid())
1060     Если (IsHovered())
1062       Вызывает LibraryItemDragDropOp->SetToolTip(LOCTEXT("InvalidItem", "Invalid Library Item"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1065     Возвращает false
1068   Возвращает true
1071 Если (InDragDropOperation->IsOfType<FExternalDragOperation>())
1073   Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragDropOp = StaticCastSharedPtr<FExternalDragOperation>(InDragDropOperation);
1074   Возвращает ExternalDragDropOp->HasFiles()
1077 Объявляет — const TArray<FAssetData> DroppedAssets = AssetUtil::ExtractAssetDataFromDrag(InDragDropOperation);
1078 Объявляет — const TArray<FAssetData> ValidAssets = GetAssetsWithImageViewer(DroppedAssets);
1080 Если (ValidAssets.IsEmpty())
1082   Если (InDragDropOperation->IsOfType<FDecoratedDragDropOp>())
1084     Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = StaticCastSharedPtr<FDecoratedDragDropOp>(InDragDropOperation);
1085     Вызывает DecoratedDragDropOp->SetToolTip(LOCTEXT("NotSupported", "Not Supported"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1088   Возвращает false
1091 Возвращает true
```

<a id="sym-460861"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnIsRecognized

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.cpp, строка 1094 · function

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::OnIsRecognized(TSharedPtr<FDragDropOperation> InDragDropOperation) const
```

AST · строки 1094–1114

```
1096 Если (!InDragDropOperation.IsValid())
1098   Возвращает false
1101 Если (InDragDropOperation->IsOfType<FMediaViewerLibraryItemDragDropOperation>())
1103   Возвращает true
1106 Если (InDragDropOperation->IsOfType<FExternalDragOperation>())
1108   Возвращает true
1111 Объявляет — const TArray<FAssetData> DroppedAssets = AssetUtil::ExtractAssetDataFromDrag(InDragDropOperation);
1113 Возвращает !DroppedAssets.IsEmpty()
```

<a id="sym-460862"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 22 · function

```
UE::MediaViewer::Private::SMediaViewerDropTarget::SLATE_DECLARE_WIDGET(SMediaViewerDropTarget,SCompoundWidget)
```

Границы Ctags · строки 22–28

```
28 Пустое тело функции.
```

<a id="sym-460863"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 36 · prototype

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460848)

<a id="sym-460864"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnDragLeave

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 39 · prototype

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460849)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-460865"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::GetAssetsWithImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 44 · prototype

```
TArray<FAssetData> UE::MediaViewer::Private::SMediaViewerDropTarget::GetAssetsWithImageViewer(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0461.md#sym-460850)

Комментарий исходника

```
Filters the given assets and returns the ones with a registered image viewer handler class.
```

<a id="sym-460866"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::GetDragDescriptionVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 51 · prototype

```
EVisibility UE::MediaViewer::Private::SMediaViewerDropTarget::GetDragDescriptionVisibility() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460851)

<a id="sym-460867"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnAllowDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 53 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::OnAllowDrop(TSharedPtr<FDragDropOperation> InDragDropOperation) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460860)

<a id="sym-460868"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnIsRecognized

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 55 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::OnIsRecognized(TSharedPtr<FDragDropOperation> InDragDropOperation) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460861)

<a id="sym-460869"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::OnDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 57 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerDropTarget::OnDropped(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460852)

<a id="sym-460870"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedMediaViewerOp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 64 · prototype

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedMediaViewerOp(const FMediaViewerLibraryItemDragDropOperation & InMediaViewerOp)
```

[Разбор связанной реализации](symbols-0461.md#sym-460853)

Комментарий исходника

```
Takes the dragged library item(s) and displays them in the viewer.
If one is dragged, it will replace the current image viewer.
If 2 or more are dragged, the first 2 will be put in comparison mode, replacing whatever is being shown.
```

<a id="sym-460871"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 71 · prototype

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedAssets(const TArrayView<FAssetData> InDroppedAssets)
```

[Разбор связанной реализации](symbols-0461.md#sym-460854)

Комментарий исходника

```
Takes the dragged assets and displays them in the viewer, if they have a registered image viewer handler class.
If one is dragged, it will replace the current image viewer.
If 2 or more are dragged, the first 2 will be put in comparison mode, replacing whatever is being shown.
```

<a id="sym-460872"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedFileOp

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 80 · prototype

```
void UE::MediaViewer::Private::SMediaViewerDropTarget::HandleDroppedFileOp(const FExternalDragOperation & InFileDragDropOp)
```

[Разбор связанной реализации](symbols-0461.md#sym-460855)

Комментарий исходника

```
Takes the dragged files and attempts to open them.
Single standalone images are loaded as a transient texture; numbered sequence frames and
directories use the image media player; other recognized media types use UMediaPlayer.
If one is dragged, it will replace the current image viewer.
If 2 or more are dragged, the first 2 will be put in comparison mode, replacing whatever is being shown.
```

<a id="sym-460873"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 87 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::CreateAndSetImageSequence(const FExternalDragOperation & InFileDragDropOp)
```

[Разбор связанной реализации](symbols-0461.md#sym-460856)

Комментарий исходника

```
Looks at the dragged files and determines if it can be turned into an image media source.
If it can, it will ask the user to save the asset and then open it in the media viewer.
Returns true if an asset was created.
```

<a id="sym-460874"></a>

## UE::MediaViewer::Private::SMediaViewerDropTarget::ShowFrameRatePickerDialog

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTarget.h, строка 97 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerDropTarget::ShowFrameRatePickerDialog(FFrameRate & OutFrameRate,const FFrameRate & InDefaultFrameRate=FFrameRate (24,1))
```

[Разбор связанной реализации](symbols-0461.md#sym-460859)

Комментарий исходника

```
Shows a modal dialog to let the user pick a frame rate for an image sequence.

@param OutFrameRate Receives the selected frame rate.
@param InDefaultFrameRate The frame rate to pre-select in the dialog.

@return True if the user confirmed.
```

<a id="sym-460875"></a>

## UE::MediaViewer::Private::GetFrameNumberAndStem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTargetInternal.h, строка 27 · prototype

```
bool UE::MediaViewer::Private::GetFrameNumberAndStem(const FString & InFilename,const FString & InExtension,int32 & OutFrameNumber,FString & OutStem)
```

[Разбор связанной реализации](symbols-0461.md#sym-460823)

Комментарий исходника

```
Extracts a trailing frame number and the preceding stem from a filename, ignoring the extension.
For example, "render.0042.exr" yields stem "render." and number 42.
Leading zeros are skipped when counting significant digits to avoid spurious overflow rejection
of zero-padded sequence filenames (e.g. "frame_00000042.png").
Out-params are only written on the success (true) path.

@param InFilename      Filename without path (may include extension).
@param InExtension     Extension string without the leading dot.
@param OutFrameNumber  Receives the parsed frame number on success.
@param OutStem         Receives the prefix before the digit run on success.
@return True if a valid trailing integer was found and fits in int32.
```

<a id="sym-460876"></a>

## UE::MediaViewer::Private::FindClosestCommonFrameRate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTargetInternal.h, строка 34 · prototype

```
FFrameRate UE::MediaViewer::Private::FindClosestCommonFrameRate(float InRate)
```

[Разбор связанной реализации](symbols-0461.md#sym-460822)

Комментарий исходника

```
Maps a raw float fps to the closest entry in FCommonFrameRates::GetAll().
Falls back to FFrameRate(24, 1) (the ImgMediaSource default) when the input
is non-positive or no common rate is closer than the initial 24 fps guess.
```

<a id="sym-460877"></a>

## UE::MediaViewer::Private::DetectImageSequence

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerDropTargetInternal.h, строка 46 · prototype

```
bool UE::MediaViewer::Private::DetectImageSequence(const FString & InFilePath,int32 & OutDroppedFrameNumber,int32 & OutFirstFrameNumber)
```

[Разбор связанной реализации](symbols-0461.md#sym-460858)

Комментарий исходника

```
Returns true if the file is part of a numbered image sequence (strict: every sibling
with the same extension must share the stem and have a trailing frame number, and at
least one matching sibling must exist). Out-params are only set on success.

@param InFilePath The full path to the file.
@param OutDroppedFrameNumber If a sequence is detected, the frame number of the dropped file.
@param OutFirstFrameNumber If a sequence is detected, the smallest frame number among matching siblings.
@return True if the file is part of a sequence (the dropped file plus at least one sibling).
```

<a id="sym-460878"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::SMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 21 · function

```
UE::MediaViewer::Private::SMediaViewerLibrary::SMediaViewerLibrary()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-460879"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::~SMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 25 · function

```
UE::MediaViewer::Private::SMediaViewerLibrary::~SMediaViewerLibrary()
```

AST · строки 25–31

```
27 Если (Library.IsValid())
29   Вызывает Library->GetOnChanged().RemoveAll(this)
```

<a id="sym-460880"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 33 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-460881"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 37 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::Construct(const FArguments & InArgs,const IMediaViewerLibraryWidget::FArgs & InMediaViewerLibraryArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 37–60

```
40 Записывает в GroupFilter значение InMediaViewerLibraryArgs.GroupFilter
41 Записывает в Delegates значение InDelegates
42 Записывает в Library значение IMediaViewerModule::Get().GetLibrary()
43 Вызывает Library->GetOnChanged().AddSP(this, &SMediaViewerLibrary::OnLibraryChanged)
45 Вызывает SetVisibility(EVisibility::Visible)
47 Вызывает UpdateGroups()
49 Записывает в TreeView значение SNew(STreeView<IMediaViewerLibrary::FGroupItem>) .TreeItemsSource(&Groups) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SMediaViewerLibrary::OnGenerateItemRow) .OnGetChildren(this, &SMediaViewerLibrary::OnGetChildren) .OnExpansionChanged(this, &SMediaViewerLibrary::OnGroupExpanded)
56 Операция — ChildSlot [ TreeView.ToSharedRef() ]
```

<a id="sym-460882"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::ToWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 62 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerLibrary::ToWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SharedThis(this)
```

<a id="sym-460883"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 67 · function

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewerLibrary::GetLibrary() const
```

Возвращает результат Library.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Library.ToSharedRef()
```

<a id="sym-460884"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnMouseButtonDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 72 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibrary::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает FReply::Handled()
```

<a id="sym-460885"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnLibraryChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 78 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnLibraryChanged(TSharedRef<IMediaViewerLibrary> InLibrary,IMediaViewerLibrary::EChangeType InChangeType)
```

AST · строки 78–93

```
80 Выбор ветви — switch (InChangeType)
82   Ветка IMediaViewerLibrary::EChangeType::GroupAdded
83   Ветка IMediaViewerLibrary::EChangeType::GroupRemoved
84     Вызывает UpdateGroups()
85     Выходит из ближайшего цикла или switch — break;
87   Ветка default
89     Выходит из ближайшего цикла или switch — break;
92 Вызывает TreeView->RequestListRefresh()
```

<a id="sym-460886"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::UpdateGroups

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 95 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::UpdateGroups()
```

AST · строки 95–108

```
97 Вызывает Groups.Empty(Library->GetGroups().Num())
99 Объявляет — TSharedRef<const IMediaViewerLibrary> ConstLibrary = Library.ToSharedRef();
101 Перебор — for (const TSharedRef<const FMediaViewerLibraryGroup>& Group : Library->GetGroups())
103   Если (!GroupFilter.IsBound() || GroupFilter.Execute(ConstLibrary, Group))
105     Вызывает Groups.Add({Group->GetId(), FGuid()})
```

<a id="sym-460887"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGenerateItemRow

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 110 · function

```
TSharedRef<class ITableRow> UE::MediaViewer::Private::SMediaViewerLibrary::OnGenerateItemRow(IMediaViewerLibrary::FGroupItem InEntry,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 110–119

```
113 Если (InEntry.ItemId.IsValid())
115   Возвращает SNew(SMediaViewerLibraryItem, InOwningTable, Library.ToSharedRef(), InEntry, Delegates.ToSharedRef())
118 Возвращает SNew(SMediaViewerLibraryGroup, InOwningTable, Library.ToSharedRef(), InEntry.GroupId)
```

<a id="sym-460888"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGetChildren

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 121 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnGetChildren(IMediaViewerLibrary::FGroupItem InParent,TArray<IMediaViewerLibrary::FGroupItem> & OutChildren)
```

AST · строки 121–149

```
123 Если (InParent.ItemId.IsValid())
125   Завершает вызов без значения
128 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(InParent.GroupId);
130 Если (!Group.IsValid())
132   Завершает вызов без значения
135 Если (Group->IsDynamic())
137   Вызывает StaticCastSharedPtr<FMediaViewerLibraryDynamicGroup>(Group)->UpdateItems()
140 Вызывает OutChildren.Reserve(OutChildren.Num() + Group->GetItems().Num())
142 Перебор — for (const FGuid& ItemId : Group->GetItems())
144   Если (Library->GetItem(ItemId).IsValid())
146     Вызывает OutChildren.Add({ InParent.GroupId, ItemId })
```

<a id="sym-460889"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGroupExpanded

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.cpp, строка 151 · function

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnGroupExpanded(IMediaViewerLibrary::FGroupItem InGroup,bool bExpanded)
```

AST · строки 151–164

```
153 Если (InGroup.ItemId.IsValid())
155   Завершает вызов без значения
158 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(InGroup.GroupId);
160 Если (Group.IsValid() && Group->IsDynamic())
162   Вызывает StaticCastSharedPtr<FMediaViewerLibraryDynamicGroup>(Group)->UpdateItems()
```

<a id="sym-460890"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::SLATE_BEGIN_ARGS

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 32 · function

```
UE::MediaViewer::Private::SMediaViewerLibrary::SLATE_BEGIN_ARGS(SMediaViewerLibrary)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-460891"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::SMediaViewerLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 36 · prototype

```
SLATE_END_ARGS () UE::MediaViewer::Private::SMediaViewerLibrary::SMediaViewerLibrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-460892"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 40 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibrary::Construct(const FArguments & InArgs,const FArgs & InMediaViewerLibraryArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

Реализация для этой записи пока не установлена.

<a id="sym-460893"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnLibraryChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 42 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnLibraryChanged(TSharedRef<IMediaViewerLibrary> InLibrary,IMediaViewerLibrary::EChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0461.md#sym-460885)

<a id="sym-460894"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::ToWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerLibrary::ToWidget()
```

[Разбор связанной реализации](symbols-0461.md#sym-460882)

Комментарий исходника

```
~ Begin IMediaViewerLibraryWidget
```

<a id="sym-460895"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 46 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewerLibrary::GetLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460883)

<a id="sym-460896"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnMouseButtonDown

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 50 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibrary::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460884)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-460897"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::UpdateGroups

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 60 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibrary::UpdateGroups()
```

[Разбор связанной реализации](symbols-0461.md#sym-460886)

<a id="sym-460898"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGenerateItemRow

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 62 · prototype

```
TSharedRef<class ITableRow> UE::MediaViewer::Private::SMediaViewerLibrary::OnGenerateItemRow(IMediaViewerLibrary::FGroupItem InEntry,const TSharedRef<STableViewBase> & InOwningTable)
```

[Разбор связанной реализации](symbols-0461.md#sym-460887)

<a id="sym-460899"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGetChildren

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 65 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnGetChildren(IMediaViewerLibrary::FGroupItem InParent,TArray<IMediaViewerLibrary::FGroupItem> & OutChildren)
```

[Разбор связанной реализации](symbols-0461.md#sym-460888)

<a id="sym-460900"></a>

## UE::MediaViewer::Private::SMediaViewerLibrary::OnGroupExpanded

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibrary.h, строка 67 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibrary::OnGroupExpanded(IMediaViewerLibrary::FGroupItem InGroup,bool bExpanded)
```

[Разбор связанной реализации](symbols-0461.md#sym-460889)

<a id="sym-460901"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::SMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 31 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryGroup::SMediaViewerLibraryGroup()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-460902"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 35 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-460903"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 39 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwningTable,const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGroupId)
```

AST · строки 39–152

```
42 Записывает в LibraryWeak значение InLibrary
43 Записывает в GroupId значение InGroupId
45 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = InLibrary->GetGroup(InGroupId);
47 Объявляет — TSharedRef<SHorizontalBox> Inner = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.f, 5.f, 5.f, 5.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMediaViewerLibraryGroup::GetGroupName) .ToolTipText(Group->ToolTip) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ];
59 Если (Group->IsDynamic())
61   Объявляет — const FButtonStyle& ButtonStyle = FMediaViewerStyle::Get().GetWidgetStyle<FButtonStyle>("LibraryButtons");
63   Операция — Inner->AddSlot() .AutoWidth() .Padding(0.f, 4.f, 5.f, 4.f) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(1.f, 3.f)) .OnClicked(this, &SMediaViewerLibraryGroup::OnRefreshButtonClicked) .ButtonStyle(&ButtonStyle) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SourceControl.Actions.Refresh")) .ToolTipText(LOCTEXT("RefreshGroupToolTip", "Refresh the members of this dynamic group.")) .DesiredSizeOverride(FVector2D(12)) ] ]
80   Операция — Inner->AddSlot() .AutoWidth() .Padding(0.f, 4.f, 5.f, 4.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Lock")) .ToolTipText(LOCTEXT("DynamicGroupToolTip", "This group is generated dynamically. Items cannot be added or removed.")) .DesiredSizeOverride(FVector2D(12)) ]
91 Иначе
91   Если (InLibrary->CanRemoveGroup(Group->GetId()))
93     Объявляет — const FButtonStyle& ButtonStyle = FMediaViewerStyle::Get().GetWidgetStyle<FButtonStyle>("LibraryButtons");
95     Операция — Inner->AddSlot() .AutoWidth() .Padding(0.f, 4.f, 5.f, 4.f) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(1.f, 3.f)) .OnClicked(this, &SMediaViewerLibraryGroup::OnRemoveButtonClicked) .ButtonStyle(&ButtonStyle) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(12)) .ToolTipText(LOCTEXT("DeleteGroupTooltip", "Remove this group.")) ] ]
112   Иначе
112     Если (Group->GetId() == InLibrary->GetHistoryGroupId())
114       Объявляет — const FButtonStyle& ButtonStyle = FMediaViewerStyle::Get().GetWidgetStyle<FButtonStyle>("LibraryButtons");
116       Операция — Inner->AddSlot() .AutoWidth() .Padding(0.f, 4.f, 5.f, 4.f) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(1.f, 3.f)) .OnClicked(this, &SMediaViewerLibraryGroup::OnRemoveButtonClicked) .ButtonStyle(&ButtonStyle) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(12)) .ToolTipText(LOCTEXT("EmptyHistoryGroup", "Remove all items from the history.")) ] ]
134 Объявляет — TSharedRef<SWidget> Box = SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FStyleColors::Panel.GetSpecifiedColor()) ] + SOverlay::Slot() [ Inner ];
145 Вызывает FSuperType::Construct( FSuperType::FArguments() .ShowWires(false) .ShowSelection(false) .Content()[Box], InOwningTable )
```

<a id="sym-460904"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDragEnter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 154 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDragEnter(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

AST · строки 154–192

```
156 Вызывает FSuperType::OnDragEnter(InMyGeometry, InEvent)
158 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
160 Если (!Library.IsValid())
162   Завершает вызов без значения
165 Объявляет — TSharedPtr<FMediaViewerLibrary> LibraryImpl = StaticCastSharedPtr<FMediaViewerLibrary>(Library);
167 Если (!LibraryImpl->CanDragDropGroup(GroupId))
169   Завершает вызов без значения
172 Если (TSharedPtr<FMediaViewerLibraryItemDragDropOperation> ItemDragDrop = InEvent.GetOperationAs<FMediaViewerLibraryItemDragDropOperation>())
174   Если (!CanAcceptLibraryItem(ItemDragDrop->GetGroupItem()))
176     Завершает вызов без значения
179 Иначе
179   Если (TSharedPtr<FAssetDragDropOp> AssetDragDrop = InEvent.GetOperationAs<FAssetDragDropOp>())
181     Если (!CanAcceptAssets(AssetDragDrop->GetAssets()))
183       Завершает вызов без значения
186   Иначе
188     Завершает вызов без значения
191 Вызывает SetItemDropZone(EItemDropZone::OntoItem)
```

<a id="sym-460905"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 194 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

AST · строки 194–226

```
196 Вызывает SetItemDropZone(TOptional<EItemDropZone>())
198 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
200 Если (!Library.IsValid())
202   Возвращает FSuperType::OnDrop(InMyGeometry, InEvent)
205 Объявляет — TSharedPtr<FMediaViewerLibrary> LibraryImpl = StaticCastSharedPtr<FMediaViewerLibrary>(Library);
207 Если (!LibraryImpl->CanDragDropGroup(GroupId))
209   Возвращает FSuperType::OnDrop(InMyGeometry, InEvent)
212 Если (TSharedPtr<FMediaViewerLibraryItemDragDropOperation> ItemDragDrop = InEvent.GetOperationAs<FMediaViewerLibraryItemDragDropOperation>())
214   Вызывает OnLibraryItemDropped(ItemDragDrop->GetGroupItem())
216 Иначе
216   Если (TSharedPtr<FAssetDragDropOp> AssetDragDrop = InEvent.GetOperationAs<FAssetDragDropOp>())
218     Вызывает OnAssetsDropped(AssetDragDrop->GetAssets())
220   Иначе
222     Возвращает FSuperType::OnDrop(InMyGeometry, InEvent)
225 Возвращает FReply::Handled()
```

<a id="sym-460906"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::GetGroupName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 228 · function

```
FText UE::MediaViewer::Private::SMediaViewerLibraryGroup::GetGroupName() const
```

AST · строки 228–239

```
230 Если (TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin())
232   Если (TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(GroupId))
234     Возвращает FText::Format(INVTEXT("{0} ({1})"), Group->Name, FText::AsNumber(Group->GetItems().Num()))
238 Возвращает LOCTEXT("Error", "Error")
```

<a id="sym-460907"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRemoveButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 241 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRemoveButtonClicked()
```

AST · строки 241–267

```
243 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
245 Если (!Library.IsValid())
247   Возвращает FReply::Handled()
250 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(GroupId);
252 Если (!Group.IsValid())
254   Возвращает FReply::Handled()
257 Если (Group->GetId() == Library->GetHistoryGroupId())
259   Вызывает Library->EmptyGroup(Group->GetId())
261 Иначе
261   Если (Library->CanRemoveGroup(Group->GetId()))
263     Вызывает Library->RemoveGroup(Group->GetId())
266 Возвращает FReply::Handled()
```

<a id="sym-460908"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRefreshButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 269 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRefreshButtonClicked()
```

AST · строки 269–288

```
271 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
273 Если (!Library.IsValid())
275   Возвращает FReply::Handled()
278 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(GroupId);
280 Если (!Group.IsValid() || !Group->IsDynamic())
282   Возвращает FReply::Handled()
285 Вызывает StaticCastSharedPtr<FMediaViewerLibraryDynamicGroup>(Group)->UpdateItems()
287 Возвращает FReply::Handled()
```

<a id="sym-460909"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 290 · function

```
bool UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptLibraryItem(const IMediaViewerLibrary::FGroupItem & InDraggedGroupItem) const
```

AST · строки 290–317

```
292 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
294 Если (!Library.IsValid())
296   Возвращает false
299 Если (GroupId == Library->GetHistoryGroupId())
301   Возвращает false
304 Объявляет — TSharedPtr<FMediaViewerLibrary> LibraryImpl = StaticCastSharedPtr<FMediaViewerLibrary>(Library);
306 Если (!LibraryImpl->CanDragDropGroup(GroupId))
308   Возвращает false
311 Если (!LibraryImpl->CanDragDropItem(InDraggedGroupItem))
313   Возвращает false
316 Возвращает true
```

<a id="sym-460910"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnLibraryItemDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 319 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnLibraryItemDropped(const IMediaViewerLibrary::FGroupItem & InDroppedGroupItem) const
```

AST · строки 319–349

```
321 Если (!CanAcceptLibraryItem(InDroppedGroupItem))
323   Завершает вызов без значения
327 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
329 Если (GroupId == InDroppedGroupItem.GroupId)
331   Вызывает Library->MoveItemWithinGroup(InDroppedGroupItem, Library->GetGroup(GroupId)->GetItems().Num())
333 Иначе
333   Если (InDroppedGroupItem.GroupId != Library->GetHistoryGroupId())
335     Вызывает Library->MoveItemToGroup(InDroppedGroupItem, GroupId)
337   Иначе
339     Если (TSharedPtr<FMediaViewerLibraryItem> Item = Library->GetItem(InDroppedGroupItem.ItemId))
341       Если (TSharedPtr<FMediaViewerLibraryGroup> CurrentGroup = Library->GetItemGroup(InDroppedGroupItem.ItemId))
343         Вызывает CurrentGroup->RemoveItem(InDroppedGroupItem.ItemId)
346       Вызывает Library->AddItemToGroup(Item.ToSharedRef(), GroupId)
```

<a id="sym-460911"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 351 · function

```
bool UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptAssets(TConstArrayView<FAssetData> InAssetData) const
```

AST · строки 351–380

```
353 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
355 Если (!Library.IsValid())
357   Возвращает false
360 Объявляет — IMediaViewerModule& Module = IMediaViewerModule::Get();
362 Перебор — for (const FAssetData& AssetData : InAssetData)
364   Объявляет — TSharedPtr<FMediaViewerLibraryItem> NewItem = Module.CreateLibraryItem(AssetData);
366   Если (!NewItem.IsValid())
368     Переходит к следующей итерации — continue;
371   Если (Library->FindItemByValue(NewItem->GetItemType(), NewItem->GetStringValue()))
373     Переходит к следующей итерации — continue;
376   Возвращает true
379 Возвращает false
```

<a id="sym-460912"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnAssetsDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.cpp, строка 382 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnAssetsDropped(TConstArrayView<FAssetData> InAssetData)
```

AST · строки 382–400

```
385 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
386 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(GroupId);
388 Объявляет — IMediaViewerModule& Module = IMediaViewerModule::Get();
390 Цикл — for (int32 Index = InAssetData.Num() - 1; Index >= 0; --Index)
392   Если (TSharedPtr<FMediaViewerLibraryItem> NewItem = Module.CreateLibraryItem(InAssetData[Index]))
394     Если (!Library->FindItemByValue(NewItem->GetItemType(), NewItem->GetStringValue()).IsValid())
396       Вызывает Library->AddItemToGroup(NewItem.ToSharedRef(), Group->GetId())
```

<a id="sym-460913"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 28 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryGroup::SLATE_DECLARE_WIDGET(SMediaViewerLibraryGroup,SCompoundWidget)
```

Границы Ctags · строки 28–31

```
31 Пустое тело функции.
```

<a id="sym-460914"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::SMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 35 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryGroup::SMediaViewerLibraryGroup()
```

[Разбор связанной реализации](symbols-0461.md#sym-460901)

<a id="sym-460915"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::~SMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 37 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryGroup::~SMediaViewerLibraryGroup()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460916"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 39 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwningTable,const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InGroupId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460903)

<a id="sym-460917"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDragEnter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 43 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDragEnter(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460904)

Комментарий исходника

```
~ Begin STableRow
```

<a id="sym-460918"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 44 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460905)

<a id="sym-460919"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::GetGroupName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 51 · prototype

```
FText UE::MediaViewer::Private::SMediaViewerLibraryGroup::GetGroupName() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460906)

<a id="sym-460920"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRemoveButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 53 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRemoveButtonClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460907)

<a id="sym-460921"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRefreshButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 55 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnRefreshButtonClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460908)

<a id="sym-460922"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 57 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptLibraryItem(const IMediaViewerLibrary::FGroupItem & InDraggedGroupItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460909)

<a id="sym-460923"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnLibraryItemDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 58 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnLibraryItemDropped(const IMediaViewerLibrary::FGroupItem & InDroppedGroupItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460910)

<a id="sym-460924"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 60 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerLibraryGroup::CanAcceptAssets(TConstArrayView<FAssetData> InAssetData) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460911)

<a id="sym-460925"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnAssetsDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryGroup.h, строка 61 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryGroup::OnAssetsDropped(TConstArrayView<FAssetData> InAssetData)
```

[Разбор связанной реализации](symbols-0461.md#sym-460912)

<a id="sym-460926"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::SMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 35 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryItem::SMediaViewerLibraryItem()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-460927"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 39 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-460928"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 43 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwningTable,const TSharedRef<IMediaViewerLibrary> & InLibrary,const IMediaViewerLibrary::FGroupItem & InGroupItem,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 43–204

```
47 Записывает в LibraryWeak значение InLibrary
48 Записывает в GroupItem значение InGroupItem
49 Записывает в Delegates значение InDelegates
52 Записывает в Item значение InLibrary->GetItem(InGroupItem.ItemId)
54 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = InLibrary->GetGroup(GroupItem.GroupId);
56 Вызывает SetCursor(EMouseCursor::Hand)
58 Записывает в ThumbnailBrush значение Item->CreateThumbnail()
60 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 5.f, 5.f, 5.f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SImage) .Image(this, &SMediaViewerLibraryItem::GetThumbnail) .DesiredSizeOverride(FVector2D(36.f)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SColorBlock) .Size(FVector2D(40.f, 2.f)) .Color(Item->GetItemTypeColor().GetSpecifiedColor()) .CornerRadius(FVector4(0.f, 0.f, 2.f, 2.f)) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(3.f, 5.f, 0.f, 5.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(STextBlock) .Text(Item->Name) .ToolTipText(Item->ToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Item->GetItemTypeDisplayName()) ] ];
114 Объявляет — const FButtonStyle& ButtonStyle = FMediaViewerStyle::Get().GetWidgetStyle<FButtonStyle>("LibraryButtonStyle");
115 Объявляет — const FCheckBoxStyle& CheckBoxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.SectionButton");
117 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 5.f, 0.f, 5.f) [ SNew(SCheckBox) .Style(&CheckBoxStyle) .Visibility(this, &SMediaViewerLibraryItem::GetHoveredOrActiveVisibility) .Padding(FMargin(9.f, 5.f)) .IsChecked(this, &SMediaViewerLibraryItem::IsActiveState, EMediaImageViewerPosition::First) .OnCheckStateChanged(this, &SMediaViewerLibraryItem::OnUseButtonClicked, EMediaImageViewerPosition::First) [ SNew(STextBlock) .Text(INVTEXT("A")) .ToolTipText(LOCTEXT("SetA", "Set as A image.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
136 Операция — Box->AddSlot() .AutoWidth() .Padding(3.f, 5.f, 3.f, 5.f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(&CheckBoxStyle) .Visibility(this, &SMediaViewerLibraryItem::GetHoveredOrActiveVisibility) .Padding(FMargin(9.f, 5.f)) .IsChecked(this, &SMediaViewerLibraryItem::IsActiveState, EMediaImageViewerPosition::Second) .OnCheckStateChanged(this, &SMediaViewerLibraryItem::OnUseButtonClicked, EMediaImageViewerPosition::Second) [ SNew(STextBlock) .Text(INVTEXT("B")) .ToolTipText(LOCTEXT("SetB", "Set as B image.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
155 Если (InLibrary->CanRemoveItemFromGroup(InGroupItem))
157   Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 5.f, 3.f, 5.f) [ SNew(SButton) .Visibility(this, &SMediaViewerLibraryItem::GetHoveredOrActiveVisibility) .ContentPadding(FMargin(3.f, 5.f, 3.f, 6.f)) .OnClicked(this, &SMediaViewerLibraryItem::OnRemoveButtonClicked) .ButtonStyle(&ButtonStyle) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ToolTipText(LOCTEXT("RemoveImage", "Remove this from the Library.")) .DesiredSizeOverride(FVector2D(12)) ] ]
176 Объявляет — TSharedRef<SOverlay> Overlay = SNew(SOverlay) + SOverlay::Slot() .Padding(0.f, 0.f, 2.f, 0.f) [ SNew(SColorBlock) .Color(this, &SMediaViewerLibraryItem::GetBorderColor) .CornerRadius(2.f) ] + SOverlay::Slot() .Padding(2.f, 2.f, 4.f, 2.f) [ SNew(SColorBlock) .Color(this, &SMediaViewerLibraryItem::GetFillColor) ] + SOverlay::Slot() .Padding(6.f, 2.f, 4.f, 2.f) [ Box ];
196 Вызывает FSuperType::Construct( FSuperType::FArguments() .OnDragDetected(this, &SMediaViewerLibraryItem::OnDragDetected) .ShowWires(false) .ShowSelection(false) .Content()[Overlay], InOwningTable )
```

<a id="sym-460929"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetBorderColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 206 · function

```
FLinearColor UE::MediaViewer::Private::SMediaViewerLibraryItem::GetBorderColor() const
```

AST · строки 206–217

```
208 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
210   Если (IsActive(static_cast<EMediaImageViewerPosition>(Index)))
212     Возвращает FStyleColors::Primary.GetSpecifiedColor()
216 Возвращает GetFillColor()
```

<a id="sym-460930"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetFillColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 219 · function

```
FLinearColor UE::MediaViewer::Private::SMediaViewerLibraryItem::GetFillColor() const
```

AST · строки 219–227

```
221 Если (IsHovered())
223   Возвращает FStyleColors::Panel.GetSpecifiedColor()
226 Возвращает FStyleColors::Background.GetSpecifiedColor()
```

<a id="sym-460931"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActive

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 229 · function

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActive(EMediaImageViewerPosition InPosition) const
```

AST · строки 229–237

```
231 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(InPosition))
233   Возвращает ImageViewer->GetInfo().Id == Item->GetId()
236 Возвращает false
```

<a id="sym-460932"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetHoveredOrActiveVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 239 · function

```
EVisibility UE::MediaViewer::Private::SMediaViewerLibraryItem::GetHoveredOrActiveVisibility() const
```

AST · строки 239–255

```
241 Если (IsHovered())
243   Возвращает EVisibility::Visible
246 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
248   Если (IsActive(static_cast<EMediaImageViewerPosition>(Index)))
250     Возвращает EVisibility::Visible
254 Возвращает EVisibility::Collapsed
```

<a id="sym-460933"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 257 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::SetImageViewer(EMediaImageViewerPosition InPosition)
```

AST · строки 257–272

```
259 Если (!Item.IsValid())
261   Завершает вызов без значения
264 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Item->CreateImageViewer();
266 Если (!ImageViewer.IsValid())
268   Завершает вызов без значения
271 Вызывает Delegates->SetImageViewer.Execute(InPosition, ImageViewer.ToSharedRef())
```

<a id="sym-460934"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::ClearImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 274 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::ClearImageViewer(EMediaImageViewerPosition InPosition)
```

Передаёт управление Delegates->ClearImageViewer.Execute с аргументами InPosition. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает Delegates->ClearImageViewer.Execute(InPosition)
```

<a id="sym-460935"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActiveState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 279 · function

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActiveState(EMediaImageViewerPosition InPosition) const
```

AST · строки 279–287

```
281 Если (IsActive(InPosition))
283   Возвращает ECheckBoxState::Checked
286 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-460936"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnUseButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 289 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnUseButtonClicked(ECheckBoxState InCheckState,EMediaImageViewerPosition InPosition)
```

AST · строки 289–305

```
291 Выбор ветви — switch (InCheckState)
293   Ветка ECheckBoxState::Checked
294     Вызывает SetImageViewer(InPosition)
295     Выходит из ближайшего цикла или switch — break;
297   Ветка ECheckBoxState::Unchecked
298     Вызывает ClearImageViewer(InPosition)
299     Выходит из ближайшего цикла или switch — break;
301   Ветка default
303     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-460937"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnRemoveButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 307 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnRemoveButtonClicked()
```

AST · строки 307–319

```
309 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
311 Если (!Library.IsValid())
313   Возвращает FReply::Handled()
316 Вызывает Library->RemoveItemFromGroup(GroupItem)
318 Возвращает FReply::Handled()
```

<a id="sym-460938"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragDetected

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 321 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 321–347

```
323 Если (!Item.IsValid())
325   Возвращает FReply::Handled()
328 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
330 Если (!Library.IsValid())
332   Возвращает FReply::Handled()
335 Если (Item->AsAsset())
337   Возвращает FReply::Handled().BeginDragDrop(MakeShared<FMediaViewerLibraryItemAssetDragDropOperation>( Library.ToSharedRef(), GroupItem ))
343 Возвращает FReply::Handled().BeginDragDrop(MakeShared<FMediaViewerLibraryItemDragDropOperation>( Library.ToSharedRef(), GroupItem ))
```

<a id="sym-460939"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 349 · function

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptLibraryItem(const IMediaViewerLibrary::FGroupItem & InDraggedGroupItem) const
```

AST · строки 349–395

```
351 Если (InDraggedGroupItem.ItemId == GroupItem.ItemId)
353   Возвращает false
356 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
358 Если (!Library.IsValid())
360   Возвращает false
363 Если (GroupItem.GroupId == Library->GetHistoryGroupId())
365   Возвращает false
368 Объявляет — TSharedPtr<FMediaViewerLibrary> LibraryImpl = StaticCastSharedPtr<FMediaViewerLibrary>(Library);
370 Если (!LibraryImpl->CanDragDropGroup(GroupItem.GroupId))
372   Возвращает false
375 Если (!LibraryImpl->CanDragDropGroup(InDraggedGroupItem.GroupId))
377   Возвращает false
380 Объявляет — TSharedPtr<FMediaViewerLibraryItem> DraggedItem = Library->GetItem(InDraggedGroupItem.ItemId);
382 Если (!DraggedItem.IsValid())
384   Возвращает false
387 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> MyGroup = Library->GetGroup(GroupItem.GroupId);
389 Если (!MyGroup.IsValid())
391   Возвращает false
394 Возвращает MyGroup->GetId() != Library->GetHistoryGroupId()
```

<a id="sym-460940"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnLibraryItemDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 397 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnLibraryItemDropped(const IMediaViewerLibrary::FGroupItem & InDroppedGroupItem) const
```

AST · строки 397–444

```
399 Если (!CanAcceptLibraryItem(InDroppedGroupItem))
401   Завершает вызов без значения
405 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
406 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> MyGroup = Library->GetGroup(GroupItem.GroupId);
407 Объявляет — const int32 MyGroupIndex = MyGroup->FindItemIndex(GroupItem.ItemId);
410 Если (InDroppedGroupItem.GroupId == GroupItem.GroupId)
412   Вызывает Library->MoveItemWithinGroup( InDroppedGroupItem, GetItemDropZone().Get(EItemDropZone::OntoItem) == EItemDropZone::AboveItem ? MyGroupIndex : MyGroupIndex + 1 )
419 Иначе
419   Если (InDroppedGroupItem.GroupId != Library->GetHistoryGroupId())
421     Вызывает Library->MoveItemToGroup( InDroppedGroupItem, GroupItem.GroupId, GetItemDropZone().Get(EItemDropZone::OntoItem) == EItemDropZone::AboveItem ? MyGroupIndex : MyGroupIndex + 1 )
429   Иначе
431     Если (TSharedPtr<FMediaViewerLibraryGroup> CurrentGroup = Library->GetItemGroup(InDroppedGroupItem.ItemId))
433       Вызывает CurrentGroup->RemoveItem(InDroppedGroupItem.ItemId)
436     Вызывает Library->AddItemToGroup( Library->GetItem(InDroppedGroupItem.ItemId).ToSharedRef(), GroupItem.GroupId, GetItemDropZone().Get(EItemDropZone::OntoItem) == EItemDropZone::AboveItem ? MyGroupIndex : MyGroupIndex + 1 )
```

<a id="sym-460941"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragEnter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 446 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragEnter(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

AST · строки 446–488

```
448 Вызывает FSuperType::OnDragEnter(InMyGeometry, InEvent)
450 Если (TSharedPtr<FMediaViewerLibraryItemDragDropOperation> ItemDragDrop = InEvent.GetOperationAs<FMediaViewerLibraryItemDragDropOperation>())
452   Если (!CanAcceptLibraryItem(ItemDragDrop->GetGroupItem()))
454     Завершает вызов без значения
457 Иначе
457   Если (TSharedPtr<FAssetDragDropOp> AssetDragDrop = InEvent.GetOperationAs<FAssetDragDropOp>())
459     Если (!CanAcceptAssets(AssetDragDrop->GetAssets()))
461       Завершает вызов без значения
464   Иначе
466     Завершает вызов без значения
469 Объявляет — const float Top = GetTickSpaceGeometry().AbsolutePosition.Y;
470 Объявляет — const float Bottom = Top + GetTickSpaceGeometry().GetAbsoluteSize().Y;
471 Объявляет — const float Mouse = InEvent.GetScreenSpacePosition().Y;
473 Если (Mouse > Top && Mouse < Bottom)
475   Если (Mouse < (Top + 5))
477     Вызывает SetItemDropZone(EItemDropZone::AboveItem)
479   Иначе
479     Если (Mouse > (Bottom - 5))
481       Вызывает SetItemDropZone(EItemDropZone::BelowItem)
483     Иначе
485       Вызывает SetItemDropZone(EItemDropZone::OntoItem)
```

<a id="sym-460942"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 490 · function

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

AST · строки 490–506

```
492 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDrop = InEvent.GetOperationAs<FAssetDragDropOp>();
494 Если (TSharedPtr<FMediaViewerLibraryItemDragDropOperation> ItemDragDrop = InEvent.GetOperationAs<FMediaViewerLibraryItemDragDropOperation>())
496   Вызывает OnLibraryItemDropped(ItemDragDrop->GetGroupItem())
498 Иначе
498   Если (AssetDragDrop.IsValid())
500     Вызывает OnAssetsDropped(AssetDragDrop->GetAssets())
503 Вызывает SetItemDropZone(TOptional<EItemDropZone>())
505 Возвращает FReply::Handled()
```

<a id="sym-460943"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 508 · function

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptAssets(TConstArrayView<FAssetData> InAssetData) const
```

AST · строки 508–537

```
510 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
512 Если (!Library.IsValid())
514   Возвращает false
517 Объявляет — IMediaViewerModule& Module = IMediaViewerModule::Get();
519 Перебор — for (const FAssetData& AssetData : InAssetData)
521   Объявляет — TSharedPtr<FMediaViewerLibraryItem> NewItem = Module.CreateLibraryItem(AssetData);
523   Если (!NewItem.IsValid())
525     Переходит к следующей итерации — continue;
528   Если (Library->FindItemByValue(NewItem->GetItemType(), NewItem->GetStringValue()))
530     Переходит к следующей итерации — continue;
533   Возвращает true
536 Возвращает false
```

<a id="sym-460944"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnAssetsDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 539 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnAssetsDropped(TConstArrayView<FAssetData> InAssetData)
```

AST · строки 539–577

```
542 Объявляет — TSharedPtr<IMediaViewerLibrary> Library = LibraryWeak.Pin();
544 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> Group = Library->GetGroup(GroupItem.GroupId);
546 Если (!Group.IsValid())
548   Завершает вызов без значения
551 Объявляет — const int32 ItemIndex = Group->FindItemIndex(GroupItem.ItemId);
553 Если (ItemIndex == INDEX_NONE)
555   Завершает вызов без значения
558 Объявляет — IMediaViewerModule& Module = IMediaViewerModule::Get();
559 Объявляет — const EItemDropZone DropZone = GetItemDropZone().Get(EItemDropZone::OntoItem);
561 Цикл — for (int32 Index = InAssetData.Num() - 1; Index >= 0; --Index)
563   Если (TSharedPtr<FMediaViewerLibraryItem> NewItem = Module.CreateLibraryItem(InAssetData[Index]))
565     Если (!Library->FindItemByValue(NewItem->GetItemType(), NewItem->GetStringValue()).IsValid())
567       Вызывает Library->AddItemToGroup( NewItem.ToSharedRef(), GroupItem.GroupId, DropZone == EItemDropZone::AboveItem ? ItemIndex : ItemIndex + 1 )
```

<a id="sym-460945"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.cpp, строка 579 · function

```
const FSlateBrush * UE::MediaViewer::Private::SMediaViewerLibraryItem::GetThumbnail() const
```

AST · строки 579–592

```
581 Если (ThumbnailBrush.IsValid())
583   Объявляет — UObject* ResourceObject = ThumbnailBrush->GetResourceObject();
585   Если (ResourceObject && ResourceObject->IsValidLowLevel() && IsValid(ResourceObject))
587     Возвращает ThumbnailBrush.Get()
591 Возвращает FAppStyle::Get().GetBrush("SourceControl.StatusIcon.Unknown")
```

<a id="sym-460946"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 32 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryItem::SLATE_DECLARE_WIDGET(SMediaViewerLibraryItem,SCompoundWidget)
```

Границы Ctags · строки 32–35

```
35 Пустое тело функции.
```

<a id="sym-460947"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::SMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 39 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryItem::SMediaViewerLibraryItem()
```

[Разбор связанной реализации](symbols-0461.md#sym-460926)

<a id="sym-460948"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::~SMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 41 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryItem::~SMediaViewerLibraryItem()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460949"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 43 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwningTable,const TSharedRef<IMediaViewerLibrary> & InLibrary,const IMediaViewerLibrary::FGroupItem & InGroupItem,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460928)

<a id="sym-460950"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragEnter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 48 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragEnter(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460941)

Комментарий исходника

```
~ Begin STableRow
```

<a id="sym-460951"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDrop

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 49 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460942)

<a id="sym-460952"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetBorderColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 59 · prototype

```
FLinearColor UE::MediaViewer::Private::SMediaViewerLibraryItem::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460929)

<a id="sym-460953"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetFillColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 61 · prototype

```
FLinearColor UE::MediaViewer::Private::SMediaViewerLibraryItem::GetFillColor() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460930)

<a id="sym-460954"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActive

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 63 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActive(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460931)

<a id="sym-460955"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetHoveredOrActiveVisibility

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 65 · prototype

```
EVisibility UE::MediaViewer::Private::SMediaViewerLibraryItem::GetHoveredOrActiveVisibility() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460932)

<a id="sym-460956"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 67 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::SetImageViewer(EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460933)

<a id="sym-460957"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::ClearImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 69 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::ClearImageViewer(EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460934)

<a id="sym-460958"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActiveState

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 71 · prototype

```
ECheckBoxState UE::MediaViewer::Private::SMediaViewerLibraryItem::IsActiveState(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460935)

<a id="sym-460959"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnUseButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 72 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnUseButtonClicked(ECheckBoxState InCheckState,EMediaImageViewerPosition InPosition)
```

[Разбор связанной реализации](symbols-0461.md#sym-460936)

<a id="sym-460960"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnRemoveButtonClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 74 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnRemoveButtonClicked()
```

[Разбор связанной реализации](symbols-0461.md#sym-460937)

<a id="sym-460961"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragDetected

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 76 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerLibraryItem::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0461.md#sym-460938)

<a id="sym-460962"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 78 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptLibraryItem(const IMediaViewerLibrary::FGroupItem & InDraggedGroupItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460939)

<a id="sym-460963"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnLibraryItemDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 79 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnLibraryItemDropped(const IMediaViewerLibrary::FGroupItem & InDroppedGroupItem) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460940)

<a id="sym-460964"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptAssets

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 81 · prototype

```
bool UE::MediaViewer::Private::SMediaViewerLibraryItem::CanAcceptAssets(TConstArrayView<FAssetData> InAssetData) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460943)

<a id="sym-460965"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::OnAssetsDropped

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 82 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryItem::OnAssetsDropped(TConstArrayView<FAssetData> InAssetData)
```

[Разбор связанной реализации](symbols-0461.md#sym-460944)

<a id="sym-460966"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryItem::GetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryItem.h, строка 84 · prototype

```
const FSlateBrush * UE::MediaViewer::Private::SMediaViewerLibraryItem::GetThumbnail() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460945)

<a id="sym-460967"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SMediaViewerLibraryPrivate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.cpp, строка 22 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SMediaViewerLibraryPrivate()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-460968"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.cpp, строка 26 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryPrivate::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-460969"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.cpp, строка 30 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryPrivate::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 30–39

```
32 Объявляет — IMediaViewerLibraryWidget::FArgs Args;
33 Записывает в Args.GroupFilter значение InArgs._GroupFilter
35 Операция — ChildSlot [ SAssignNew(Library, SMediaViewerLibrary, Args, InDelegates) ]
```

<a id="sym-460970"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.cpp, строка 41 · function

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewerLibraryPrivate::GetLibrary() const
```

Возвращает результат Library->GetLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Library->GetLibrary()
```

<a id="sym-460971"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::OnImageViewerOpened

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.cpp, строка 46 · function

```
void UE::MediaViewer::Private::SMediaViewerLibraryPrivate::OnImageViewerOpened(const TSharedRef<FMediaImageViewer> & InImageViewer)
```

AST · строки 46–89

```
48 Объявляет — TSharedRef<IMediaViewerLibrary> LibraryImpl = Library->GetLibrary();
50 Объявляет — TSharedPtr<FMediaViewerLibraryGroup> HistoryGroup = LibraryImpl->GetGroup(LibraryImpl->GetHistoryGroupId());
52 Если (!HistoryGroup.IsValid())
54   Завершает вызов без значения
57 Объявляет — TSharedPtr<FMediaViewerLibraryItem> Item = LibraryImpl->GetItem(InImageViewer->GetInfo().Id);
59 Если (!Item.IsValid())
61   Записывает в Item значение InImageViewer->CreateLibraryItem()
63   Если (!Item.IsValid())
65     Завершает вызов без значения
68   Объявляет — TSharedPtr<FMediaViewerLibraryItem> ExistingItem = LibraryImpl->FindItemByValue(Item->GetItemType(), Item->GetStringValue());
70   Если (ExistingItem)
72     Записывает в Item значение ExistingItem
73     Вызывает InImageViewer->UpdateId(ExistingItem->GetId())
75   Иначе
77     Вызывает LibraryImpl->AddItem(Item.ToSharedRef())
81 Вызывает LibraryImpl->RemoveItemFromGroup({HistoryGroup->GetId(), Item->GetId()})
83 Вызывает LibraryImpl->AddItemToGroup(Item.ToSharedRef(), HistoryGroup->GetId(), /* Add to the top of the group */ 0)
85 Цикл с условием — while (HistoryGroup->GetItems().Num() > UE::MediaViewer::Private::MaxHistoryEntries)
87   Вызывает LibraryImpl->RemoveItemFromGroup({HistoryGroup->GetId(), HistoryGroup->GetItems().Last()})
```

<a id="sym-460972"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 26 · function

```
UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SLATE_DECLARE_WIDGET(SMediaViewerLibraryPrivate,SCompoundWidget)
```

Границы Ctags · строки 26–29

```
29 Пустое тело функции.
```

<a id="sym-460973"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SMediaViewerLibraryPrivate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 34 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryPrivate::SMediaViewerLibraryPrivate()
```

[Разбор связанной реализации](symbols-0461.md#sym-460967)

<a id="sym-460974"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::~SMediaViewerLibraryPrivate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 35 · prototype

```
UE::MediaViewer::Private::SMediaViewerLibraryPrivate::~SMediaViewerLibraryPrivate()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-460975"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 37 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryPrivate::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460969)

<a id="sym-460976"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 39 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::Private::SMediaViewerLibraryPrivate::GetLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460970)

<a id="sym-460977"></a>

## UE::MediaViewer::Private::SMediaViewerLibraryPrivate::OnImageViewerOpened

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerLibraryPrivate.h, строка 41 · prototype

```
void UE::MediaViewer::Private::SMediaViewerLibraryPrivate::OnImageViewerOpened(const TSharedRef<FMediaImageViewer> & InImageViewer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460971)

<a id="sym-460978"></a>

## UE::MediaViewer::SMediaViewerTab::SMediaViewerTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 17 · function

```
UE::MediaViewer::SMediaViewerTab::SMediaViewerTab()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-460979"></a>

## UE::MediaViewer::SMediaViewerTab::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 21 · function

```
void UE::MediaViewer::SMediaViewerTab::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-460980"></a>

## UE::MediaViewer::SMediaViewerTab::~SMediaViewerTab

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 25 · function

```
UE::MediaViewer::SMediaViewerTab::~SMediaViewerTab()
```

AST · строки 25–31

```
27 Если (FEngineAnalytics::IsAvailable())
29   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MediaViewer"), TEXT("Action"), TEXT("ClosedTab"))
```

<a id="sym-460981"></a>

## UE::MediaViewer::SMediaViewerTab::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 33 · function

```
void UE::MediaViewer::SMediaViewerTab::Construct(const FArguments & InArgs,const FMediaViewerArgs & InMediaViewerArgs)
```

AST · строки 33–57

```
35 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewerLeft = InArgs._ImageViewerLeft;
36 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewerRight = InArgs._ImageViewerRight;
38 Если (!ImageViewerLeft.IsValid())
40   Записывает в ImageViewerLeft значение Private::FNullImageViewer::GetNullImageViewer()
43 Если (!ImageViewerRight.IsValid())
45   Записывает в ImageViewerRight значение Private::FNullImageViewer::GetNullImageViewer()
48 Операция — ChildSlot [ SAssignNew(Viewer, Private::SMediaViewer, SharedThis(this), InMediaViewerArgs, ImageViewerLeft.ToSharedRef(), ImageViewerRight.ToSharedRef()) ]
53 Если (FEngineAnalytics::IsAvailable())
55   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MediaViewer"), TEXT("Action"), TEXT("OpenedTab"))
```

<a id="sym-460982"></a>

## UE::MediaViewer::SMediaViewerTab::GetArgs

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 59 · function

```
const FMediaViewerArgs & UE::MediaViewer::SMediaViewerTab::GetArgs() const
```

Возвращает результат Viewer->GetArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает Viewer->GetArgs()
```

<a id="sym-460983"></a>

## UE::MediaViewer::SMediaViewerTab::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 64 · function

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::SMediaViewerTab::GetLibrary() const
```

Возвращает результат Viewer->GetLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Viewer->GetLibrary()
```

<a id="sym-460984"></a>

## UE::MediaViewer::SMediaViewerTab::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 69 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::SMediaViewerTab::GetImageViewer(EMediaImageViewerPosition InPosition) const
```

Возвращает результат Viewer->GetImageViewer с аргументами InPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Viewer->GetImageViewer(InPosition)
```

<a id="sym-460985"></a>

## UE::MediaViewer::SMediaViewerTab::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 74 · function

```
void UE::MediaViewer::SMediaViewerTab::SetImageViewer(EMediaImageViewerPosition InPosition,TSharedPtr<FMediaImageViewer> InImageViewer)
```

AST · строки 74–82

```
76 Если (!InImageViewer.IsValid())
78   Записывает в InImageViewer значение Private::FNullImageViewer::GetNullImageViewer()
81 Вызывает Viewer->SetImageViewer(InPosition, InImageViewer.ToSharedRef())
```

<a id="sym-460986"></a>

## UE::MediaViewer::SMediaViewerTab::GetViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerTab.cpp, строка 84 · function

```
TSharedRef<Private::SMediaViewer> UE::MediaViewer::SMediaViewerTab::GetViewer() const
```

Возвращает результат Viewer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Viewer.ToSharedRef()
```

<a id="sym-460987"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::SMediaViewerToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 30 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::SMediaViewerToolbar()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-460988"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::PrivateRegisterAttributes

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 34 · function

```
void UE::MediaViewer::Private::SMediaViewerToolbar::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-460989"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 38 · function

```
void UE::MediaViewer::Private::SMediaViewerToolbar::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

AST · строки 38–105

```
40 Объявляет — using namespace UE::MediaViewer;
42 Записывает в Delegates значение InDelegates
44 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMediaImageViewerPosition::COUNT); ++Index)
46   Записывает в ImageDetails[Index] значение SNullWidget::NullWidget
49 Записывает в MediaViewerSettingsView значение FMediaViewerUtils::CreateStructDetailsView( MakeShared<FStructOnScope>(FMediaViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(InDelegates->GetSettings.Execute())), LOCTEXT("BackgroundTexture", "Background Texture"), this )
55 Записывает в MediaViewerSettingsWidget значение SNew(SBox) .Padding(3.f) [ MediaViewerSettingsView->GetWidget().ToSharedRef() ]
61 Объявляет — TSharedPtr<FMediaImageViewer> FirstImageViewer = InDelegates->GetImageViewer.Execute(EMediaImageViewerPosition::First);
62 Объявляет — const bool bHasFirstImageViewer = FirstImageViewer.IsValid() && FirstImageViewer != FNullImageViewer::GetNullImageViewer();
64 Объявляет — TSharedPtr<FMediaImageViewer> SecondImageViewer = InDelegates->GetImageViewer.Execute(EMediaImageViewerPosition::Second);
65 Объявляет — const bool bHasSecondImageViewer = SecondImageViewer.IsValid() && SecondImageViewer != FNullImageViewer::GetNullImageViewer();
67 Объявляет — const float CenterPaddingLeft = bHasFirstImageViewer ? 0.f : 83.f;
68 Объявляет — const float CenterPaddingRight = bHasSecondImageViewer ? 0.f : 83.f;
70 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::GetBrush("EditorViewportToolBar.Background")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ FirstImageViewer ? MakeSideToolbar(EMediaImageViewerPosition::First, ToolbarSections::ToolbarLeft) : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(CenterPaddingLeft, 0.f, CenterPaddingRight, 0.f) [ MakeCenterToolbar() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ bHasSecondImageViewer ? MakeSideToolbar(EMediaImageViewerPosition::Second, ToolbarSections::ToolbarRight) : SNullWidget::NullWidget ] ] ]
```

<a id="sym-460990"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 107 · function

```
void UE::MediaViewer::Private::SMediaViewerToolbar::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 107–119

```
109 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
111 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(FMediaViewerSettings, ABOrientation))
113   Вызывает Delegates->RefreshView.Execute()
115 Иначе
115   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(FMediaViewerSettings, ABSplitterLocation))
117     Вызывает Delegates->SetABSplitterLocation.Execute(Delegates->GetABSplitterLocation.Execute())
```

<a id="sym-460991"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 121 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar()
```

AST · строки 121–294

```
123 Объявляет — using namespace UE::MediaViewer;
125 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(Delegates->GetCommandList.Execute(), FMultiBoxCustomization::None);
126 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "ViewportToolbar")
127 Вызывает ToolbarBuilder.SetIsFocusable(false)
129 Объявляет — EMediaImageViewerActivePosition ActiveView = Delegates->GetActiveView.Execute();
131 Объявляет — const FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
133 Объявляет — FSlateIcon ViewIcon;
135 Если (Delegates->GetActiveView.Execute() != EMediaImageViewerActivePosition::Both)
137   Записывает в ViewIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_OnePane")
139 Иначе
139   Если (Delegates->GetABOrientation.Execute() == Orient_Horizontal)
141     Записывает в ViewIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_TwoPanesH")
143   Иначе
145     Записывает в ViewIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_TwoPanesV")
148 Вызывает ToolbarBuilder.BeginSection(ToolbarSections::ToolbarCenter)
150 Вызывает ToolbarBuilder.BeginBlockGroup()
152 Объявляет — FButtonArgs SingleViewArgs;
153 Записывает в SingleViewArgs.ToolTipOverride значение LOCTEXT("SetSingleViewToolTip", "View a single image.")
154 Записывает в SingleViewArgs.IconOverride значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_OnePane")
155 Записывает в SingleViewArgs.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
157 Вызывает SingleViewArgs.Action.ExecuteAction.BindSPLambda( this, [this] { Delegates->SetSingleView.Execute(); } )
165 Вызывает SingleViewArgs.Action.GetActionCheckState.BindSPLambda( this, [this] { return Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Single ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
175 Вызывает ToolbarBuilder.AddToolBarButton(SingleViewArgs)
177 Объявляет — FButtonArgs ABHorizontalViewArgs;
178 Записывает в ABHorizontalViewArgs.ToolTipOverride значение LOCTEXT("SetABHorizontalViewToolTip", "View 2 images side by side.")
179 Записывает в ABHorizontalViewArgs.IconOverride значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_TwoPanesH")
180 Записывает в ABHorizontalViewArgs.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
182 Вызывает ABHorizontalViewArgs.Action.ExecuteAction.BindSPLambda( this, [this] { Delegates->SetABOrientation.Execute(Orient_Horizontal); } )
190 Вызывает ABHorizontalViewArgs.Action.GetActionCheckState.BindSPLambda( this, [this] { return (Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both && Delegates->GetABOrientation.Execute() == Orient_Horizontal) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
201 Вызывает ToolbarBuilder.AddToolBarButton(ABHorizontalViewArgs)
203 Объявляет — FButtonArgs ABVerticalViewArgs;
204 Записывает в ABVerticalViewArgs.ToolTipOverride значение LOCTEXT("SetABVerticalViewToolTip", "View 2 images, one above the other.")
205 Записывает в ABVerticalViewArgs.IconOverride значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.ViewportConfig_TwoPanesV")
206 Записывает в ABVerticalViewArgs.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
208 Вызывает ABVerticalViewArgs.Action.ExecuteAction.BindSPLambda( this, [this] { Delegates->SetABOrientation.Execute(Orient_Vertical); } )
216 Вызывает ABVerticalViewArgs.Action.GetActionCheckState.BindSPLambda( this, [this] { return (Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both && Delegates->GetABOrientation.Execute() == Orient_Vertical) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
227 Вызывает ToolbarBuilder.AddToolBarButton(ABVerticalViewArgs)
229 Вызывает ToolbarBuilder.EndBlockGroup()
231 Вызывает ToolbarBuilder.BeginBlockGroup()
233 Вызывает ToolbarBuilder.AddToolBarButton( Commands.SwapAB, NAME_None, FText::GetEmpty(), LOCTEXT("SwapABTooltip", "Swaps the image viewers and their offsets."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MeshPaint.SwapColor") )
241 Вызывает ToolbarBuilder.AddToolBarButton( Commands.ToggleLockedTransform, NAME_None, FText::GetEmpty(), LOCTEXT("ToggleLockedTransformToolTip", "Toggle transform lock between viewers."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericLink") )
249 Вызывает ToolbarBuilder.AddToolBarButton( Commands.ResetAllTransforms, NAME_None, FText::GetEmpty(), LOCTEXT("ResetTransformToAlToolTip", "Reset the camera transform for all viewers."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "BlueprintEditor.ResetCamera") )
257 Вызывает ToolbarBuilder.EndBlockGroup()
259 Вызывает ToolbarBuilder.BeginBlockGroup()
261 Вызывает ToolbarBuilder.AddToolBarButton( Commands.Snapshot, NAME_None, FText::GetEmpty(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.HighResScreenshot") )
269 Вызывает ToolbarBuilder.EndBlockGroup()
271 Вызывает ToolbarBuilder.BeginBlockGroup()
273 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SMediaViewerToolbar::GetBackgroundTextureSettingsWidget), FText::GetEmpty(), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Settings") )
281 Вызывает ToolbarBuilder.AddToolBarButton( Commands.OpenNewTab, NAME_None, FText::GetEmpty(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.OpenInExternalEditor") )
289 Вызывает ToolbarBuilder.EndBlockGroup()
291 Вызывает ToolbarBuilder.EndSection()
293 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-460992"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 160 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000102
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Вызывает Delegates->SetSingleView.Execute()
```

<a id="sym-460993"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 168 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000202
```

Лямбда AST · строки 168–172

```
167 Захват лямбды — [this]
169 Возвращает Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Single ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-460994"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000302

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 185 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000302
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this]
186 Вызывает Delegates->SetABOrientation.Execute(Orient_Horizontal)
```

<a id="sym-460995"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000402

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 193 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000402
```

Лямбда AST · строки 193–198

```
192 Захват лямбды — [this]
194 Возвращает (Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both && Delegates->GetABOrientation.Execute() == Orient_Horizontal) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-460996"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000502

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 211 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000502
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Вызывает Delegates->SetABOrientation.Execute(Orient_Vertical)
```

<a id="sym-460997"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000602

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 219 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar::__anon558a6f000602
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [this]
220 Возвращает (Delegates->GetActiveView.Execute() == EMediaImageViewerActivePosition::Both && Delegates->GetABOrientation.Execute() == Orient_Vertical) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-460998"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeSideToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 296 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeSideToolbar(EMediaImageViewerPosition InPosition,FName InToolbarName)
```

AST · строки 296–354

```
298 Объявляет — using namespace UE::MediaViewer;
300 Объявляет — TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(InPosition);
301 Объявляет — const bool bValidImageViewer = ImageViewer.IsValid() && ImageViewer != FNullImageViewer::GetNullImageViewer();
303 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
305 Если (bValidImageViewer)
307   Вызывает ImageViewer->ExtendToolbar(Extender)
308   Записывает в ImageDetails[static_cast<int32>(InPosition)] значение SNew(SBox) .Padding(3.f) [ SNew(SMediaImageViewerDetails, InPosition, Delegates.ToSharedRef()) ]
315 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(Delegates->GetCommandListForPosition.Execute(InPosition), FMultiBoxCustomization::None, Extender);
316 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "ViewportToolbar")
317 Вызывает ToolbarBuilder.SetIsFocusable(false)
319 Если (!bValidImageViewer)
321   Возвращает ToolbarBuilder.MakeWidget()
324 Вызывает ToolbarBuilder.BeginSection(InToolbarName)
326 Если (ImageViewer.IsValid())
328   Вызывает ToolbarBuilder.BeginBlockGroup()
331   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SMediaViewerToolbar::GetDetailsWidget, InPosition), FText::GetEmpty(), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Details") )
339   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SMediaViewerToolbar::MakeScaleMenu, InPosition), TAttribute<FText>::CreateSP(this, &SMediaViewerToolbar::GetScaleMenuLabel, InPosition), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.ScaleGridSnap") )
348   Вызывает ToolbarBuilder.EndBlockGroup()
351 Вызывает ToolbarBuilder.EndSection()
353 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-460999"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetScaleMenuLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 356 · function

```
FText UE::MediaViewer::Private::SMediaViewerToolbar::GetScaleMenuLabel(EMediaImageViewerPosition InPosition) const
```

AST · строки 356–370

```
358 Если (TSharedPtr<FMediaImageViewer> ImageViewer = Delegates->GetImageViewer.Execute(InPosition))
360   Объявляет — FNumberFormattingOptions FormattingFloat;
361   Вызывает FormattingFloat.SetMaximumFractionalDigits(1)
363   Возвращает FText::Format( LOCTEXT("Scale", "{0}%"), FText::AsNumber(ImageViewer->GetPaintSettings().Scale * 100.f, &FormattingFloat) )
369 Возвращает INVTEXT("-")
```

<a id="sym-461000"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeScaleMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 372 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeScaleMenu(EMediaImageViewerPosition InPosition) const
```

AST · строки 372–400

```
374 Объявляет — TSharedPtr<FUICommandList> CommandList = Delegates->GetCommandListForPosition.Execute(InPosition);
376 Объявляет — FMenuBuilder MenuBuilder(true, CommandList, nullptr, false, &FAppStyle::Get(), false);
378 Если (CommandList.IsValid())
380   Объявляет — const FMediaViewerCommands& Commands = FMediaViewerCommands::Get();
382   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale12)
383   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale25)
384   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale50)
385   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale100)
386   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale200)
387   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale400)
388   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale800)
389   Вызывает MenuBuilder.AddMenuEntry(Commands.Scale1000)
390   Вызывает MenuBuilder.AddSeparator()
391   Вызывает MenuBuilder.AddMenuEntry(Commands.ScaleUp)
392   Вызывает MenuBuilder.AddMenuEntry(Commands.ScaleDown)
393   Вызывает MenuBuilder.AddMenuEntry(Commands.ScaleToFit)
394   Вызывает MenuBuilder.AddSeparator()
395   Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleAutoFiltering)
396   Вызывает MenuBuilder.AddMenuEntry(Commands.TogglePixelGrid)
399 Возвращает MenuBuilder.MakeWidget()
```


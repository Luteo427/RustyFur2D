# Записи 796001–797000

[По модулям](README.md) · [Предыдущий том](symbols-0796.md) · [Следующий том](symbols-0798.md)

<a id="sym-796001"></a>

## RDG_TEXTURE_ACCESS

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 219 · function

```
FXRCopyTexturePass, RDG_TEXTURE_ACCESS(SrcTexture,ERHIAccess::SRVGraphics)
```

Границы Ctags · строки 219–400

```
232 Объявляет — const FIntRect MipDstRect(DstRect.Min.X >> MipLevel, DstRect.Min.Y >> MipLevel, (DstRect.Max.X + (1U<<MipLevel) - 1U) >> MipLevel, (DstRect.Max.Y + (1U<<MipLevel) - 1U) >> MipLevel);
234 Объявляет — const FIntPoint TargetSize(MipDstRect.Width(), MipDstRect.Height());
236 Объявляет — const float MipScale = 1.0f / static_cast<float>(1U << MipLevel);
237 Объявляет — const float ViewportWidthFractional = DstRect.Width() * MipScale;
238 Объявляет — const float ViewportHeightFractional = DstRect.Height() * MipScale;
239 Объявляет — const float ViewportSubpixelOffsetX = DstRect.Min.X * MipScale - MipDstRect.Min.X;
240 Объявляет — const float ViewportSubpixelOffsetY = DstRect.Min.Y * MipScale - MipDstRect.Min.Y;
242 Объявляет — const float SrcTextureWidth = SrcTexture->GetSizeX();
243 Объявляет — const float SrcTextureHeight = SrcTexture->GetSizeY();
244 Объявляет — float U = 0.f, V = 0.f, USize = 1.f, VSize = 1.f;
245 Если (SrcRect.IsEmpty())
247   Записывает в SrcRect.Min.X значение 0
248   Записывает в SrcRect.Min.Y значение 0
249   Записывает в SrcRect.Max.X значение SrcTextureWidth
250   Записывает в SrcRect.Max.Y значение SrcTextureHeight
252 Иначе
254   Записывает в U значение SrcRect.Min.X / SrcTextureWidth
255   Записывает в V значение SrcRect.Min.Y / SrcTextureHeight
256   Записывает в USize значение SrcRect.Width() / SrcTextureWidth
257   Записывает в VSize значение SrcRect.Height() / SrcTextureHeight
260 Если (Options.bClearBlack || Options.BlendMod == EXRCopyTextureBlendModifier::Opaque || Options.BlendMod == EXRCopyTextureBlendModifier::InvertAlpha)
262   Объявляет — const FIntRect ClearRect(0, 0, FMath::Max(1U, DstTexture->GetSizeX() >> MipLevel), FMath::Max(1U, DstTexture->GetSizeY() >> MipLevel));
263   Вызывает RHICmdList.SetViewport(ClearRect.Min.X, ClearRect.Min.Y, 0, ClearRect.Max.X, ClearRect.Max.Y, 1.0f)
265   Если (Options.bClearBlack)
267     Вызывает DrawClearQuad(RHICmdList, FLinearColor::Black)
269   Иначе
272     Вызывает DrawClearQuadAlpha(RHICmdList, 1.0f)
276 Если (TargetSize.X == 0 || TargetSize.Y == 0)
278   Завершает вызов без значения
281 Вызывает RHICmdList.SetViewport(MipDstRect.Min.X, MipDstRect.Min.Y, 0, MipDstRect.Max.X, MipDstRect.Max.Y, 1.0f)
283 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
284 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
287 Выбор ветви — switch (Options.BlendMod)
289   Ветка EXRCopyTextureBlendModifier::Opaque
290     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB>::GetRHI()
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EXRCopyTextureBlendModifier::TransparentAlphaPassthrough
293     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA>::GetRHI()
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EXRCopyTextureBlendModifier::PremultipliedAlphaBlend
299     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
300     Выходит из ближайшего цикла или switch — break;
301   Ветка EXRCopyTextureBlendModifier::InvertAlpha
304     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI()
305     Выходит из ближайшего цикла или switch — break;
306   Ветка default
307     Вызывает checkf(false, TEXT("Unsupported copy modifier"))
308     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
309     Выходит из ближайшего цикла или switch — break;
312 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
313 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
314 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
316 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(Options.ShaderPlatform);
318 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
320 Объявляет — TShaderRef<FGlobalShader> PixelShader;
321 Объявляет — TShaderRef<FDisplayMappingPS> DisplayMappingPS;
322 Объявляет — TShaderRef<FScreenPS> ScreenPS;
323 Объявляет — TShaderRef<FScreenPSArraySlice> ScreenPSArraySlice;
324 Объявляет — TShaderRef<FXRCubemapPS> CubemapPS;
326 Объявляет — bool bIsArraySource = SrcTexture->GetDesc().Dimension == ETextureDimension::Texture2DArray;
327 Объявляет — bool bIsCubeSource = SrcTexture->GetDesc().Dimension == ETextureDimension::TextureCube;
329 Если (bIsCubeSource)
331   Объявляет — TShaderMapRef<FXRCubemapPS> ScreenPSRef(ShaderMap);
332   Записывает в CubemapPS значение ScreenPSRef
333   Записывает в PixelShader значение ScreenPSRef
335 Иначе
335   Если (Options.bNeedsDisplayMapping)
337     Объявляет — FDisplayMappingPS::FPermutationDomain PermutationVector;
338     Вызывает PermutationVector.Set<FDisplayMappingPS::FArraySource>(bIsArraySource)
339     Вызывает PermutationVector.Set<FDisplayMappingPS::FLinearInput>(Options.bSrcIsLinear)
341     Объявляет — TShaderMapRef<FDisplayMappingPS> DisplayMappingPSRef(ShaderMap, PermutationVector);
343     Записывает в DisplayMappingPS значение DisplayMappingPSRef
344     Записывает в PixelShader значение DisplayMappingPSRef
346   Иначе
348     Если (LIKELY(!bIsArraySource))
350       Объявляет — TShaderMapRef<FScreenPS> ScreenPSRef(ShaderMap);
351       Записывает в ScreenPS значение ScreenPSRef
352       Записывает в PixelShader значение ScreenPSRef
354     Иначе
356       Объявляет — TShaderMapRef<FScreenPSArraySlice> ScreenPSRef(ShaderMap);
357       Записывает в ScreenPSArraySlice значение ScreenPSRef
358       Записывает в PixelShader значение ScreenPSRef
362 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
363 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
364 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
366 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
368 Объявляет — const bool bSameSize = DstRect.Size() == SrcRect.Size();
369 Объявляет — FRHISamplerState* const PixelSampler = bSameSize ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI();
371 Если (ScreenPS.IsValid())
373   Вызывает SetShaderParametersLegacyPS(RHICmdList, ScreenPS, PixelSampler, SrcTexture)
375 Иначе
375   Если (ScreenPSArraySlice.IsValid())
377     Вызывает SetShaderParametersLegacyPS(RHICmdList, ScreenPSArraySlice, PixelSampler, SrcTexture, ArraySlice)
379   Иначе
379     Если (DisplayMappingPS.IsValid())
381       Вызывает SetShaderParametersLegacyPS(RHICmdList, DisplayMappingPS, Options.DstDisplayFormat, Options.DstColorGamut, Options.SrcColorGamut, SrcTexture, PixelSampler, ArraySlice)
383     Иначе
383       Если (CubemapPS.IsValid())
385         Вызывает check(ArraySlice < UE_ARRAY_COUNT(FaceToSampleMatrix))
386         Вызывает SetShaderParametersLegacyPS(RHICmdList, CubemapPS, PixelSampler, SrcTexture, FaceToSampleMatrix[ArraySlice])
389 Объявляет — IRendererModule& RendererModule = FModuleManager::GetModuleChecked<IRendererModule>(FName("Renderer"));
390 Вызывает RendererModule.DrawRectangle( RHICmdList, ViewportSubpixelOffsetX, ViewportSubpixelOffsetY, ViewportWidthFractional, ViewportHeightFractional, U, V, USize, VSize, TargetSize, FIntPoint(1, 1), VertexShader, EDRF_Default)
```

<a id="sym-796002"></a>

## AddXRCopyTexturePass

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 403 · function

```
void AddXRCopyTexturePass(FRDGBuilder & GraphBuilder,FRDGEventName && Name,FRDGTextureRef SrcTexture,FIntRect SrcRect,FRDGTextureRef DstTexture,FIntRect DstRect,const FXRCopyTextureOptions & Options)
```

AST · строки 403–437

```
412 Объявляет — bool bIsCubeCopy = DstTexture->Desc.Dimension == ETextureDimension::TextureCube && SrcTexture->Desc.Dimension == ETextureDimension::TextureCube;
413 Объявляет — bool bIsArrayCopy = DstTexture->Desc.Dimension == ETextureDimension::Texture2DArray && SrcTexture->Desc.Dimension == ETextureDimension::Texture2DArray;
414 Объявляет — int TotalSlices = bIsCubeCopy ? 6 : bIsArrayCopy ? FMath::Min(DstTexture->Desc.ArraySize, SrcTexture->Desc.ArraySize) : 1;
416 Объявляет — bool bSrcHasMips = SrcTexture->Desc.NumMips > 1;
417 Объявляет — int TotalMips = (Options.bOutputMipChain && bSrcHasMips) ? DstTexture->Desc.NumMips : 1;
418 Цикл — for (int ArraySlice = 0; ArraySlice < TotalSlices; ArraySlice++)
420   Цикл — for (int MipLevel = 0; MipLevel < TotalMips; ++MipLevel)
422     Объявляет — FXRCopyTexturePass *Params = GraphBuilder.AllocParameters<FXRCopyTexturePass>();
423     Записывает в Params->SrcTexture значение SrcTexture
424     Записывает в Params->RenderTargets[0] значение FRenderTargetBinding(DstTexture, Options.LoadAction, MipLevel, ArraySlice)
425     Вызывает GraphBuilder.AddPass(MoveTemp(Name), Params, ERDGPassFlags::Raster, [SrcTexture, SrcRect, DstTexture, DstRect, Options, ArraySlice, MipLevel](FRHICommandListImmediate& RHICmdList) { XRCopyTexture_InRenderPass(RHICmdList, SrcTexture->GetRHI(), SrcRect, DstTexture->GetRHI(), DstRect, Options, ArraySlice, MipLevel); })
433 Если (Options.bOutputMipChain && DstTexture->Desc.NumMips > 1 && !bSrcHasMips)
435   Вызывает FGenerateMips::Execute(GraphBuilder, Options.FeatureLevel, DstTexture)
```

<a id="sym-796003"></a>

## AddXRCopyTexturePass::__anond73dc6420102

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 427 · function

```
AddXRCopyTexturePass::__anond73dc6420102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [SrcTexture, SrcRect, DstTexture, DstRect, Options, ArraySlice, MipLevel]
428 Вызывает XRCopyTexture_InRenderPass(RHICmdList, SrcTexture->GetRHI(), SrcRect, DstTexture->GetRHI(), DstRect, Options, ArraySlice, MipLevel)
```

<a id="sym-796004"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXRDeviceVisualizationComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-796005"></a>

## UXRDeviceVisualizationComponent::UXRDeviceVisualizationComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 22 · function

```
UXRDeviceVisualizationComponent::UXRDeviceVisualizationComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–31

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в PrimaryComponentTick.bCanEverTick значение false
26 Записывает в MotionSource значение FXRMotionControllerBase::LeftHandSourceId
27 Записывает в bAutoActivate значение true
30 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-796006"></a>

## UXRDeviceVisualizationComponent::OnCloseVREditor

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 35 · function

```
void UXRDeviceVisualizationComponent::OnCloseVREditor()
```

Передаёт управление SetStaticMesh с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает SetStaticMesh(nullptr)
```

<a id="sym-796007"></a>

## UXRDeviceVisualizationComponent::OnRegister

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 42 · function

```
void UXRDeviceVisualizationComponent::OnRegister()
```

AST · строки 42–67

```
43 Вызывает Super::OnRegister()
45 Вызывает UMotionControllerComponent::OnActivateVisualizationComponent.RemoveAll(this)
46 Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.RemoveAll(this)
47 Ветка препроцессора — #if WITH_EDITOR
48   Вызывает IVREditorModule::Get().OnVREditingModeExit().RemoveAll(this)
51 Объявляет — UMotionControllerComponent* ParentController = FindParentMotionController();
52 Если (ParentController != nullptr)
54   Записывает в MotionSource значение ParentController->GetTrackingMotionSource()
56   Записывает в bIsRenderingActive значение false
57   Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.AddUObject(this, &UXRDeviceVisualizationComponent::OnInteractionProfileChanged)
58   Вызывает UMotionControllerComponent::OnActivateVisualizationComponent.AddUObject(this, &UXRDeviceVisualizationComponent::SetIsRenderingActive)
59   Ветка препроцессора — #if WITH_EDITOR
60     Вызывает IVREditorModule::Get().OnVREditingModeExit().AddUObject(this, &UXRDeviceVisualizationComponent::OnCloseVREditor)
63 Иначе
65   Вызывает UE_LOGF(LogXRDeviceVisualizationComponent, Error, "No parent UMotionControllerComponent for %ls was found in the hierarchy. This component will not render anything.", *GetName())
```

<a id="sym-796008"></a>

## UXRDeviceVisualizationComponent::OnInteractionProfileChanged

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 70 · function

```
void UXRDeviceVisualizationComponent::OnInteractionProfileChanged()
```

AST · строки 70–74

```
72 Записывает в bInteractionProfilePresent значение true
73 Вызывает RefreshMesh()
```

<a id="sym-796009"></a>

## UXRDeviceVisualizationComponent::OnUnregister

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 77 · function

```
void UXRDeviceVisualizationComponent::OnUnregister()
```

AST · строки 77–85

```
79 Вызывает Super::OnUnregister()
80 Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.RemoveAll(this)
81 Вызывает UMotionControllerComponent::OnActivateVisualizationComponent.RemoveAll(this)
82 Ветка препроцессора — #if WITH_EDITOR
83   Вызывает IVREditorModule::Get().OnVREditingModeExit().RemoveAll(this)
```

<a id="sym-796010"></a>

## UXRDeviceVisualizationComponent::FindParentMotionController

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 88 · function

```
UMotionControllerComponent * UXRDeviceVisualizationComponent::FindParentMotionController()
```

AST · строки 88–100

```
90 Объявляет — USceneComponent* Parent = GetAttachParent();
91 Объявляет — UMotionControllerComponent* ParentController;
92 Цикл с условием — while (Parent != nullptr)
93   Записывает в ParentController значение Cast<UMotionControllerComponent>(Parent)
94   Если (ParentController != nullptr)
95     Возвращает ParentController
97   Записывает в Parent значение Parent->GetAttachParent()
99 Возвращает nullptr
```

<a id="sym-796011"></a>

## UXRDeviceVisualizationComponent::SetIsVisualizationActive

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 103 · function

```
void UXRDeviceVisualizationComponent::SetIsVisualizationActive(bool bNewVisualizationState)
```

AST · строки 103–110

```
105 Если (bNewVisualizationState != bIsVisualizationActive)
107   Записывает в bIsVisualizationActive значение bNewVisualizationState
109 Вызывает RefreshMesh()
```

<a id="sym-796012"></a>

## UXRDeviceVisualizationComponent::CanDeviceBeDisplayed

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 113 · function

```
bool UXRDeviceVisualizationComponent::CanDeviceBeDisplayed()
```

AST · строки 113–116

```
115 Возвращает bIsRenderingActive && bIsVisualizationActive
```

<a id="sym-796013"></a>

## UXRDeviceVisualizationComponent::SetDisplayModelSource

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 119 · function

```
void UXRDeviceVisualizationComponent::SetDisplayModelSource(const FName NewDisplayModelSource)
```

AST · строки 119–126

```
121 Если (NewDisplayModelSource != DisplayModelSource)
123   Записывает в DisplayModelSource значение NewDisplayModelSource
124   Вызывает RefreshMesh()
```

<a id="sym-796014"></a>

## UXRDeviceVisualizationComponent::SetCustomDisplayMesh

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 129 · function

```
void UXRDeviceVisualizationComponent::SetCustomDisplayMesh(UStaticMesh * NewDisplayMesh)
```

AST · строки 129–139

```
131 Если (NewDisplayMesh != CustomDisplayMesh)
133   Записывает в CustomDisplayMesh значение NewDisplayMesh
134   Если (DisplayModelSource == UXRDeviceVisualizationComponent::CustomModelSourceId && CustomDisplayMesh != nullptr)
136     Вызывает SetStaticMesh(CustomDisplayMesh)
```

<a id="sym-796015"></a>

## UXRDeviceVisualizationComponent::RefreshMesh

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 142 · function

```
void UXRDeviceVisualizationComponent::RefreshMesh()
```

AST · строки 142–238

```
144 Если (CanDeviceBeDisplayed())
146   Объявляет — UStaticMeshComponent* StaticMeshComponent;
148   Если (DisplayModelSource == UXRDeviceVisualizationComponent::CustomModelSourceId)
150     Если (CustomDisplayMesh)
152       Вызывает SetStaticMesh(CustomDisplayMesh)
153       Объявляет — int32 MatCount = FMath::Min(GetNumMaterials(), DisplayMeshMaterialOverrides.Num());
154       Вызывает SetMaterials(MatCount)
156     Иначе
158       Вызывает SetStaticMesh(nullptr)
159       Вызывает UE_LOGF(LogXRDeviceVisualizationComponent, Error, "Failed to set a custom mesh for %ls because no custom mesh was specified.", *GetName())
162   Иначе
164     Объявляет — TArray<IXRSystemAssets*> XRAssetSystems = IModularFeatures::Get().GetModularFeatureImplementations<IXRSystemAssets>(IXRSystemAssets::GetModularFeatureName());
165     Перебор — for (IXRSystemAssets* AssetSys : XRAssetSystems)
167       Если (!DisplayModelSource.IsNone() && AssetSys->GetSystemName() != DisplayModelSource)
169         Переходит к следующей итерации — continue;
172       Объявляет — int32 DeviceId = INDEX_NONE;
173       Если (MotionSource == FXRMotionControllerBase::HMDSourceId)
175         Записывает в DeviceId значение IXRTrackingSystem::HMDDeviceId
177       Иначе
179         Объявляет — EControllerHand ControllerHandIndex;
180         Если (!FXRMotionControllerBase::GetHandEnumForSourceName(MotionSource, ControllerHandIndex))
182           Выходит из ближайшего цикла или switch — break;
184         Записывает в DeviceId значение AssetSys->GetDeviceId(ControllerHandIndex)
187       Если (GetStaticMesh() && DisplayDeviceId.IsOwnedBy(AssetSys) && DisplayDeviceId.DeviceId == DeviceId)
190         Выходит из ближайшего цикла или switch — break;
194       Записывает в DisplayModelLoadState значение EModelLoadStatus::Pending
195       Объявляет — FXRComponentLoadComplete LoadCompleteDelegate = FXRComponentLoadComplete::CreateUObject(this, &UXRDeviceVisualizationComponent::OnDisplayModelLoaded);
197       Объявляет — const EObjectFlags SubObjFlags = RF_Transactional | RF_TextExportTransient;
198       Объявляет — UPrimitiveComponent* RenderComponent = AssetSys->CreateRenderComponent(DeviceId, GetOwner(), SubObjFlags, /*bForceSynchronous=*/false, LoadCompleteDelegate);
199       Если (RenderComponent != nullptr)
201         Записывает в StaticMeshComponent значение Cast<UStaticMeshComponent>(RenderComponent)
202         Если (StaticMeshComponent != nullptr)
204           Если (DisplayModelLoadState != EModelLoadStatus::Complete)
206             Записывает в DisplayModelLoadState значение EModelLoadStatus::InProgress
208           Записывает в DisplayDeviceId значение FXRDeviceId(AssetSys, DeviceId)
209           Выходит из ближайшего цикла или switch — break;
211         Иначе
213           Записывает в DisplayModelLoadState значение EModelLoadStatus::Unloaded
214           Вызывает SetStaticMesh(nullptr)
215           Вызывает UE_LOGF(LogXRDeviceVisualizationComponent, Error, "CreateRenderComponent must return a UStaticMeshComponent. Setting a NULL StaticMesh.")
218       Иначе
220         Записывает в DisplayModelLoadState значение EModelLoadStatus::Unloaded
221         Вызывает SetStaticMesh(nullptr)
226         Если (bInteractionProfilePresent)
228           Вызывает UE_LOGF(LogXRDeviceVisualizationComponent, Error, "CreateRenderComponent returned a NULL UPrimitiveComponent*. Setting a NULL StaticMesh.")
234 Иначе
236   Вызывает SetStaticMesh(nullptr)
```

<a id="sym-796016"></a>

## UXRDeviceVisualizationComponent::SetMaterials

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 240 · function

```
void UXRDeviceVisualizationComponent::SetMaterials(int32 MatCount)
```

AST · строки 240–245

```
241 Цикл — for (int32 MatIndex = 0; MatIndex < MatCount; ++MatIndex)
243   Вызывает this->SetMaterial(MatIndex, DisplayMeshMaterialOverrides[MatIndex])
```

<a id="sym-796017"></a>

## UXRDeviceVisualizationComponent::OnDisplayModelLoaded

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 247 · function

```
void UXRDeviceVisualizationComponent::OnDisplayModelLoaded(UPrimitiveComponent * InDisplayComponent)
```

AST · строки 247–270

```
249 Если (DisplayModelLoadState == EModelLoadStatus::Pending || DisplayModelLoadState == EModelLoadStatus::InProgress)
251   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InDisplayComponent);
252   Если (InDisplayComponent != nullptr && StaticMeshComponent != nullptr && StaticMeshComponent->GetStaticMesh())
254     Вызывает SetStaticMesh(StaticMeshComponent->GetStaticMesh())
255     Объявляет — const int32 MatCount = FMath::Min(InDisplayComponent->GetNumMaterials(), DisplayMeshMaterialOverrides.Num());
256     Вызывает SetMaterials(MatCount)
257     Записывает в DisplayModelLoadState значение EModelLoadStatus::Complete
259   Иначе
261     Вызывает SetStaticMesh(nullptr)
262     Вызывает UE_LOGF(LogXRDeviceVisualizationComponent, Warning, "OnDisplayModelLoaded expects to received a UStaticMeshComponent with a valid StaticMesh. Setting a NULL StaticMesh.")
266 Если (InDisplayComponent != nullptr)
268   Вызывает InDisplayComponent->DestroyComponent()
```

<a id="sym-796018"></a>

## UXRDeviceVisualizationComponent::SetIsRenderingActive

Plugins/Runtime/XRBase/Source/XRBase/Private/XRDeviceVisualizationComponent.cpp, строка 272 · function

```
void UXRDeviceVisualizationComponent::SetIsRenderingActive(bool bRenderingIsActive)
```

AST · строки 272–279

```
274 Если (bIsRenderingActive != bRenderingIsActive)
276   Записывает в bIsRenderingActive значение bRenderingIsActive
277   Вызывает RefreshMesh()
```

<a id="sym-796019"></a>

## GetLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 12 · function

```
IXRLoadingScreen * GetLoadingScreen()
```

AST · строки 12–20

```
14 Если (GEngine && GEngine->XRSystem.IsValid())
16   Возвращает GEngine->XRSystem->GetLoadingScreen()
19 Возвращает nullptr
```

<a id="sym-796020"></a>

## UXRLoadingScreenFunctionLibrary::UXRLoadingScreenFunctionLibrary

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 22 · function

```
UXRLoadingScreenFunctionLibrary::UXRLoadingScreenFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-796021"></a>

## UXRLoadingScreenFunctionLibrary::SetLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 27 · function

```
void UXRLoadingScreenFunctionLibrary::SetLoadingScreen(class UTexture * Texture,FVector2D Scale,FVector Offset,bool bShowLoadingMovie,bool bShowOnSet)
```

AST · строки 27–47

```
29 Объявляет — IXRLoadingScreen* LoadingScreen = GetLoadingScreen();
30 Если (LoadingScreen && Texture)
32   Вызывает LoadingScreen->ClearSplashes()
33   Объявляет — const bool bIsExternal = Texture->GetMaterialType() == MCT_TextureExternal;
34   Объявляет — IXRLoadingScreen::FSplashDesc Splash;
35   Записывает в Splash.Transform значение FTransform(Offset)
36   Записывает в Splash.QuadSize значение Scale
37   Записывает в Splash.bIsDynamic значение bShowLoadingMovie || bIsExternal
38   Записывает в Splash.bIsExternal значение bIsExternal
39   Записывает в Splash.TextureObj значение Texture
40   Вызывает LoadingScreen->AddSplash(Splash)
42   Если (bShowOnSet)
44     Вызывает LoadingScreen->ShowLoadingScreen()
```

<a id="sym-796022"></a>

## UXRLoadingScreenFunctionLibrary::ClearLoadingScreenSplashes

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 49 · function

```
void UXRLoadingScreenFunctionLibrary::ClearLoadingScreenSplashes()
```

AST · строки 49–57

```
51 Объявляет — IXRLoadingScreen* LoadingScreen = GetLoadingScreen();
52 Если (LoadingScreen)
54   Вызывает LoadingScreen->ClearSplashes()
```

<a id="sym-796023"></a>

## UXRLoadingScreenFunctionLibrary::AddLoadingScreenSplash

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 59 · function

```
void UXRLoadingScreenFunctionLibrary::AddLoadingScreenSplash(class UTexture * Texture,FVector Translation,FRotator Rotation,FVector2D Size,FRotator DeltaRotation,bool bClearBeforeAdd)
```

AST · строки 59–76

```
61 Объявляет — IXRLoadingScreen* LoadingScreen = GetLoadingScreen();
62 Если (LoadingScreen && Texture)
64   Если (bClearBeforeAdd)
66     Вызывает LoadingScreen->ClearSplashes()
69   Объявляет — IXRLoadingScreen::FSplashDesc Splash;
70   Записывает в Splash.TextureObj значение Texture
71   Записывает в Splash.QuadSize значение Size
72   Записывает в Splash.Transform значение FTransform(Rotation, Translation)
73   Записывает в Splash.DeltaRotation значение FQuat(DeltaRotation)
74   Вызывает LoadingScreen->AddSplash(Splash)
```

<a id="sym-796024"></a>

## UXRLoadingScreenFunctionLibrary::ShowLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 78 · function

```
void UXRLoadingScreenFunctionLibrary::ShowLoadingScreen()
```

AST · строки 78–85

```
80 Объявляет — IXRLoadingScreen* LoadingScreen = GetLoadingScreen();
81 Если (LoadingScreen)
83   Вызывает LoadingScreen->ShowLoadingScreen()
```

<a id="sym-796025"></a>

## UXRLoadingScreenFunctionLibrary::HideLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRLoadingScreenFunctionLibrary.cpp, строка 87 · function

```
void UXRLoadingScreenFunctionLibrary::HideLoadingScreen()
```

AST · строки 87–94

```
89 Объявляет — IXRLoadingScreen* LoadingScreen = GetLoadingScreen();
90 Если (LoadingScreen)
92   Вызывает LoadingScreen->HideLoadingScreen()
```

<a id="sym-796026"></a>

## FXRMotionControllerBase::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/XRMotionControllerBase.cpp, строка 59 · function

```
bool FXRMotionControllerBase::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 59–66

```
62 Записывает в OutbProvidedLinearVelocity значение false
63 Записывает в OutbProvidedAngularVelocity значение false
64 Записывает в OutbProvidedLinearAcceleration значение false
65 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-796027"></a>

## FXRMotionControllerBase::GetControllerOrientationAndPositionForTime

Plugins/Runtime/XRBase/Source/XRBase/Private/XRMotionControllerBase.cpp, строка 68 · function

```
bool FXRMotionControllerBase::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 68–76

```
71 Записывает в OutTimeWasUsed значение false
72 Записывает в OutbProvidedLinearVelocity значение false
73 Записывает в OutbProvidedAngularVelocity значение false
74 Записывает в OutbProvidedLinearAcceleration значение false
75 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-796028"></a>

## FXRMotionControllerBase::EnumerateSources

Plugins/Runtime/XRBase/Source/XRBase/Private/XRMotionControllerBase.cpp, строка 78 · function

```
void FXRMotionControllerBase::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

AST · строки 78–85

```
80 Объявляет — const int32 LegaceSourcesCount = UE_ARRAY_COUNT(XRMotionControllerBase_Impl::LegacySources);
81 Цикл — for (int32 Index = 0; Index < LegaceSourcesCount; ++Index)
83   Вызывает SourcesOut.Add(XRMotionControllerBase_Impl::LegacySources[Index])
```

<a id="sym-796029"></a>

## FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/XRMotionControllerBase.cpp, строка 87 · function

```
bool FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

AST · строки 87–110

```
89 Объявляет — bool bSucess = false;
90 Если (ControllerIndex != INDEX_NONE)
92   Объявляет — EControllerHand DeviceHand;
93   Если (GetHandEnumForSourceName(MotionSource, DeviceHand))
95     Если (DeviceHand == EControllerHand::AnyHand)
97       Записывает в bSucess значение GetControllerOrientationAndPosition(ControllerIndex, EControllerHand::Left, OutOrientation, OutPosition, WorldToMetersScale)
98       Если (!bSucess)
100         Записывает в bSucess значение GetControllerOrientationAndPosition(ControllerIndex, EControllerHand::Right, OutOrientation, OutPosition, WorldToMetersScale)
103     Иначе
105       Записывает в bSucess значение GetControllerOrientationAndPosition(ControllerIndex, DeviceHand, OutOrientation, OutPosition, WorldToMetersScale)
109 Возвращает bSucess
```

<a id="sym-796030"></a>

## FXRMotionControllerBaseLegacy::GetControllerTrackingStatus

Plugins/Runtime/XRBase/Source/XRBase/Private/XRMotionControllerBase.cpp, строка 112 · function

```
ETrackingStatus FXRMotionControllerBaseLegacy::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 112–136

```
114 Если (ControllerIndex != INDEX_NONE)
116   Объявляет — EControllerHand DeviceHand;
117   Если (GetHandEnumForSourceName(MotionSource, DeviceHand))
119     Если (DeviceHand == EControllerHand::AnyHand)
121       Объявляет — FRotator ThrowawayOrientation;
122       Объявляет — FVector ThrowawayPosition;
126       Если (GetControllerOrientationAndPosition(ControllerIndex, EControllerHand::Left, ThrowawayOrientation, ThrowawayPosition, 100.f))
128         Возвращает GetControllerTrackingStatus(ControllerIndex, EControllerHand::Left)
130       Возвращает GetControllerTrackingStatus(ControllerIndex, EControllerHand::Right)
132     Возвращает GetControllerTrackingStatus(ControllerIndex, DeviceHand)
135 Возвращает ETrackingStatus::NotTracked
```

<a id="sym-796031"></a>

## FXRRenderTargetManager::CalculateRenderTargetSize

Plugins/Runtime/XRBase/Source/XRBase/Private/XRRenderTargetManager.cpp, строка 12 · function

```
void FXRRenderTargetManager::CalculateRenderTargetSize(const class FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

AST · строки 12–28

```
14 Вызывает check(IsInGameThread() || IsInRenderingThread())
16 Если (GEngine && GEngine->XRSystem.IsValid())
18   Объявляет — IHeadMountedDisplay* const HMDDevice = GEngine->XRSystem->GetHMDDevice();
19   Если (HMDDevice)
21     Объявляет — const FIntPoint IdealRenderTargetSize = HMDDevice->GetIdealRenderTargetSize();
22     Объявляет — const float PixelDensity = HMDDevice->GetPixelDenity();
23     Записывает в InOutSizeX значение FMath::CeilToInt(IdealRenderTargetSize.X * PixelDensity)
24     Записывает в InOutSizeY значение FMath::CeilToInt(IdealRenderTargetSize.Y * PixelDensity)
25     Вызывает check(InOutSizeX != 0 && InOutSizeY != 0)
```

<a id="sym-796032"></a>

## FXRRenderTargetManager::NeedReAllocateViewportRenderTarget

Plugins/Runtime/XRBase/Source/XRBase/Private/XRRenderTargetManager.cpp, строка 30 · function

```
bool FXRRenderTargetManager::NeedReAllocateViewportRenderTarget(const FViewport & Viewport)
```

AST · строки 30–47

```
32 Вызывает check(IsInGameThread())
34 Если (!ShouldUseSeparateRenderTarget())
36   Возвращает false
39 Объявляет — const FIntPoint ViewportSize = Viewport.GetSizeXY();
40 Объявляет — const FIntPoint RenderTargetSize = Viewport.GetRenderTargetTextureSizeXY();
42 Объявляет — uint32 NewSizeX = ViewportSize.X;
43 Объявляет — uint32 NewSizeY = ViewportSize.Y;
44 Вызывает CalculateRenderTargetSize(Viewport, NewSizeX, NewSizeY)
46 Возвращает (NewSizeX != RenderTargetSize.X || NewSizeY != RenderTargetSize.Y)
```

<a id="sym-796033"></a>

## InRHIOrValidThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRSwapChain.cpp, строка 13 · function

```
bool InRHIOrValidThread()
```

AST · строки 13–40

```
15 Если (GIsThreadedRendering)
17   Если (IsRHIThreadRunning())
19     Если (IsInRHIThread())
21       Возвращает true
24     Если (IsInActualRenderingThread())
26       Возвращает FRHICommandListImmediate::Get().Bypass()
29     Возвращает false
31   Иначе
33     Возвращает IsInActualRenderingThread()
36 Иначе
38   Возвращает IsInGameThread()
```

<a id="sym-796034"></a>

## CheckInRHIThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRSwapChain.cpp, строка 43 · function

```
void CheckInRHIThread()
```

AST · строки 43–48

```
45 Ветка препроцессора — #if DO_CHECK
46   Вызывает check(InRHIOrValidThread())
```

<a id="sym-796035"></a>

## FXRSwapChain::FXRSwapChain

Plugins/Runtime/XRBase/Source/XRBase/Private/XRSwapChain.cpp, строка 50 · function

```
FXRSwapChain::FXRSwapChain(TArray<FTextureRHIRef> && InRHITextureSwapChain,const FTextureRHIRef & AliasedTexture)
```

AST · строки 50–64

```
51 Инициализирует — : RHITexture(AliasedTexture) , RHITextureSwapChain(InRHITextureSwapChain) , SwapChainIndex_RHIThread(0)
55 Вызывает check(RHITexture)
59 Вызывает RHITexture->SetName(TEXT("XRSwapChainAliasedTexture"))
60 Цикл — for (int ChainElement = 0; ChainElement < RHITextureSwapChain.Num(); ++ChainElement)
62   Вызывает RHITextureSwapChain[ChainElement]->SetName(FName(*FString::Printf(TEXT("XRSwapChainBackingTex%d"), ChainElement)))
```

<a id="sym-796036"></a>

## FXRSwapChain::IncrementSwapChainIndex_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRSwapChain.cpp, строка 66 · function

```
void FXRSwapChain::IncrementSwapChainIndex_RHIThread()
```

AST · строки 66–72

```
68 Вызывает CheckInRHIThread()
70 Записывает в SwapChainIndex_RHIThread значение (SwapChainIndex_RHIThread + 1) % GetSwapChainLength()
71 Вызывает GDynamicRHI->RHIAliasTextureResources((FTextureRHIRef&)RHITexture, (FTextureRHIRef&)RHITextureSwapChain[SwapChainIndex_RHIThread])
```

<a id="sym-796037"></a>

## FXRSwapChain::ReleaseResources_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRSwapChain.cpp, строка 75 · function

```
void FXRSwapChain::ReleaseResources_RHIThread()
```

AST · строки 75–81

```
77 Вызывает CheckInRHIThread()
79 Записывает в RHITexture значение nullptr
80 Вызывает RHITextureSwapChain.Empty()
```

<a id="sym-796038"></a>

## ExecuteOnRenderThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 10 · function

```
void ExecuteOnRenderThread_DoNotWait(const TFunction<void ()> & Function)
```

AST · строки 10–18

```
12 Вызывает check(IsInGameThread())
14 Вызывает ENQUEUE_RENDER_COMMAND(ExecuteOnRenderThread)([Function](FRHICommandListImmediate& /*RHICmdList*/) { Function(); })
```

<a id="sym-796039"></a>

## ExecuteOnRenderThread_DoNotWait::__anon07dffe5f0102

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 15 · function

```
ExecuteOnRenderThread_DoNotWait::__anon07dffe5f0102(FRHICommandListImmediate& )
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [Function]
16 Вызывает Function()
```

<a id="sym-796040"></a>

## ExecuteOnRenderThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 20 · function

```
void ExecuteOnRenderThread_DoNotWait(const TFunction<void (FRHICommandListImmediate &)> & Function)
```

AST · строки 20–28

```
22 Вызывает check(IsInGameThread())
24 Вызывает ENQUEUE_RENDER_COMMAND(ExecuteOnRenderThread)([Function](FRHICommandListImmediate& RHICmdList) { Function(RHICmdList); })
```

<a id="sym-796041"></a>

## ExecuteOnRenderThread_DoNotWait::__anon07dffe5f0202

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 25 · function

```
ExecuteOnRenderThread_DoNotWait::__anon07dffe5f0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [Function]
26 Вызывает Function(RHICmdList)
```

<a id="sym-796042"></a>

## ExecuteOnRenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 30 · function

```
void ExecuteOnRenderThread(const TFunctionRef<void ()> & Function)
```

AST · строки 30–39

```
32 Вызывает check(IsInGameThread())
34 Вызывает ENQUEUE_RENDER_COMMAND(ExecuteOnRenderThread)([Function](FRHICommandListImmediate& /*RHICmdList*/) { Function(); })
38 Вызывает FlushRenderingCommands()
```

<a id="sym-796043"></a>

## ExecuteOnRenderThread::__anon07dffe5f0302

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 35 · function

```
ExecuteOnRenderThread::__anon07dffe5f0302(FRHICommandListImmediate& )
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [Function]
36 Вызывает Function()
```

<a id="sym-796044"></a>

## ExecuteOnRenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 41 · function

```
void ExecuteOnRenderThread(const TFunctionRef<void (FRHICommandListImmediate &)> & Function)
```

AST · строки 41–50

```
43 Вызывает check(IsInGameThread())
45 Вызывает ENQUEUE_RENDER_COMMAND(ExecuteOnRenderThread)([Function](FRHICommandListImmediate& RHICmdList) { Function(RHICmdList); })
49 Вызывает FlushRenderingCommands()
```

<a id="sym-796045"></a>

## ExecuteOnRenderThread::__anon07dffe5f0402

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 46 · function

```
ExecuteOnRenderThread::__anon07dffe5f0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [Function]
47 Вызывает Function(RHICmdList)
```

<a id="sym-796046"></a>

## __anon07dffe5f0511::Invoke_Impl

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 55 · function

```
void __anon07dffe5f0511::Invoke_Impl(const TFunction<void ()> & Function,FRHICommandListImmediate & RHICmdList)
```

Передаёт управление Function без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Function()
```

<a id="sym-796047"></a>

## __anon07dffe5f0511::Invoke_Impl

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 59 · function

```
void __anon07dffe5f0511::Invoke_Impl(const TFunctionRef<void ()> & Function,FRHICommandListImmediate & RHICmdList)
```

Передаёт управление Function без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Function()
```

<a id="sym-796048"></a>

## __anon07dffe5f0511::Invoke_Impl

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 63 · function

```
void __anon07dffe5f0511::Invoke_Impl(const TFunction<void (FRHICommandListImmediate &)> & Function,FRHICommandListImmediate & RHICmdList)
```

Передаёт управление Function с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Function(RHICmdList)
```

<a id="sym-796049"></a>

## __anon07dffe5f0511::Invoke_Impl

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 67 · function

```
void __anon07dffe5f0511::Invoke_Impl(const TFunctionRef<void (FRHICommandListImmediate &)> & Function,FRHICommandListImmediate & RHICmdList)
```

Передаёт управление Function с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Function(RHICmdList)
```

<a id="sym-796050"></a>

## __anon07dffe5f0511::FXRFunctionWrapperRHICommand::FXRFunctionWrapperRHICommand

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 77 · function

```
__anon07dffe5f0511::FXRFunctionWrapperRHICommand::FXRFunctionWrapperRHICommand(const T & InFunction)
```

AST · строки 77–80

```
78 Инициализирует — : Function(InFunction)
79 Пустое тело функции.
```

<a id="sym-796051"></a>

## __anon07dffe5f0511::FXRFunctionWrapperRHICommand::Execute

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 82 · function

```
void __anon07dffe5f0511::FXRFunctionWrapperRHICommand::Execute(FRHICommandListBase & RHICmdList)
```

AST · строки 82–85

```
84 Вызывает Invoke_Impl(Function, *static_cast<FRHICommandListImmediate*>(&RHICmdList))
```

<a id="sym-796052"></a>

## __anon07dffe5f0511::ExecuteOnRHIThread_Impl

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 90 · function

```
bool __anon07dffe5f0511::ExecuteOnRHIThread_Impl(const T & Function,bool bFlush)
```

AST · строки 90–110

```
92 Вызывает check(IsInRenderingThread() || IsInRHIThread())
94 Объявляет — FRHICommandListImmediate& RHICmdList = GetImmediateCommandList_ForRenderCommand();
96 Если (!IsInRHIThread() && !RHICmdList.Bypass())
98   Вызывает ALLOC_COMMAND_CL(RHICmdList, FXRFunctionWrapperRHICommand<T>)(Function)
99   Если (bFlush)
101     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
103   Возвращает true
105 Иначе
107   Вызывает Invoke_Impl(Function, RHICmdList)
108   Возвращает false
```

<a id="sym-796053"></a>

## ExecuteOnRHIThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 113 · function

```
bool ExecuteOnRHIThread_DoNotWait(const TFunction<void ()> & Function)
```

Возвращает результат ExecuteOnRHIThread_Impl с аргументами Function, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает ExecuteOnRHIThread_Impl(Function, false)
```

<a id="sym-796054"></a>

## ExecuteOnRHIThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 118 · function

```
bool ExecuteOnRHIThread_DoNotWait(const TFunction<void (FRHICommandListImmediate &)> & Function)
```

Возвращает результат ExecuteOnRHIThread_Impl с аргументами Function, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ExecuteOnRHIThread_Impl(Function, false)
```

<a id="sym-796055"></a>

## ExecuteOnRHIThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 123 · function

```
void ExecuteOnRHIThread(const TFunctionRef<void ()> & Function)
```

Передаёт управление ExecuteOnRHIThread_Impl с аргументами Function, true. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ExecuteOnRHIThread_Impl(Function, true)
```

<a id="sym-796056"></a>

## ExecuteOnRHIThread

Plugins/Runtime/XRBase/Source/XRBase/Private/XRThreadUtils.cpp, строка 128 · function

```
void ExecuteOnRHIThread(const TFunctionRef<void (FRHICommandListImmediate &)> & Function)
```

Передаёт управление ExecuteOnRHIThread_Impl с аргументами Function, true. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает ExecuteOnRHIThread_Impl(Function, true)
```

<a id="sym-796057"></a>

## FXRTrackingSystemBase::FXRTrackingSystemBase

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 21 · function

```
FXRTrackingSystemBase::FXRTrackingSystemBase(IARSystemSupport * InARImplementation)
```

AST · строки 21–25

```
22 Инициализирует — : LoadingScreen(nullptr)
24 Записывает в ARCompositionComponent значение MakeShared<FARSupportInterface , ESPMode::ThreadSafe>(InARImplementation, this)
```

<a id="sym-796058"></a>

## FXRTrackingSystemBase::~FXRTrackingSystemBase

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 27 · function

```
FXRTrackingSystemBase::~FXRTrackingSystemBase()
```

AST · строки 27–40

```
29 Если (ARCompositionComponent.IsValid())
31   Вызывает ARCompositionComponent.Reset()
34 Если (LoadingScreen)
36   Вызывает LoadingScreen->HideLoadingScreen()
37   Операция — delete LoadingScreen
38   Записывает в LoadingScreen значение nullptr
```

<a id="sym-796059"></a>

## FXRTrackingSystemBase::CountTrackedDevices

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 42 · function

```
uint32 FXRTrackingSystemBase::CountTrackedDevices(EXRTrackedDeviceType Type)
```

AST · строки 42–53

```
44 Объявляет — TArray<int32> DeviceIds;
45 Если (EnumerateTrackedDevices(DeviceIds, Type))
47   Возвращает DeviceIds.Num()
49 Иначе
51   Возвращает 0
```

<a id="sym-796060"></a>

## FXRTrackingSystemBase::IsTracking

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 55 · function

```
bool FXRTrackingSystemBase::IsTracking(int32 DeviceId)
```

AST · строки 55–60

```
57 Объявляет — FQuat Orientation;
58 Объявляет — FVector Position;
59 Возвращает GetCurrentPose(DeviceId, Orientation, Position)
```

<a id="sym-796061"></a>

## FXRTrackingSystemBase::GetXRCamera

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 62 · function

```
TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetXRCamera(int32 DeviceId)
```

AST · строки 62–72

```
64 Вызывает check(DeviceId == HMDDeviceId)
67 Если (!XRCamera.IsValid() && IsInGameThread())
69   Записывает в XRCamera значение FSceneViewExtensions::NewExtension<FDefaultXRCamera>(this, DeviceId)
71 Возвращает XRCamera
```

<a id="sym-796062"></a>

## FXRTrackingSystemBase::GetRelativeEyePose

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 74 · function

```
bool FXRTrackingSystemBase::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 74–87

```
76 Записывает в OutOrientation значение FQuat::Identity
77 Записывает в OutPosition значение FVector::ZeroVector
78 Если (DeviceId == IXRTrackingSystem::HMDDeviceId && (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE || ViewIndex == EStereoscopicEye::eSSE_RIGHT_EYE))
80   Записывает в OutPosition значение FVector(0, (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE ? -.5 : .5) * 0.064f * GetWorldToMetersScale(), 0)
81   Возвращает true
83 Иначе
85   Возвращает false
```

<a id="sym-796063"></a>

## FXRTrackingSystemBase::GetTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 89 · function

```
FTransform FXRTrackingSystemBase::GetTrackingToWorldTransform() const
```

AST · строки 89–92

```
91 Возвращает CachedTrackingToWorld
```

<a id="sym-796064"></a>

## FXRTrackingSystemBase::UpdateTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 94 · function

```
void FXRTrackingSystemBase::UpdateTrackingToWorldTransform(const FTransform & TrackingToWorldOverride)
```

Выполняет присваивание CachedTrackingToWorld из TrackingToWorldOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в CachedTrackingToWorld значение TrackingToWorldOverride
```

<a id="sym-796065"></a>

## FXRTrackingSystemBase::CalibrateExternalTrackingSource

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 99 · function

```
void FXRTrackingSystemBase::CalibrateExternalTrackingSource(const FTransform & ExternalTrackingTransform)
```

AST · строки 99–109

```
101 Объявляет — FVector HMDPos;
102 Объявляет — FQuat HMDOrientation;
103 Вызывает GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HMDOrientation, HMDPos)
105 Объявляет — FTransform CameraLocalTransform(HMDOrientation, HMDPos);
107 Записывает в CalibratedOffset значение ExternalTrackingTransform.GetRelativeTransform(CameraLocalTransform * GetTrackingToWorldTransform())
108 Вызывает UE_LOGF(LogHMD, Log, "XRTracker is now using calibrated offset to external tracking source: [%ls]", *CalibratedOffset.GetTranslation().ToCompactString())
```

<a id="sym-796066"></a>

## FXRTrackingSystemBase::UpdateExternalTrackingPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 111 · function

```
void FXRTrackingSystemBase::UpdateExternalTrackingPosition(const FTransform & ExternalTrackingTransform)
```

AST · строки 111–125

```
113 Объявляет — FVector HMDPos;
114 Объявляет — FQuat HMDOrientation;
115 Вызывает GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HMDOrientation, HMDPos)
117 Объявляет — const FTransform CameraLocalTransform(HMDOrientation, HMDPos);
118 Объявляет — const FTransform NewRelativeOffset = ExternalTrackingTransform.GetRelativeTransform(CameraLocalTransform * GetTrackingToWorldTransform());
119 Объявляет — const FTransform DeltaOffset = NewRelativeOffset.GetRelativeTransform(CalibratedOffset);
123 Вызывает SetBaseOrientation((DeltaOffset.GetRotation().Inverse() * GetBaseOrientation()).GetNormalized())
124 Вызывает SetBasePosition(GetBasePosition() - DeltaOffset.GetTranslation())
```

<a id="sym-796067"></a>

## FXRTrackingSystemBase::GetMotionControllerState

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 127 · function

```
void FXRTrackingSystemBase::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType XRControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

AST · строки 127–176

```
129 Записывает в MotionControllerState.bValid значение false
130 Записывает в MotionControllerState.DeviceName значение GetSystemName()
131 Записывает в MotionControllerState.ApplicationInstanceID значение FApp::GetInstanceId()
132 Записывает в MotionControllerState.XRSpaceType значение XRSpaceType
133 Записывает в MotionControllerState.Hand значение Hand
134 Записывает в MotionControllerState.XRControllerPoseType значение XRControllerPoseType
136 Ветка препроцессора — #if WITH_EDITOR
137   Объявляет — const UWorld* const MyWorld = WorldContext ? WorldContext->GetWorld() : nullptr;
141 Объявляет — TArray<UObject*> MotionControllers;
142 Вызывает GetObjectsOfClass(UMotionControllerComponent::StaticClass(), MotionControllers)
143 Цикл — for (int32 MotionControllerIndex = 0; MotionControllerIndex < MotionControllers.Num(); ++MotionControllerIndex)
145   Объявляет — UMotionControllerComponent* MotionController = Cast<UMotionControllerComponent>(MotionControllers[MotionControllerIndex]);
146   Вызывает check(MotionController)
148   Ветка препроцессора — #if WITH_EDITOR
151     Если (MyWorld && (MotionController->GetWorld() != MyWorld))
153       Переходит к следующей итерации — continue;
157   Объявляет — AActor* Owner = MotionController->GetOwner();
158   Если ((Owner != nullptr) && (MotionController->GetTrackingSource() == Hand) && (Owner->GetLocalRole() == ROLE_Authority))
160     Записывает в MotionControllerState.bValid значение true
161     Записывает в MotionControllerState.TrackingStatus значение MotionController->CurrentTrackingStatus
164     Объявляет — const FTransform Transform = MotionController->GetComponentTransform();
165     Записывает в MotionControllerState.ControllerLocation значение Transform.GetLocation()
166     Записывает в MotionControllerState.ControllerRotation значение Transform.GetRotation()
167     Выходит из ближайшего цикла или switch — break;
171 Если (!MotionControllerState.bValid)
173   Вызывает UE_LOGF(LogHMD, Warning, "GetMotionControllerData could not find matching UMotionControllerComponent, Hand: %d", int(Hand))
```

<a id="sym-796068"></a>

## FXRTrackingSystemBase::GetHandTrackingState

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 178 · function

```
void FXRTrackingSystemBase::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

AST · строки 178–184

```
181 Записывает в HandTrackingState.bValid значение false
182 Записывает в HandTrackingState.XRSpaceType значение XRSpaceType
183 Записывает в HandTrackingState.Hand значение Hand
```

<a id="sym-796069"></a>

## FXRTrackingSystemBase::GetCurrentInteractionProfile

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 186 · function

```
bool FXRTrackingSystemBase::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

AST · строки 186–191

```
188 Вызывает UE_LOGF(LogHMD, Warning, "GetCurrentInteractionProfile for %i failed because the current VR tracking system does not support it!", int(Hand))
190 Возвращает false
```

<a id="sym-796070"></a>

## FXRTrackingSystemBase::GetLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 194 · function

```
class:IXRLoadingScreen * FXRTrackingSystemBase::GetLoadingScreen()
```

AST · строки 194–201

```
196 Если (!LoadingScreen)
198   Записывает в LoadingScreen значение CreateLoadingScreen()
200 Возвращает LoadingScreen
```

<a id="sym-796071"></a>

## FXRTrackingSystemBase::CreateLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 203 · function

```
class:IXRLoadingScreen * FXRTrackingSystemBase::CreateLoadingScreen()
```

AST · строки 203–210

```
205 Если (GetStereoRenderingDevice().IsValid() && GetStereoRenderingDevice()->GetStereoLayers() && GetStereoRenderingDevice()->GetStereoLayers()->SupportsLayerState())
207   Возвращает new FDefaultXRLoadingScreen(this)
209 Возвращает nullptr
```

<a id="sym-796072"></a>

## FXRTrackingSystemBase::GetARCompositionComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 213 · function

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetARCompositionComponent()
```

AST · строки 213–216

```
215 Возвращает ARCompositionComponent
```

<a id="sym-796073"></a>

## FXRTrackingSystemBase::GetARCompositionComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 218 · function

```
const TSharedPtr<const FARSupportInterface,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetARCompositionComponent() const
```

AST · строки 218–221

```
220 Возвращает ARCompositionComponent
```

<a id="sym-796074"></a>

## FXRTrackingSystemBase::RefreshTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 223 · function

```
FTransform FXRTrackingSystemBase::RefreshTrackingToWorldTransform(FWorldContext & WorldContext)
```

AST · строки 223–259

```
225 Объявляет — FTransform NewTrackingToWorld = ComputeTrackingToWorldTransform(WorldContext);
227 Объявляет — bool bForcePinUpdate = false;
229 Если (!NewTrackingToWorld.Equals(CachedTrackingToWorld))
231   Записывает в CachedTrackingToWorld значение NewTrackingToWorld
232   Записывает в bForcePinUpdate значение true
235 Объявляет — const AWorldSettings* const WorldSettings = WorldContext.World() ? WorldContext.World()->GetWorldSettings() : nullptr;
236 Если (WorldSettings)
238   Объявляет — float NewWorldToMetersScale = WorldSettings->WorldToMeters;
239   Объявляет — static float CachedWorldToMetersScale = 100.0f;
240   Если (NewWorldToMetersScale != CachedWorldToMetersScale)
242     Записывает в CachedWorldToMetersScale значение NewWorldToMetersScale
243     Записывает в bForcePinUpdate значение true
247 Если (bForcePinUpdate)
250   Объявляет — auto ARSystem = TSharedPtr<FARSupportInterface, ESPMode::ThreadSafe>{ StaticCastSharedPtr<FXRTrackingSystemBase>(GEngine->XRSystem)->GetARCompositionComponent() };
251   Если (ARSystem.IsValid())
253     Объявляет — FARSupportInterface* ARSI = ARSystem.Get();
254     Вызывает ARSI->SetAlignmentTransform(ARSI->GetAlignmentTransform())
258 Возвращает CachedTrackingToWorld
```

<a id="sym-796075"></a>

## FXRTrackingSystemBase::ComputeTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/XRTrackingSystemBase.cpp, строка 261 · function

```
FTransform FXRTrackingSystemBase::ComputeTrackingToWorldTransform(FWorldContext & WorldContext) const
```

AST · строки 261–373

```
263 Объявляет — FTransform TrackingToWorld = FTransform::Identity;
265 Объявляет — UWorld* World = WorldContext.World();
266 Если (World)
269   Объявляет — const ULocalPlayer* XRPlayer = GEngine->GetFirstGamePlayer(World);
271   Если (XRPlayer)
273     Объявляет — const APlayerController* PlayerController = XRPlayer->GetPlayerController(World);
274     Если (PlayerController)
276       Объявляет — const AActor* PlayerViewTarget = PlayerController->GetViewTarget();
283       Объявляет — const bool bUsesImplicitHMDPositioning = XRCamera.IsValid() ? XRCamera->GetUseImplicitHMDPosition() : PlayerViewTarget && PlayerViewTarget->HasActiveCameraComponent();
286       Если (bUsesImplicitHMDPositioning)
288         Объявляет — TArray<UCameraComponent*> CameraComponents;
289         Вызывает PlayerViewTarget->GetComponents(CameraComponents)
291         Объявляет — UCameraComponent* PlayerCamera = nullptr;
292         Перебор — for (UCameraComponent* Cam : CameraComponents)
297           Если (Cam->IsActive())
299             Записывает в PlayerCamera значение Cam
300             Выходит из ближайшего цикла или switch — break;
304         Если (PlayerCamera)
306           Объявляет — USceneComponent* ViewParent = PlayerCamera->GetAttachParent();
307           Если (ViewParent)
309             Записывает в TrackingToWorld значение ViewParent->GetComponentTransform()
311             Если (PlayerCamera->IsUsingAbsoluteLocation())
313               Вызывает TrackingToWorld.SetLocation(FVector::ZeroVector)
316             Если (PlayerCamera->IsUsingAbsoluteRotation())
318               Вызывает TrackingToWorld.SetRotation(FQuat::Identity)
321             Если (PlayerCamera->IsUsingAbsoluteScale())
323               Вызывает TrackingToWorld.SetScale3D(FVector::OneVector)
333       Иначе
335         Объявляет — FVector ViewPos;
339         Объявляет — FRotator ViewRot;
340         Вызывает PlayerController->GetPlayerViewPoint(ViewPos, ViewRot)
346         Если (GEngine->XRSystem.IsValid())
348           Объявляет — FVector HMDPos;
349           Объявляет — FQuat HMDRot;
350           Если (GEngine->XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HMDRot, HMDPos))
355             Записывает в ViewRot значение FRotator(ViewRot.Quaternion() * HMDRot.Inverse())
359         Записывает в TrackingToWorld значение FTransform(ViewRot, ViewPos)
372 Возвращает TrackingToWorld
```

<a id="sym-796076"></a>

## FDefaultSpectatorScreenController::FDefaultSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 22 · prototype

```
UE_API FDefaultSpectatorScreenController::FDefaultSpectatorScreenController(FHeadMountedDisplayBase * InHMDDevice)
```

[Разбор связанной реализации](symbols-0796.md#sym-795801)

<a id="sym-796077"></a>

## FDefaultSpectatorScreenController::~FDefaultSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 25 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDefaultSpectatorScreenController::~FDefaultSpectatorScreenController()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796078"></a>

## FDefaultSpectatorScreenController::FDefaultSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 26 · prototype

```
FDefaultSpectatorScreenController::FDefaultSpectatorScreenController(const FDefaultSpectatorScreenController &)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796079"></a>

## FDefaultSpectatorScreenController::FDefaultSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 27 · prototype

```
FDefaultSpectatorScreenController::FDefaultSpectatorScreenController(FDefaultSpectatorScreenController &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796080"></a>

## FDefaultSpectatorScreenController::operator =

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 28 · prototype

```
FDefaultSpectatorScreenController & FDefaultSpectatorScreenController::operator =(const FDefaultSpectatorScreenController &)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-796081"></a>

## FDefaultSpectatorScreenController::operator =

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 29 · prototype

```
FDefaultSpectatorScreenController & FDefaultSpectatorScreenController::operator =(FDefaultSpectatorScreenController &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-796082"></a>

## FDefaultSpectatorScreenController::GetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 33 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS ESpectatorScreenMode FDefaultSpectatorScreenController::GetSpectatorScreenMode() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795802)

Комментарий исходника

```
ISpectatorScreenController
```

<a id="sym-796083"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 34 · prototype

```
UE_API void FDefaultSpectatorScreenController::SetSpectatorScreenMode(ESpectatorScreenMode Mode)
```

[Разбор связанной реализации](symbols-0796.md#sym-795803)

<a id="sym-796084"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 35 · prototype

```
UE_API void FDefaultSpectatorScreenController::SetSpectatorScreenTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0796.md#sym-795805)

<a id="sym-796085"></a>

## FDefaultSpectatorScreenController::GetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 36 · prototype

```
UE_API UTexture * FDefaultSpectatorScreenController::GetSpectatorScreenTexture() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795806)

<a id="sym-796086"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 37 · prototype

```
UE_API void FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout(const FSpectatorScreenModeTexturePlusEyeLayout & Layout)
```

[Разбор связанной реализации](symbols-0796.md#sym-795807)

<a id="sym-796087"></a>

## FDefaultSpectatorScreenController::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 40 · prototype

```
UE_API void FDefaultSpectatorScreenController::BeginRenderViewFamily(FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795809)

Комментарий исходника

```
Implementation methods called by HMD
```

<a id="sym-796088"></a>

## FDefaultSpectatorScreenController::GetSpectatorScreenMode_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 42 · function

```
ESpectatorScreenMode FDefaultSpectatorScreenController::GetSpectatorScreenMode_RenderThread()
```

AST · строки 42–45

```
44 Возвращает SpectatorScreenMode_RenderThread
```

<a id="sym-796089"></a>

## FDefaultSpectatorScreenController::RenderSpectatorScreen_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 47 · prototype

```
UE_API void FDefaultSpectatorScreenController::RenderSpectatorScreen_RenderThread(class FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FRDGTextureRef LayersTexture,FVector2f WindowSize)
```

[Разбор связанной реализации](symbols-0796.md#sym-795811)

<a id="sym-796090"></a>

## FDefaultSpectatorScreenController::GetFullFlatEyeRect_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 50 · prototype

```
UE_API FIntRect FDefaultSpectatorScreenController::GetFullFlatEyeRect_RenderThread(const FRHITextureDesc & EyeTexture)
```

[Разбор связанной реализации](symbols-0796.md#sym-795812)

<a id="sym-796091"></a>

## FDefaultSpectatorScreenController::AddSpectatorModePass

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 51 · prototype

```
UE_API void FDefaultSpectatorScreenController::AddSpectatorModePass(ESpectatorScreenMode SpectatorMode,class FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,FRDGTextureRef EyeTexture,FRDGTextureRef OtherTexture,FVector2f WindowSize)
```

[Разбор связанной реализации](symbols-0796.md#sym-795815)

<a id="sym-796092"></a>

## FDefaultSpectatorScreenController::GetFallbackRDGTexture

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 52 · prototype

```
UE_API FRDGTextureRef FDefaultSpectatorScreenController::GetFallbackRDGTexture(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-0796.md#sym-795816)

<a id="sym-796093"></a>

## FDefaultSpectatorScreenController::Helpers::GetEyeCroppedToFitRect

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 68 · prototype

```
UE_API FIntRect FDefaultSpectatorScreenController::Helpers::GetEyeCroppedToFitRect(FVector2D EyeCenterPoint,const FIntRect & EyeRect,const FIntRect & TargetRect)
```

[Разбор связанной реализации](symbols-0796.md#sym-795817)

<a id="sym-796094"></a>

## FDefaultSpectatorScreenController::Helpers::GetLetterboxedDestRect

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 69 · prototype

```
UE_API FIntRect FDefaultSpectatorScreenController::Helpers::GetLetterboxedDestRect(const FIntRect & SrcRect,const FIntRect & TargetRect)
```

[Разбор связанной реализации](symbols-0796.md#sym-795818)

<a id="sym-796095"></a>

## FDefaultSpectatorScreenController::CopyEmulatedLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 73 · prototype

```
UE_API void FDefaultSpectatorScreenController::CopyEmulatedLayers(FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,const FIntRect SrcRect,const FIntRect DstRect)
```

[Разбор связанной реализации](symbols-0796.md#sym-795813)

<a id="sym-796096"></a>

## FDefaultSpectatorScreenController::AddSpectatorModePassTexturePlusEye

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultSpectatorScreenController.h, строка 74 · prototype

```
UE_API void FDefaultSpectatorScreenController::AddSpectatorModePassTexturePlusEye(FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,FRDGTextureRef EyeTexture,FRDGTextureRef OtherTexture)
```

[Разбор связанной реализации](symbols-0796.md#sym-795814)

<a id="sym-796097"></a>

## FDefaultStereoLayers::FDefaultStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 25 · prototype

```
UE_API FDefaultStereoLayers::FDefaultStereoLayers(const FAutoRegister & AutoRegister,FHeadMountedDisplayBase * InHMDDevice)
```

[Разбор связанной реализации](symbols-0796.md#sym-795820)

<a id="sym-796098"></a>

## FDefaultStereoLayers::SetupViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 28 · prototype

```
UE_API void FDefaultStereoLayers::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795837)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-796099"></a>

## FDefaultStereoLayers::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 29 · prototype

```
UE_API void FDefaultStereoLayers::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795827)

<a id="sym-796100"></a>

## FDefaultStereoLayers::PostRenderView_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 30 · prototype

```
UE_API void FDefaultStereoLayers::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

Реализация для этой записи пока не установлена.

<a id="sym-796101"></a>

## FDefaultStereoLayers::GetDebugLayerTextures_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 33 · prototype

```
UE_API TArray<FTextureRHIRef,TInlineAllocator<2>> FDefaultStereoLayers::GetDebugLayerTextures_RenderThread()
```

[Разбор связанной реализации](symbols-0796.md#sym-795836)

Комментарий исходника

```
IStereoLayers interface
```

<a id="sym-796102"></a>

## FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 34 · prototype

```
UE_API TArray<FTextureRHIRef,TInlineAllocator<2>> FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread()
```

[Разбор связанной реализации](symbols-0796.md#sym-795834)

<a id="sym-796103"></a>

## FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 52 · prototype

```
FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer(const FLayerDesc & Desc)
```

[Разбор связанной реализации](symbols-0796.md#sym-795825)

<a id="sym-796104"></a>

## FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 54 · prototype

```
FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer(const FStereoLayerToRenderTransfer &)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796105"></a>

## FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 72 · prototype

```
FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender(const FStereoLayerToRenderTransfer & Transfer)
```

[Разбор связанной реализации](symbols-0796.md#sym-795826)

<a id="sym-796106"></a>

## FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 73 · prototype

```
FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender(const FStereoLayerToRender &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796107"></a>

## FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 74 · prototype

```
FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender(FStereoLayerToRender &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796108"></a>

## FDefaultStereoLayers::FStereoLayerToRender::operator <

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 76 · prototype

```
bool FDefaultStereoLayers::FStereoLayerToRender::operator <(const FStereoLayerToRender & Lhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-796109"></a>

## FDefaultStereoLayers::FStereoLayerToRender::operator >

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 77 · prototype

```
bool FDefaultStereoLayers::FStereoLayerToRender::operator >(const FStereoLayerToRender & Lhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-796110"></a>

## FDefaultStereoLayers::StereoLayerRender

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 79 · prototype

```
UE_API void FDefaultStereoLayers::StereoLayerRender(FRHICommandListImmediate & RHICmdList,TArrayView<const FStereoLayerToRender> LayersToRender,const FDefaultStereoLayers_LayerRenderParams & RenderParams)
```

[Разбор связанной реализации](symbols-0796.md#sym-795821)

<a id="sym-796111"></a>

## FDefaultStereoLayers::StereoLayerRender

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 80 · prototype

```
UE_API void FDefaultStereoLayers::StereoLayerRender(FRHICommandListImmediate & RHICmdList,const FStereoLayerToRender & Layer,const FDefaultStereoLayers_LayerRenderParams & RenderParams)
```

[Разбор связанной реализации](symbols-0796.md#sym-795822)

<a id="sym-796112"></a>

## FDefaultStereoLayers::UpdateHmdTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultStereoLayers.h, строка 87 · function

```
void FDefaultStereoLayers::UpdateHmdTransform(const FTransform & InHmdTransform)
```

Выполняет присваивание HmdTransform из InHmdTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в HmdTransform значение InHmdTransform
```

<a id="sym-796113"></a>

## FDefaultXRCamera::FDefaultXRCamera

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 19 · prototype

```
UE_API FDefaultXRCamera::FDefaultXRCamera(const FAutoRegister &,IXRTrackingSystem * InTrackingSystem,int32 InDeviceId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795838)

<a id="sym-796114"></a>

## FDefaultXRCamera::~FDefaultXRCamera

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 21 · prototype

```
FDefaultXRCamera::~FDefaultXRCamera()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796115"></a>

## FDefaultXRCamera::GetSystemName

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 25 · function

```
FName FDefaultXRCamera::GetSystemName() const
```

Возвращает результат TrackingSystem->GetSystemName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TrackingSystem->GetSystemName()
```

<a id="sym-796116"></a>

## FDefaultXRCamera::GetSystemDeviceId

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 32 · function

```
int32 FDefaultXRCamera::GetSystemDeviceId() const
```

AST · строки 32–35

```
34 Возвращает DeviceId
```

<a id="sym-796117"></a>

## FDefaultXRCamera::UseImplicitHMDPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 43 · function

```
void FDefaultXRCamera::UseImplicitHMDPosition(bool bInImplicitHMDPosition)
```

Выполняет присваивание bUseImplicitHMDPosition из bInImplicitHMDPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bUseImplicitHMDPosition значение bInImplicitHMDPosition
```

<a id="sym-796118"></a>

## FDefaultXRCamera::GetUseImplicitHMDPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 51 · function

```
bool FDefaultXRCamera::GetUseImplicitHMDPosition() const
```

AST · строки 51–54

```
53 Возвращает bUseImplicitHMDPosition
```

<a id="sym-796119"></a>

## FDefaultXRCamera::ApplyHMDRotation

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 61 · prototype

```
UE_API void FDefaultXRCamera::ApplyHMDRotation(APlayerController * PC,FRotator & ViewRotation)
```

[Разбор связанной реализации](symbols-0796.md#sym-795839)

Комментарий исходника

```
Optionally called by APlayerController to apply the orientation of the
headset to the PC's rotation. If this is not done then the PC will face
differently than the camera, which might be good (depending on the game).
```

<a id="sym-796120"></a>

## FDefaultXRCamera::UpdatePlayerCamera

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 66 · prototype

```
UE_API bool FDefaultXRCamera::UpdatePlayerCamera(FQuat & CurrentOrientation,FVector & CurrentPosition,float DeltaTime)
```

[Разбор связанной реализации](symbols-0796.md#sym-795841)

Комментарий исходника

```
Apply the orientation and position of the headset to the Camera.
```

<a id="sym-796121"></a>

## FDefaultXRCamera::OverrideFOV

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 68 · prototype

```
UE_API void FDefaultXRCamera::OverrideFOV(float & InOutFOV)
```

[Разбор связанной реализации](symbols-0796.md#sym-795842)

<a id="sym-796122"></a>

## FDefaultXRCamera::SetupLateUpdate

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 71 · prototype

```
UE_API void FDefaultXRCamera::SetupLateUpdate(const FTransform & ParentToWorld,USceneComponent * Component,bool bSkipLateUpdate)
```

[Разбор связанной реализации](symbols-0796.md#sym-795843)

Комментарий исходника

```
Setup state for applying the render thread late update
```

<a id="sym-796123"></a>

## FDefaultXRCamera::CalculateStereoCameraOffset

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 73 · prototype

```
UE_API void FDefaultXRCamera::CalculateStereoCameraOffset(const int32 ViewIndex,FRotator & ViewRotation,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0796.md#sym-795844)

<a id="sym-796124"></a>

## FDefaultXRCamera::SetupViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 77 · prototype

```
UE_API void FDefaultXRCamera::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795848)

<a id="sym-796125"></a>

## FDefaultXRCamera::SetupView

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 78 · prototype

```
UE_API void FDefaultXRCamera::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0796.md#sym-795849)

<a id="sym-796126"></a>

## FDefaultXRCamera::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 79 · prototype

```
UE_API void FDefaultXRCamera::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795846)

<a id="sym-796127"></a>

## FDefaultXRCamera::PreRenderView_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 80 · prototype

```
UE_API void FDefaultXRCamera::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0796.md#sym-795845)

<a id="sym-796128"></a>

## FDefaultXRCamera::PreRenderViewFamily_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 81 · prototype

```
UE_API void FDefaultXRCamera::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0796.md#sym-795847)

<a id="sym-796129"></a>

## FDefaultXRCamera::IsActiveThisFrame_Internal

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRCamera.h, строка 84 · prototype

```
UE_API bool FDefaultXRCamera::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0796.md#sym-795850)

Комментарий исходника

```
FWorldSceneViewExtension interface:
```

<a id="sym-796130"></a>

## FSplashData::FSplashData

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 26 · prototype

```
FSplashData::FSplashData(const IXRLoadingScreen::FSplashDesc & InDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-796131"></a>

## FDefaultXRLoadingScreen::FDefaultXRLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 32 · prototype

```
UE_API FDefaultXRLoadingScreen::FDefaultXRLoadingScreen(class IXRTrackingSystem * InTrackingSystem)
```

[Разбор связанной реализации](symbols-0796.md#sym-795851)

<a id="sym-796132"></a>

## FDefaultXRLoadingScreen::ShowLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 35 · prototype

```
UE_API void FDefaultXRLoadingScreen::ShowLoadingScreen()
```

[Разбор связанной реализации](symbols-0796.md#sym-795853)

Комментарий исходника

```
IXRLoadingScreen interface
```

<a id="sym-796133"></a>

## FDefaultXRLoadingScreen::HideLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 36 · prototype

```
UE_API void FDefaultXRLoadingScreen::HideLoadingScreen()
```

[Разбор связанной реализации](symbols-0796.md#sym-795854)

<a id="sym-796134"></a>

## FDefaultXRLoadingScreen::IsPlayingLoadingMovie

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 37 · prototype

```
UE_API bool FDefaultXRLoadingScreen::IsPlayingLoadingMovie() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795855)

<a id="sym-796135"></a>

## FDefaultXRLoadingScreen::AddReferencedObjects

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 40 · prototype

```
UE_API void FDefaultXRLoadingScreen::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0796.md#sym-795856)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-796136"></a>

## FDefaultXRLoadingScreen::GetReferencerName

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 41 · function

```
FString FDefaultXRLoadingScreen::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDefaultXRLoadingScreen". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("FDefaultXRLoadingScreen")
```

<a id="sym-796137"></a>

## FDefaultXRLoadingScreen::GetStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 45 · prototype

```
UE_API IStereoLayers * FDefaultXRLoadingScreen::GetStereoLayers() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795852)

<a id="sym-796138"></a>

## FDefaultXRLoadingScreen::DoShowSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 48 · prototype

```
UE_API void FDefaultXRLoadingScreen::DoShowSplash(FSplashData & Splash)
```

[Разбор связанной реализации](symbols-0796.md#sym-795858)

<a id="sym-796139"></a>

## FDefaultXRLoadingScreen::DoHideSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 49 · prototype

```
UE_API void FDefaultXRLoadingScreen::DoHideSplash(FSplashData & Splash)
```

[Разбор связанной реализации](symbols-0796.md#sym-795857)

<a id="sym-796140"></a>

## FDefaultXRLoadingScreen::DoAddSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 50 · function

```
void FDefaultXRLoadingScreen::DoAddSplash(FSplashData & Splash)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-796141"></a>

## FDefaultXRLoadingScreen::DoDeleteSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 51 · prototype

```
UE_API void FDefaultXRLoadingScreen::DoDeleteSplash(FSplashData & Splash)
```

[Разбор связанной реализации](symbols-0796.md#sym-795859)

<a id="sym-796142"></a>

## FDefaultXRLoadingScreen::ApplyDeltaRotation

Plugins/Runtime/XRBase/Source/XRBase/Public/DefaultXRLoadingScreen.h, строка 52 · prototype

```
UE_API void FDefaultXRLoadingScreen::ApplyDeltaRotation(const FSplashData & Splash)
```

[Разбор связанной реализации](symbols-0796.md#sym-795860)

<a id="sym-796143"></a>

## FHeadMountedDisplayBase::FHeadMountedDisplayBase

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 21 · prototype

```
UE_API FHeadMountedDisplayBase::FHeadMountedDisplayBase(IARSystemSupport * InARImplementation)
```

[Разбор связанной реализации](symbols-0796.md#sym-795862)

<a id="sym-796144"></a>

## FHeadMountedDisplayBase::~FHeadMountedDisplayBase

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 22 · prototype

```
FHeadMountedDisplayBase::~FHeadMountedDisplayBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796145"></a>

## FHeadMountedDisplayBase::GetHMDName

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 27 · function

```
FName FHeadMountedDisplayBase::GetHMDName() const
```

Возвращает результат GetSystemName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GetSystemName()
```

<a id="sym-796146"></a>

## FHeadMountedDisplayBase::RecordAnalytics

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 32 · prototype

```
UE_API void FHeadMountedDisplayBase::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0796.md#sym-795863)

Комментарий исходника

```
Record analytics - To add custom information logged with the analytics, override PopulateAnalyticsAttributes
```

<a id="sym-796147"></a>

## FHeadMountedDisplayBase::IsHeadTrackingAllowed

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 37 · prototype

```
UE_API bool FHeadMountedDisplayBase::IsHeadTrackingAllowed() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795867)

Комментарий исходника

```
Default IXRTrackingSystem implementation
```

<a id="sym-796148"></a>

## FHeadMountedDisplayBase::IsHeadTrackingEnforced

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 41 · prototype

```
UE_API bool FHeadMountedDisplayBase::IsHeadTrackingEnforced() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795865)

Комментарий исходника

```
Optional IXRTrackingSystem methods.
```

<a id="sym-796149"></a>

## FHeadMountedDisplayBase::SetHeadTrackingEnforced

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 42 · prototype

```
UE_API void FHeadMountedDisplayBase::SetHeadTrackingEnforced(bool bEnabled)
```

[Разбор связанной реализации](symbols-0796.md#sym-795866)

<a id="sym-796150"></a>

## FHeadMountedDisplayBase::GetStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 47 · prototype

```
UE_API IStereoLayers * FHeadMountedDisplayBase::GetStereoLayers()
```

[Разбор связанной реализации](symbols-0796.md#sym-795868)

Комментарий исходника

```
Default stereo layer implementation
```

<a id="sym-796151"></a>

## FHeadMountedDisplayBase::GetHMDDistortionEnabled

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 49 · prototype

```
UE_API bool FHeadMountedDisplayBase::GetHMDDistortionEnabled(EShadingPath ShadingPath) const
```

[Разбор связанной реализации](symbols-0796.md#sym-795869)

<a id="sym-796152"></a>

## FHeadMountedDisplayBase::OnLateUpdateApplied_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 51 · prototype

```
UE_API void FHeadMountedDisplayBase::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795871)

<a id="sym-796153"></a>

## FHeadMountedDisplayBase::CalculateStereoViewOffset

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 53 · prototype

```
UE_API void FHeadMountedDisplayBase::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float WorldToMeters,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0796.md#sym-795872)

<a id="sym-796154"></a>

## FHeadMountedDisplayBase::IsSpectatorScreenActive

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 55 · prototype

```
UE_API bool FHeadMountedDisplayBase::IsSpectatorScreenActive() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795873)

<a id="sym-796155"></a>

## FHeadMountedDisplayBase::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 57 · prototype

```
UE_API class ISpectatorScreenController * FHeadMountedDisplayBase::GetSpectatorScreenController()
```

[Разбор связанной реализации](symbols-0796.md#sym-795874)

<a id="sym-796156"></a>

## FHeadMountedDisplayBase::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 58 · prototype

```
UE_API class ISpectatorScreenController const * FHeadMountedDisplayBase::GetSpectatorScreenController() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795875)

<a id="sym-796157"></a>

## FHeadMountedDisplayBase::GetEyeCenterPoint_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 62 · prototype

```
UE_API FVector2D FHeadMountedDisplayBase::GetEyeCenterPoint_RenderThread(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0796.md#sym-795870)

Комментарий исходника

```
Spectator Screen Hooks into specific implementations
Get the point on the left eye render target which the viewers eye is aimed directly at when looking straight forward. 0,0 is top left.
```

<a id="sym-796158"></a>

## FHeadMountedDisplayBase::GetFullFlatEyeRect_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 64 · function

```
FIntRect FHeadMountedDisplayBase::GetFullFlatEyeRect_RenderThread(const FRHITextureDesc & EyeTexture) const
```

Возвращает результат FIntRect с аргументами 0, 0, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FIntRect(0, 0, 1, 1)
```

<a id="sym-796159"></a>

## FHeadMountedDisplayBase::PopulateAnalyticsAttributes

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 72 · prototype

```
UE_API bool FHeadMountedDisplayBase::PopulateAnalyticsAttributes(TArray<struct FAnalyticsEventAttribute> & EventAttributes)
```

[Разбор связанной реализации](symbols-0796.md#sym-795864)

Комментарий исходника

```
Called by RecordAnalytics when creating the analytics event sent during HMD initialization.

Return false to disable recording the analytics event
```

<a id="sym-796160"></a>

## FHeadMountedDisplayBase::GetOverlayLayerTarget_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 80 · function

```
FTextureRHIRef FHeadMountedDisplayBase::GetOverlayLayerTarget_RenderThread(int32 ViewIndex,FIntRect & InOutViewport)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-796161"></a>

## FHeadMountedDisplayBase::GetSceneLayerTarget_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 86 · function

```
FTextureRHIRef FHeadMountedDisplayBase::GetSceneLayerTarget_RenderThread(int32 ViewIndex,FIntRect & InOutViewport)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–86

```
86 Возвращает nullptr
```

<a id="sym-796162"></a>

## FHeadMountedDisplayBase::CVarSinkHandler

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayBase.h, строка 101 · prototype

```
UE_API void FHeadMountedDisplayBase::CVarSinkHandler()
```

[Разбор связанной реализации](symbols-0796.md#sym-795876)

Комментарий исходника

```
CVar sink for pixel density
```

<a id="sym-796163"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FXRDeviceOnDisconnectDelegate,const FString,OutReason)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FXRDeviceOnDisconnectDelegate,const FString,OutReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-796164"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FXRTimedInputActionDelegate,const float,Value,const FTimespan,Time)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FXRTimedInputActionDelegate,const float,Value,const FTimespan,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-796165"></a>

## UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayEnabled

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 28 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayEnabled()
```

[Разбор связанной реализации](symbols-0796.md#sym-795897)

Комментарий исходника

```
Returns whether or not we are currently using the head mounted display.

@return (Boolean)  status of HMD
```

<a id="sym-796166"></a>

## UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayConnected

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 36 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayConnected()
```

[Разбор связанной реализации](symbols-0796.md#sym-795898)

Комментарий исходника

```
Returns whether or not the HMD hardware is connected and ready to use.  It may or may not actually be in use.

@return (Boolean)  status whether the HMD hardware is connected and ready to use.  It may or may not actually be in use.
```

<a id="sym-796167"></a>

## UHeadMountedDisplayFunctionLibrary::EnableHMD

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 45 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::EnableHMD(bool bEnable)
```

[Разбор связанной реализации](symbols-0796.md#sym-795899)

Комментарий исходника

```
Switches to/from using HMD and stereo rendering.

@param bEnable			(in) 'true' to enable HMD / stereo; 'false' otherwise
@return (Boolean)		True, if the request was successful.
```

<a id="sym-796168"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDDeviceName

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 53 · prototype

```
UE_API FName UHeadMountedDisplayFunctionLibrary::GetHMDDeviceName()
```

[Разбор связанной реализации](symbols-0796.md#sym-795900)

Комментарий исходника

```
Returns the name of the device, so scripts can modify their behaviour appropriately

@return	FName specific to the currently active HMD device type.  "None" implies no device, "Unknown" implies a device with no description.
```

<a id="sym-796169"></a>

## UHeadMountedDisplayFunctionLibrary::GetXRSystemFlags

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 61 · prototype

```
UE_API int32 UHeadMountedDisplayFunctionLibrary::GetXRSystemFlags()
```

[Разбор связанной реализации](symbols-0796.md#sym-795902)

Комментарий исходника

```
Returns the flags for the device, so scripts can modify their behaviour appropriately

@return	IsAR, IsTablet, IsHeadMounted.  Returns false
```

<a id="sym-796170"></a>

## UHeadMountedDisplayFunctionLibrary::GetVersionString

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 67 · prototype

```
UE_API FString UHeadMountedDisplayFunctionLibrary::GetVersionString()
```

[Разбор связанной реализации](symbols-0796.md#sym-795901)

Комментарий исходника

```
Returns name of tracking system specific version string.
```

<a id="sym-796171"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDWornState

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 75 · prototype

```
UE_API EHMDWornState::Type UHeadMountedDisplayFunctionLibrary::GetHMDWornState()
```

[Разбор связанной реализации](symbols-0796.md#sym-795903)

Комментарий исходника

```
Returns the worn state of the device.

@return	Unknown, Worn, NotWorn.  If the platform does not detect this it will always return Unknown.
```

<a id="sym-796172"></a>

## UHeadMountedDisplayFunctionLibrary::GetOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 84 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetOrientationAndPosition(FRotator & DeviceRotation,FVector & DevicePosition)
```

[Разбор связанной реализации](symbols-0796.md#sym-795904)

Комментарий исходника

```
Grabs the current orientation and position for the HMD.  If positional tracking is not available, DevicePosition will be a zero vector

@param DeviceRotation	(out) The device's current rotation
@param DevicePosition	(out) The device's current position, in its own tracking space
```

<a id="sym-796173"></a>

## UHeadMountedDisplayFunctionLibrary::HasValidTrackingPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 90 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::HasValidTrackingPosition()
```

[Разбор связанной реализации](symbols-0796.md#sym-795905)

Комментарий исходника

```
If the HMD supports positional tracking, whether or not we are currently being tracked
```

<a id="sym-796174"></a>

## UHeadMountedDisplayFunctionLibrary::GetNumOfTrackingSensors

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 96 · prototype

```
UE_API int32 UHeadMountedDisplayFunctionLibrary::GetNumOfTrackingSensors()
```

[Разбор связанной реализации](symbols-0796.md#sym-795906)

Комментарий исходника

```
If the HMD has multiple positional tracking sensors, return a total number of them currently connected.
```

<a id="sym-796175"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingSensorParameters

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 115 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetTrackingSensorParameters(FVector & Origin,FRotator & Rotation,float & LeftFOV,float & RightFOV,float & TopFOV,float & BottomFOV,float & Distance,float & NearPlane,float & FarPlane,bool & IsActive,int32 Index=0)
```

[Разбор связанной реализации](symbols-0796.md#sym-795907)

Комментарий исходника

```
If the HMD has a positional sensor, this will return the game-world location of it, as well as the parameters for the bounding region of tracking.
This allows an in-game representation of the legal positional tracking range.  All values will be zeroed if the sensor is not available or the HMD does not support it.

@param Index				(in) Index of the tracking sensor to query
@param Origin			(out) Origin, in world-space, of the sensor
@param Rotation			(out) Rotation, in world-space, of the sensor
@param LeftFOV			(out) Field-of-view, left from center, in degrees, of the valid tracking zone of the sensor
@param RightFOV			(out) Field-of-view, right from center, in degrees, of the valid tracking zone of the sensor
@param TopFOV			(out) Field-of-view, top from center, in degrees, of the valid tracking zone of the sensor
@param BottomFOV			(out) Field-of-view, bottom from center, in degrees, of the valid tracking zone of the sensor
@param Distance			(out) Nominal distance to sensor, in world-space
@param NearPlane			(out) Near plane distance of the tracking volume, in world-space
@param FarPlane			(out) Far plane distance of the tracking volume, in world-space
@param IsActive			(out) True, if the query for the specified sensor succeeded.
```

<a id="sym-796176"></a>

## UHeadMountedDisplayFunctionLibrary::ResetOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 125 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::ResetOrientationAndPosition(float Yaw=0.f,EOrientPositionSelector::Type Options=EOrientPositionSelector::OrientationAndPosition)
```

[Разбор связанной реализации](symbols-0796.md#sym-795908)

Комментарий исходника

```
Resets orientation by setting roll and pitch to 0, assuming that current yaw is forward direction and assuming
current position as a 'zero-point' (for positional tracking). 

@param Yaw				(in) the desired yaw to be set after orientation reset.
@param Options			(in) specifies either position, orientation or both should be reset.
```

<a id="sym-796177"></a>

## UHeadMountedDisplayFunctionLibrary::SetClippingPlanes

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 135 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetClippingPlanes(float Near,float Far)
```

[Разбор связанной реализации](symbols-0796.md#sym-795909)

Комментарий исходника

```
Sets near and far clipping planes (NCP and FCP) for stereo rendering. Similar to 'stereo ncp= fcp' console command, but NCP and FCP set by this
call won't be saved in .ini file.

@param Near				(in) Near clipping plane, in centimeters
@param Far				(in) Far clipping plane, in centimeters
```

<a id="sym-796178"></a>

## UHeadMountedDisplayFunctionLibrary::GetXRSecondaryScreenPercentage

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 150 · prototype

```
UE_API float UHeadMountedDisplayFunctionLibrary::GetXRSecondaryScreenPercentage()
```

[Разбор связанной реализации](symbols-0796.md#sym-795910)

Комментарий исходника

```
Returns the current XR secondary screen precentage. This sets the final
render target size as a percentage of the recommended texture size.

Just before the render target is displayed by the HMD, it's distorted by the device's
runtime compositor to counteract the distortion a user would normally experience
when looking through the device's lenses. The recommended texture size is the
size that will result in no undersampling in the most distorted area of the view
after this step is performed.

@return (float)	The secondary screen percentage to be used in XR mode.
```

<a id="sym-796179"></a>

## UHeadMountedDisplayFunctionLibrary::GetPixelDensity

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 167 · function

```
float UHeadMountedDisplayFunctionLibrary::GetPixelDensity()
```

AST · строки 167–170

```
169 Возвращает GetXRSecondaryScreenPercentage() / 100.0f
```

<a id="sym-796180"></a>

## UHeadMountedDisplayFunctionLibrary::SetWorldToMetersScale

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 178 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetWorldToMetersScale(UObject * WorldContext,float NewScale=100.f)
```

[Разбор связанной реализации](symbols-0796.md#sym-795911)

Комментарий исходника

```
Sets the World to Meters scale, which changes the scale of the world as perceived by the player

@param NewScale	Specifies how many Unreal units correspond to one meter in the real world
```

<a id="sym-796181"></a>

## UHeadMountedDisplayFunctionLibrary::GetWorldToMetersScale

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 186 · prototype

```
UE_API float UHeadMountedDisplayFunctionLibrary::GetWorldToMetersScale(UObject * WorldContext)
```

[Разбор связанной реализации](symbols-0796.md#sym-795912)

Комментарий исходника

```
Returns the World to Meters scale, which corresponds to the scale of the world as perceived by the player

@return	How many Unreal units correspond to one meter in the real world
```

<a id="sym-796182"></a>

## UHeadMountedDisplayFunctionLibrary::SetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 192 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetTrackingOrigin(TEnumAsByte<EHMDTrackingOrigin::Type> Origin)
```

[Разбор связанной реализации](symbols-0796.md#sym-795913)

Комментарий исходника

```
Sets current tracking origin type (eye level or floor level).
```

<a id="sym-796183"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 198 · prototype

```
UE_API TEnumAsByte<EHMDTrackingOrigin::Type> UHeadMountedDisplayFunctionLibrary::GetTrackingOrigin()
```

[Разбор связанной реализации](symbols-0796.md#sym-795914)

Комментарий исходника

```
Returns current tracking origin type (eye level or floor level).
```

<a id="sym-796184"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 205 · prototype

```
UE_API FTransform UHeadMountedDisplayFunctionLibrary::GetTrackingToWorldTransform(UObject * WorldContext)
```

[Разбор связанной реализации](symbols-0796.md#sym-795915)

Комментарий исходника

```
Returns a transform that can be used to convert points from tracking space to world space.
Does NOT include the set WorldToMeters scale, as that is added in by the backing XR system to their tracking space poses.
```

<a id="sym-796185"></a>

## UHeadMountedDisplayFunctionLibrary::CalibrateExternalTrackingToHMD

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 217 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::CalibrateExternalTrackingToHMD(const FTransform & ExternalTrackingTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795916)

Комментарий исходника

```
Called to calibrate the offset transform between an external tracking source and the internal tracking source
(e.g. mocap tracker to and HMD tracker).  This should be called once per session, or when the physical relationship
between the external tracker and internal tracker changes (e.g. it was bumped or reattached).  After calibration,
calling UpdateExternalTrackingPosition will try to correct the internal tracker to the calibrated offset to prevent
drift between the two systems

@param ExternalTrackingTransform		The transform in world-coordinates, of the reference marker of the external tracking system
```

<a id="sym-796186"></a>

## UHeadMountedDisplayFunctionLibrary::UpdateExternalTrackingHMDPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 228 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::UpdateExternalTrackingHMDPosition(const FTransform & ExternalTrackingTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795917)

Комментарий исходника

```
Called after calibration to attempt to pull the internal tracker (e.g. HMD tracking) in line with the external tracker
(e.g. mocap tracker).  This will set the internal tracker's base offset and rotation to match and realign the two systems.
This can be called every tick, or whenever realignment is desired.  Note that this may cause choppy movement if the two
systems diverge relative to each other, or a big jump if called infrequently when there has been significant drift

@param ExternalTrackingTransform		The transform in world-coordinates, of the reference marker of the external tracking system
```

<a id="sym-796187"></a>

## UHeadMountedDisplayFunctionLibrary::GetVRFocusState

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 237 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetVRFocusState(bool & bUseFocus,bool & bHasFocus)
```

[Разбор связанной реализации](symbols-0796.md#sym-795918)

Комментарий исходника

```
Returns current state of VR focus.

@param bUseFocus		(out) if set to true, then this App does use VR focus.
@param bHasFocus		(out) if set to true, then this App currently has VR focus.
```

<a id="sym-796188"></a>

## UHeadMountedDisplayFunctionLibrary::IsSpectatorScreenModeControllable

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 243 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::IsSpectatorScreenModeControllable()
```

[Разбор связанной реализации](symbols-0796.md#sym-795920)

Комментарий исходника

```
Return true if spectator screen mode control is available.
```

<a id="sym-796189"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 250 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenMode(ESpectatorScreenMode Mode)
```

[Разбор связанной реализации](symbols-0796.md#sym-795921)

Комментарий исходника

```
Sets the social screen mode.
@param Mode				(in) The social screen Mode.
```

<a id="sym-796190"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 257 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0796.md#sym-795922)

Комментарий исходника

```
Change the texture displayed on the social screen
@param	InTexture: new Texture2D
```

<a id="sym-796191"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenModeTexturePlusEyeLayout

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 269 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenModeTexturePlusEyeLayout(FVector2D EyeRectMin,FVector2D EyeRectMax,FVector2D TextureRectMin,FVector2D TextureRectMax,bool bDrawEyeFirst=true,bool bClearBlack=false,bool bUseAlpha=false)
```

[Разбор связанной реализации](symbols-0796.md#sym-795923)

Комментарий исходника

```
Setup the layout for ESpectatorScreenMode::TexturePlusEye.
@param	EyeRectMin: min of screen rectangle the eye will be drawn in.  0-1 normalized.
@param	EyeRectMax: max of screen rectangle the eye will be drawn in.  0-1 normalized.
@param	TextureRectMin: min of screen rectangle the texture will be drawn in.  0-1 normalized.
@param	TextureRectMax: max of screen rectangle the texture will be drawn in.  0-1 normalized.
@param	bDrawEyeFirst: if true the eye is drawn before the texture, if false the reverse.
@param	bClearBlack: if true the render target will be drawn black before either rect is drawn.
```

<a id="sym-796192"></a>

## UHeadMountedDisplayFunctionLibrary::SetHMDColorScaleAndBias

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 281 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::SetHMDColorScaleAndBias(FLinearColor ColorScale,FLinearColor ColorBias)
```

[Разбор связанной реализации](symbols-0796.md#sym-795942)

Комментарий исходника

```
Multiply the post-compositor frame by a color and add a bias.
LayerColor = LayerColor * ColorScale + ColorBias

@param ColorScale		(in) Color to multiply the compositor layer by
@param ColorBias			(in) Color to offset the compositor layer by

@return  (boolean)		True if successful, false if unsuccessful or unsupported.
```

<a id="sym-796193"></a>

## UHeadMountedDisplayFunctionLibrary::EnumerateTrackedDevices

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 292 · prototype

```
UE_API TArray<FXRDeviceId> UHeadMountedDisplayFunctionLibrary::EnumerateTrackedDevices(const FName SystemId=NAME_None,EXRTrackedDeviceType DeviceType=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0796.md#sym-795924)

Комментарий исходника

```
Cross XR-System query that will list all XR devices currently being tracked.

@param  SystemId		(Optional) Specifies an explicit system to poll devices from (use if you want only devices belonging to one explicit XR ecosystem, e.g. 'OculusHMD', or 'OpenXR')
@param  DeviceType	Specifies the type of device to query for - defaults to 'Any' (meaning 'All').

@return A list of device identifiers matching the query. Use these to query and operate on the device (e.g. through GetDevicePose, AddDeviceVisualizationComponent, etc.)
```

<a id="sym-796194"></a>

## UHeadMountedDisplayFunctionLibrary::GetDevicePose

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 304 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetDevicePose(const FXRDeviceId & XRDeviceId,bool & bIsTracked,FRotator & Orientation,bool & bHasPositionalTracking,FVector & Position)
```

[Разбор связанной реализации](symbols-0796.md#sym-795925)

Комментарий исходника

```
Cross XR-System query that returns a specific device's tracked position and orientation (in tracking space).

@param  XRDeviceId				Specifies the device you're querying for.
@param  bIsTracked				[out] Details if the specified device is tracked (i.e. should the rest of the outputs be used)
@param  Orientation				[out] Represents the device's current rotation - NOTE: this value is not late updated and will be behind the render thread
@param  bHasPositionalTracking	[out] Details if the specified device has positional tracking (i.e. if the position output should be used)
@param  Position					[out] Represents the device's current position - NOTE: this value is not late updated and will be behind the render thread
```

<a id="sym-796195"></a>

## UHeadMountedDisplayFunctionLibrary::GetDeviceWorldPose

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 316 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetDeviceWorldPose(UObject * WorldContext,const FXRDeviceId & XRDeviceId,bool & bIsTracked,FRotator & Orientation,bool & bHasPositionalTracking,FVector & Position)
```

[Разбор связанной реализации](symbols-0796.md#sym-795926)

Комментарий исходника

```
Cross XR-System query that returns a specific device's position and orientation in world space.

@param  XRDeviceId				Specifies the device you're querying for.
@param  bIsTracked				[out] Details if the specified device is tracked (i.e. should the rest of the outputs be used)
@param  Orientation				[out] Represents the device's current rotation - NOTE: this value is not late updated and will be behind the render thread
@param  bHasPositionalTracking	[out] Details if the specified device has positional tracking (i.e. if the position output should be used)
@param  Position					[out] Represents the device's current position - NOTE: this value is not late updated and will be behind the render thread
```

<a id="sym-796196"></a>

## UHeadMountedDisplayFunctionLibrary::IsDeviceTracking

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 324 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::IsDeviceTracking(const FXRDeviceId & XRDeviceId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795927)

Комментарий исходника

```
Cross XR-System query that returns whether the specified device is tracked or not.

@param  XRDeviceId	Specifies the device you're querying for.
```

<a id="sym-796197"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDData

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 330 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetHMDData(UObject * WorldContext,FXRHMDData & HMDData)
```

[Разбор связанной реализации](symbols-0796.md#sym-795928)

Комментарий исходника

```
Cross XR-System query that returns critical information about the HMD display (position, orientation, device name)
```

<a id="sym-796198"></a>

## UHeadMountedDisplayFunctionLibrary::GetMotionControllerState

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 341 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType ControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795929)

Комментарий исходника

```
Cross XR-System query that returns critical information about the motion controller (position, orientation)

@param  WorldContext				Any object in the world (the player pawn would work).  Used in PIE to make sure we get this data from a motioncontroller component that is currently active, rather than one in an editor view world that is never tracked.
@param  XRSpaceType				Can switch between unreal world coordinates and tracking space coordinates.  Tracking space may be useful with non-1:1 world scales.
@param  Hand						Indicates which hand we want data for.
@param  MotionControllerData		[out] Struct filled with information about the motion controller state.
```

<a id="sym-796199"></a>

## UHeadMountedDisplayFunctionLibrary::GetHandTrackingState

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 352 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795930)

Комментарий исходника

```
Cross XR-System query that returns critical information about the motion controller (position, orientation, hand/finger position)

@param  WorldContext				Any object in the world (the player pawn would work).  Used in PIE to make sure we get this data from a motioncontroller component that is currently active, rather than one in an editor view world that is never tracked.
@param  XRSpaceType				Can switch between unreal world coordinates and tracking space coordinates.  Tracking space may be useful with non-1:1 world scales.
@param  Hand						Indicates which hand we want data for.
@param  HandTrackingData			[out] Struct filled with information about the hand tracking state.
```

<a id="sym-796200"></a>

## UHeadMountedDisplayFunctionLibrary::GetCurrentInteractionProfile

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 359 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

[Разбор связанной реализации](symbols-0796.md#sym-795931)

Комментарий исходника

```
Get the openXR interaction profile name for the given controller. Returns true if the openxr call is successfully made.  The string may be empty
if there is no interaction profile associated with the controller.
```

<a id="sym-796201"></a>

## UHeadMountedDisplayFunctionLibrary::ConnectRemoteXRDevice

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 363 · prototype

```
UE_API EXRDeviceConnectionResult::Type UHeadMountedDisplayFunctionLibrary::ConnectRemoteXRDevice(const FString & IpAddress,const int32 BitRate)
```

[Разбор связанной реализации](symbols-0796.md#sym-795932)

Комментарий исходника

```
Connect to a remote device
```

<a id="sym-796202"></a>

## UHeadMountedDisplayFunctionLibrary::DisconnectRemoteXRDevice

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 366 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::DisconnectRemoteXRDevice()
```

[Разбор связанной реализации](symbols-0796.md#sym-795933)

Комментарий исходника

```
Disconnect remote AR Device
```

<a id="sym-796203"></a>

## UHeadMountedDisplayFunctionLibrary::SetXRDisconnectDelegate

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 368 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetXRDisconnectDelegate(const FXRDeviceOnDisconnectDelegate & InDisconnectedDelegate)
```

[Разбор связанной реализации](symbols-0796.md#sym-795934)

<a id="sym-796204"></a>

## UHeadMountedDisplayFunctionLibrary::SetXRTimedInputActionDelegate

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 379 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::SetXRTimedInputActionDelegate(const FName & ActionName,const FXRTimedInputActionDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0796.md#sym-795935)

Комментарий исходника

```
Hook up a delegate to get an OpenXR action event with action time.  
For a boolean input the the 'value' parameter of the delegate will be 1.0 for a press and 0.0 for a release.  For an analog input the value's range is action and platform specific.
Use in combination with GetControllerTransformForTime2 for potentially improved temporal transform precision and velocity data. 
"Left Grip" is an example of a valid ActionName.
Note: this is likely to be replaced by native support for event times in the core input system at some time in the future.
```

<a id="sym-796205"></a>

## UHeadMountedDisplayFunctionLibrary::ClearXRTimedInputActionDelegate

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 382 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::ClearXRTimedInputActionDelegate(const FName & ActionPath)
```

[Разбор связанной реализации](symbols-0796.md#sym-795936)

Комментарий исходника

```
** Clear a delegate to get an OpenXR action event with action time.*/
```

<a id="sym-796206"></a>

## UHeadMountedDisplayFunctionLibrary::GetControllerTransformForTime2

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 397 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::GetControllerTransformForTime2(UObject * WorldContext,const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & bTimeWasUsed,FRotator & Orientation,FVector & Position,bool & bProvidedLinearVelocity,FVector & LinearVelocity,bool & bProvidedAngularVelocity,FRotator & AngularVelocity,bool & bProvidedLinearAcceleration,FVector & LinearAcceleration)
```

[Разбор связанной реализации](symbols-0796.md#sym-795937)

Комментарий исходника

```
Get the transform and potentially velocity data at a specified time near the current frame in unreal world space.
This is intended for use with sub-frame input action timing data from SetXRTimedInputActionDelegate, or future support for timestamps in the core input system.
The valid time window is platform dependent, but the intention per OpenXR is to fetch transforms for times from, at most, the previous few frames in the past or future.
The OpenXR spec suggests that 50ms in the past should return an accurate result.  There is no guarantee for the future, but the underlying system is likely to have been
designed to predict out to about 50ms as well.
On some platforms this  will always just return a cached position and rotation, ignoring time.  bTimeWasUsed will be false in that case.
AngularVelocity is a Rotator in degrees/second.  
Be aware that this Rotator may have windings (rotations greater than 360 degrees) and some mathmatical operations (such as conversion to quaternion) will remove the windings.
In some cases that is OK becuase the resulting final rotation is the same, but in some cases it would generate incorrect results.
```

<a id="sym-796207"></a>

## UHeadMountedDisplayFunctionLibrary::GetPlayAreaBounds

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 403 · prototype

```
UE_API FVector2D UHeadMountedDisplayFunctionLibrary::GetPlayAreaBounds(TEnumAsByte<EHMDTrackingOrigin::Type> Origin=EHMDTrackingOrigin::Stage)
```

[Разбор связанной реализации](symbols-0796.md#sym-795938)

Комментарий исходника

```
Get the bounds of the area where the user can freely move while remaining tracked centered around the specified origin
```

<a id="sym-796208"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingOriginTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 409 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::GetTrackingOriginTransform(TEnumAsByte<EHMDTrackingOrigin::Type> Origin,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795939)

Комментарий исходника

```
Get the transform of the specified tracking origin, if available.
```

<a id="sym-796209"></a>

## UHeadMountedDisplayFunctionLibrary::GetPlayAreaRect

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 415 · prototype

```
UE_API bool UHeadMountedDisplayFunctionLibrary::GetPlayAreaRect(FTransform & OutTransform,FVector2D & OutRect)
```

[Разбор связанной реализации](symbols-0796.md#sym-795940)

Комментарий исходника

```
Get the transform and dimensions of the playable area rectangle.  Returns false if none currently specified/available.
```

<a id="sym-796210"></a>

## UHeadMountedDisplayFunctionLibrary::BreakKey

Plugins/Runtime/XRBase/Source/XRBase/Public/HeadMountedDisplayFunctionLibrary.h, строка 419 · prototype

```
UE_API void UHeadMountedDisplayFunctionLibrary::BreakKey(FKey InKey,FString & InteractionProfile,EControllerHand & Hand,FName & MotionSource,FString & Indentifier,FString & Component)
```

[Разбор связанной реализации](symbols-0796.md#sym-795941)

Комментарий исходника

```
Breaks an XR key apart into the interaction profile, handedness, motion source, indentifier and component.
```

<a id="sym-796211"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackedDeviceCountManagementNecessary

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 28 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackedDeviceCountManagementNecessary()
```

[Разбор связанной реализации](symbols-0796.md#sym-795945)

Комментарий исходника

```
Returns true if it is necessary for the game to manage how many motion tracked devices it is asking to be tracked simultaneously.
On some platforms this is unnecessary because all supported devices can be tracked simultaneously.

@return (Boolean) true if the game might need to manage which motion tracked devices are actively tracked.
```

<a id="sym-796212"></a>

## UMotionTrackedDeviceFunctionLibrary::SetIsControllerMotionTrackingEnabledByDefault

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 36 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::SetIsControllerMotionTrackingEnabledByDefault(bool Enable)
```

[Разбор связанной реализации](symbols-0796.md#sym-795946)

Комментарий исходника

```
Set whether motion tracked controllers activate on creation by default, or do not and must be explicitly activated.

@param Require					(in) True means controllers are enabled by default.  Enables beyond the controller count limit will fail.
```

<a id="sym-796213"></a>

## UMotionTrackedDeviceFunctionLibrary::GetMaximumMotionTrackedControllerCount

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 44 · prototype

```
UE_API int32 UMotionTrackedDeviceFunctionLibrary::GetMaximumMotionTrackedControllerCount()
```

[Разбор связанной реализации](symbols-0796.md#sym-795947)

Комментарий исходника

```
Get the maximum number of controllers that can be tracked.

@return (int) number of controllers that can be tracked, or -1 if there is no limit (IsMotionTrackedDeviceCountManagementNecessary() should return false).
```

<a id="sym-796214"></a>

## UMotionTrackedDeviceFunctionLibrary::GetMotionTrackingEnabledControllerCount

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 52 · prototype

```
UE_API int32 UMotionTrackedDeviceFunctionLibrary::GetMotionTrackingEnabledControllerCount()
```

[Разбор связанной реализации](symbols-0796.md#sym-795948)

Комментарий исходника

```
Get the number of controllers for which tracking is enabled.

@return (int) number of controllers tracked now, or -1 if this query is unsupported (IsMotionTrackedDeviceCountManagementNecessary() should return false).
```

<a id="sym-796215"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForDevice

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 63 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForDevice(int32 PlayerIndex,EControllerHand Hand)
```

[Разбор связанной реализации](symbols-0796.md#sym-795955)

Комментарий исходника

```
Returns true if tracking is enabled for the specified device.

@param PlayerIndex					(in) The index of the player.
@param Hand							(in) The tracked device type.

@return (Boolean) true if the specified device is set to be tracked.
```

<a id="sym-796216"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForSource

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 74 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForSource(int32 PlayerIndex,FName SourceName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795956)

Комментарий исходника

```
Returns true if tracking is enabled for the specified device.

@param PlayerIndex					(in) The index of the player.
@param SourceName					(in) The tracked device id.

@return (Boolean) true if the specified device is set to be tracked.
```

<a id="sym-796217"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForComponent

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 84 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForComponent(const class UMotionControllerComponent * MotionControllerComponent)
```

[Разбор связанной реализации](symbols-0796.md#sym-795957)

Комментарий исходника

```
Returns true if tracking is enabled for the specified device.

@param MotionControllerComponent		(in) The motion controller component who's associated device is targeted.

@return (Boolean) true if the specified device is set to be tracked.
```

<a id="sym-796218"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfDevice

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 95 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfDevice(int32 PlayerIndex,EControllerHand Hand)
```

[Разбор связанной реализации](symbols-0796.md#sym-795949)

Комментарий исходника

```
Enable tracking of the specified controller, by player index and tracked device type.

@param PlayerIndex					(in) The index of the player.
@param Hand							(in) The device type.

@return (Boolean) true if the specified device is now set to be tracked.  This could fail due to tracking limits, or on invalid input.
```

<a id="sym-796219"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfSource

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 106 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfSource(int32 PlayerIndex,FName SourceName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795950)

Комментарий исходника

```
Enable tracking of the specified controller, by player index and tracked device type.

@param PlayerIndex					(in) The index of the player.
@param SourceName					(in) The device id.

@return (Boolean) true if the specified device is now set to be tracked.  This could fail due to tracking limits, or on invalid input.
```

<a id="sym-796220"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingForComponent

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 116 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingForComponent(class UMotionControllerComponent * MotionControllerComponent)
```

[Разбор связанной реализации](symbols-0796.md#sym-795951)

Комментарий исходника

```
Enable tracking of the specified controller, by player index and tracked device type.

@param MotionControllerComponent		(in) The motion controller component who's associated device is targeted.

@return (Boolean) true if the specified device is now set to be tracked.  This could fail due to tracking limits, or on invalid input.
```

<a id="sym-796221"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfDevice

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 125 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfDevice(int32 PlayerIndex,EControllerHand Hand)
```

[Разбор связанной реализации](symbols-0796.md#sym-795952)

Комментарий исходника

```
Disable tracking of the specified controller, by player index and tracked device type.

@param PlayerIndex					(in) The index of the player.
@param Hand							(in) The tracked device type.
```

<a id="sym-796222"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfSource

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 134 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfSource(int32 PlayerIndex,FName SourceName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795953)

Комментарий исходника

```
Disable tracking of the specified controller, by player index and tracked device type.

@param PlayerIndex					(in) The index of the player.
@param SourceName					(in) The tracked device id.
```

<a id="sym-796223"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingForComponent

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 142 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingForComponent(const class UMotionControllerComponent * MotionControllerComponent)
```

[Разбор связанной реализации](symbols-0796.md#sym-795954)

Комментарий исходника

```
Disable tracking of the specified controller, by player index and tracked device type.

@param MotionControllerComponent		(in) The motion controller component who's associated device is targeted.
```

<a id="sym-796224"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfAllControllers

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 148 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfAllControllers()
```

[Разбор связанной реализации](symbols-0796.md#sym-795958)

Комментарий исходника

```
Disable tracking for all controllers.
```

<a id="sym-796225"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfControllersForPlayer

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 156 · prototype

```
UE_API void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfControllersForPlayer(int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0796.md#sym-795959)

Комментарий исходника

```
Disable tracking for all controllers associated with the specified player.

@param PlayerIndex					(in) The index of the player.
```

<a id="sym-796226"></a>

## UMotionTrackedDeviceFunctionLibrary::EnumerateMotionSources

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 163 · prototype

```
UE_API TArray<FName> UMotionTrackedDeviceFunctionLibrary::EnumerateMotionSources()
```

[Разбор связанной реализации](symbols-0796.md#sym-795960)

Комментарий исходника

```
Returns a list of all available motion sources (FNames associated with 
discrete tracking data that can be used to drive MotionControllerComponents).
```

<a id="sym-796227"></a>

## UMotionTrackedDeviceFunctionLibrary::GetActiveTrackingSystemName

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 170 · prototype

```
UE_API FName UMotionTrackedDeviceFunctionLibrary::GetActiveTrackingSystemName()
```

[Разбор связанной реализации](symbols-0796.md#sym-795961)

Комментарий исходника

```
Returns the system name used to distinguish the current tracking system.
If no XR tracking system is active, then the name 'None' is returned.
```

<a id="sym-796228"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionSourceTracking

Plugins/Runtime/XRBase/Source/XRBase/Public/MotionTrackedDeviceFunctionLibrary.h, строка 178 · prototype

```
UE_API bool UMotionTrackedDeviceFunctionLibrary::IsMotionSourceTracking(int32 PlayerIndex,FName SourceName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795962)

Комментарий исходника

```
Queries the specified source's tracking status and returns true if it has tracking.

@return Tracking status of the specified controller.
```

<a id="sym-796229"></a>

## FSimpleLayerManager::FLayerData::FLayerData

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 37 · function

```
FSimpleLayerManager::FLayerData::FLayerData(uint32 InNext,bool bInShowBackground=true)
```

AST · строки 37–37

```
37 Инициализирует — : Layers(), NextLayerId(InNext), bShowBackground(bInShowBackground)
37 Пустое тело функции.
```

<a id="sym-796230"></a>

## FSimpleLayerManager::FLayerData::FLayerData

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 38 · function

```
FSimpleLayerManager::FLayerData::FLayerData(const FLayerData & In)
```

AST · строки 38–38

```
38 Инициализирует — : Layers(In.Layers), NextLayerId(In.NextLayerId), bShowBackground(In.bShowBackground)
38 Пустое тело функции.
```

<a id="sym-796231"></a>

## FSimpleLayerManager::LayerState

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 42 · function

```
FLayerData & FSimpleLayerManager::LayerState(int Level=0)
```

Возвращает результат LayerStack.Last с аргументами Level. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает LayerStack.Last(Level)
```

<a id="sym-796232"></a>

## FSimpleLayerManager::LayerState

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 43 · function

```
const FLayerData & FSimpleLayerManager::LayerState(int Level=0) const
```

Возвращает результат LayerStack.Last с аргументами Level. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–43

```
43 Возвращает LayerStack.Last(Level)
```

<a id="sym-796233"></a>

## FSimpleLayerManager::StereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 44 · function

```
TMap<uint32,FLayerDesc> & FSimpleLayerManager::StereoLayers(int Level=0)
```

Границы Ctags · строки 44–44

```
44 Возвращает LayerState(Level).Layers
```

<a id="sym-796234"></a>

## FSimpleLayerManager::StereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 45 · function

```
const TMap<uint32,FLayerDesc> & FSimpleLayerManager::StereoLayers(int Level=0) const
```

Границы Ctags · строки 45–45

```
45 Возвращает LayerState(Level).Layers
```

<a id="sym-796235"></a>

## FSimpleLayerManager::MakeLayerId

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 46 · function

```
uint32 FSimpleLayerManager::MakeLayerId()
```

AST · строки 46–46

```
46 Возвращает LayerState().NextLayerId++
```

<a id="sym-796236"></a>

## FSimpleLayerManager::FindLayerById

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 48 · function

```
FLayerDesc * FSimpleLayerManager::FindLayerById(uint32 LayerId,int32 & OutLevel)
```

AST · строки 48–66

```
50 Если (LayerId == FLayerDesc::INVALID_LAYER_ID || LayerId >= LayerState().NextLayerId)
52   Возвращает nullptr
56 Цикл — for (int32 I = 0; I < LayerStack.Num(); I++)
58   Объявляет — FLayerDesc* Found = StereoLayers(I).Find(LayerId);
59   Если (Found)
61     Записывает в OutLevel значение I
62     Возвращает Found
65 Возвращает nullptr
```

<a id="sym-796237"></a>

## FSimpleLayerManager::UpdateLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 70 · function

```
void FSimpleLayerManager::UpdateLayer(FLayerDesc & Layer,uint32 LayerId,bool bIsValid)
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-796238"></a>

## FSimpleLayerManager::GetStereoLayersDirty

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 73 · function

```
bool FSimpleLayerManager::GetStereoLayersDirty()
```

AST · строки 73–78

```
75 Вызывает check(IsInGameThread())
77 Возвращает bStereoLayersDirty
```

<a id="sym-796239"></a>

## FSimpleLayerManager::ForEachLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 81 · function

```
void FSimpleLayerManager::ForEachLayer(TFunction<void (uint32,FLayerDesc &)> Func,bool bMarkClean=true)
```

AST · строки 81–94

```
83 Вызывает check(IsInGameThread())
85 Перебор — for (auto& Pair : StereoLayers())
87   Вызывает Func(Pair.Key, Pair.Value)
90 Если (bMarkClean)
92   Записывает в bStereoLayersDirty значение false
```

<a id="sym-796240"></a>

## FSimpleLayerManager::FSimpleLayerManager

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 98 · function

```
FSimpleLayerManager::FSimpleLayerManager()
```

AST · строки 98–102

```
99 Инициализирует — : bStereoLayersDirty(false) , LayerStack{ 1 }
101 Пустое тело функции.
```

<a id="sym-796241"></a>

## FSimpleLayerManager::~FSimpleLayerManager

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 104 · function

```
FSimpleLayerManager::~FSimpleLayerManager()
```

AST · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-796242"></a>

## FSimpleLayerManager::FSimpleLayerManager

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 107 · prototype

```
FSimpleLayerManager::FSimpleLayerManager(const FSimpleLayerManager &)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796243"></a>

## FSimpleLayerManager::FSimpleLayerManager

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 108 · prototype

```
FSimpleLayerManager::FSimpleLayerManager(FSimpleLayerManager &&)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796244"></a>

## FSimpleLayerManager::operator =

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 109 · prototype

```
FSimpleLayerManager & FSimpleLayerManager::operator =(const FSimpleLayerManager &)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-796245"></a>

## FSimpleLayerManager::operator =

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 110 · prototype

```
FSimpleLayerManager & FSimpleLayerManager::operator =(FSimpleLayerManager &&)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-796246"></a>

## FSimpleLayerManager::CreateLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 113 · function

```
uint32 FSimpleLayerManager::CreateLayer(const FLayerDesc & InLayerDesc)
```

AST · строки 113–124

```
115 Вызывает check(IsInGameThread())
117 Объявляет — uint32 LayerId = MakeLayerId();
118 Вызывает check(LayerId != FLayerDesc::INVALID_LAYER_ID)
119 Объявляет — FLayerDesc& NewLayer = StereoLayers().Emplace(LayerId, InLayerDesc);
120 Записывает в NewLayer.Id значение LayerId
121 Вызывает UpdateLayer(NewLayer, LayerId, InLayerDesc.IsVisible())
122 Записывает в bStereoLayersDirty значение true
123 Возвращает LayerId
```

<a id="sym-796247"></a>

## FSimpleLayerManager::DestroyLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 126 · function

```
void FSimpleLayerManager::DestroyLayer(uint32 LayerId)
```

AST · строки 126–149

```
128 Вызывает check(IsInGameThread())
130 Если (LayerId == FLayerDesc::INVALID_LAYER_ID || LayerId >= LayerState().NextLayerId)
132   Завершает вызов без значения
135 Объявляет — int32 FoundLevel;
136 Объявляет — FLayerDesc* Found = FindLayerById(LayerId, FoundLevel);
139 Если (Found)
141   Если (FoundLevel == 0)
143     Вызывает UpdateLayer(*Found, LayerId, false)
144     Записывает в bStereoLayersDirty значение true
147   Вызывает StereoLayers(FoundLevel).Remove(LayerId)
```

<a id="sym-796248"></a>

## FSimpleLayerManager::SetLayerDesc

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 151 · function

```
void FSimpleLayerManager::SetLayerDesc(uint32 LayerId,const FLayerDesc & InLayerDesc)
```

AST · строки 151–175

```
153 Вызывает check(IsInGameThread())
155 Если (LayerId == FLayerDesc::INVALID_LAYER_ID)
157   Завершает вызов без значения
161 Объявляет — int32 FoundLevel;
162 Объявляет — FLayerDesc* Found = FindLayerById(LayerId, FoundLevel);
163 Если (Found)
165   Записывает в *Found значение InLayerDesc
166   Записывает в Found->Id значение LayerId
169   Если (FoundLevel == 0)
171     Вызывает UpdateLayer(*Found, LayerId, InLayerDesc.IsVisible())
172     Записывает в bStereoLayersDirty значение true
```

<a id="sym-796249"></a>

## FSimpleLayerManager::GetLayerDesc

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 177 · function

```
bool FSimpleLayerManager::GetLayerDesc(uint32 LayerId,FLayerDesc & OutLayerDesc)
```

AST · строки 177–197

```
179 Вызывает check(IsInGameThread())
181 Если (LayerId == FLayerDesc::INVALID_LAYER_ID)
183   Возвращает false
186 Объявляет — int32 FoundLevel;
187 Объявляет — FLayerDesc* Found = FindLayerById(LayerId, FoundLevel);
188 Если (Found)
190   Записывает в OutLayerDesc значение *Found
191   Возвращает true
193 Иначе
195   Возвращает false
```

<a id="sym-796250"></a>

## FSimpleLayerManager::FindLayerDesc

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 199 · function

```
const FLayerDesc * FSimpleLayerManager::FindLayerDesc(uint32 LayerId) const
```

AST · строки 199–202

```
201 Возвращает StereoLayers().Find(LayerId)
```

<a id="sym-796251"></a>

## FSimpleLayerManager::MarkTextureForUpdate

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 204 · function

```
void FSimpleLayerManager::MarkTextureForUpdate(uint32 LayerId)
```

AST · строки 204–219

```
206 Вызывает check(IsInGameThread())
208 Если (LayerId == FLayerDesc::INVALID_LAYER_ID)
210   Завершает вызов без значения
213 Объявляет — int32 FoundLevel;
214 Объявляет — FLayerDesc* Found = FindLayerById(LayerId, FoundLevel);
215 Если (Found)
217   Вызывает UpdateLayer(*Found, LayerId, true)
```

<a id="sym-796252"></a>

## FSimpleLayerManager::PushLayerState

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 221 · function

```
void FSimpleLayerManager::PushLayerState(bool bPreserve=false)
```

AST · строки 221–246

```
223 Вызывает check(IsInGameThread())
225 Объявляет — const FLayerData CurrentState = LayerState();
227 Если (bPreserve)
230   Вызывает LayerStack.Emplace(CurrentState)
233 Иначе
236   Перебор — for (auto& Pair : StereoLayers())
239     Вызывает UpdateLayer(Pair.Value, Pair.Key, false)
243   Вызывает LayerStack.Emplace(CurrentState.NextLayerId, CurrentState.bShowBackground)
244   Записывает в bStereoLayersDirty значение true
```

<a id="sym-796253"></a>

## FSimpleLayerManager::PopLayerState

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 248 · function

```
void FSimpleLayerManager::PopLayerState()
```

AST · строки 248–279

```
250 Вызывает check(IsInGameThread())
253 Если (LayerStack.Num() <= 1)
255   Завершает вызов без значения
259 Перебор — for (auto& Pair : StereoLayers(0))
261   Если (!StereoLayers(1).Contains(Pair.Key))
263     Вызывает UpdateLayer(Pair.Value, Pair.Key, false)
268 Вызывает LayerStack.Pop()
271 Перебор — for (auto& Pair : StereoLayers(0))
273   Объявляет — FLayerDesc LayerDesc;
274   Записывает в LayerDesc значение Pair.Value
275   Вызывает UpdateLayer(Pair.Value, Pair.Key, LayerDesc.IsVisible())
278 Записывает в bStereoLayersDirty значение true
```

<a id="sym-796254"></a>

## FSimpleLayerManager::SupportsLayerState

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 281 · function

```
bool FSimpleLayerManager::SupportsLayerState()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-796255"></a>

## FSimpleLayerManager::HideBackgroundLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 283 · function

```
void FSimpleLayerManager::HideBackgroundLayer()
```

AST · строки 283–283

```
283 Записывает в LayerState().bShowBackground значение false
```

<a id="sym-796256"></a>

## FSimpleLayerManager::ShowBackgroundLayer

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 284 · function

```
void FSimpleLayerManager::ShowBackgroundLayer()
```

AST · строки 284–284

```
284 Записывает в LayerState().bShowBackground значение true
```

<a id="sym-796257"></a>

## FSimpleLayerManager::IsBackgroundLayerVisible

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 285 · function

```
bool FSimpleLayerManager::IsBackgroundLayerVisible() const
```

AST · строки 285–285

```
285 Возвращает LayerStack.Last().bShowBackground
```

<a id="sym-796258"></a>

## FSimpleLayerManager::AddReferencedObjects

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 288 · function

```
void FSimpleLayerManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 288–298

```
290 Перебор — for (FLayerData& Snapshot : LayerStack)
292   Перебор — for (auto& Pair : Snapshot.Layers)
294     Вызывает Collector.AddReferencedObject(Pair.Value.TextureObj)
295     Вызывает Collector.AddReferencedObject(Pair.Value.LeftTextureObj)
```

<a id="sym-796259"></a>

## FSimpleLayerManager::GetReferencerName

Plugins/Runtime/XRBase/Source/XRBase/Public/StereoLayerManager.h, строка 299 · function

```
FString FSimpleLayerManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSimpleLayerManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает TEXT("FSimpleLayerManager")
```

<a id="sym-796260"></a>

## UVRNotificationsComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 25 · prototype

```
UVRNotificationsComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FVRNotificationsDelegate)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FVRNotificationsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796261"></a>

## UVRNotificationsComponent::OnRegister

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 79 · prototype

```
UE_API void UVRNotificationsComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0796.md#sym-795964)

<a id="sym-796262"></a>

## UVRNotificationsComponent::OnUnregister

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 80 · prototype

```
UE_API void UVRNotificationsComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0796.md#sym-795965)

<a id="sym-796263"></a>

## UVRNotificationsComponent::HMDRecenteredDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 84 · function

```
void UVRNotificationsComponent::HMDRecenteredDelegate_Handler()
```

Передаёт управление HMDRecenteredDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает HMDRecenteredDelegate.Broadcast()
```

<a id="sym-796264"></a>

## UVRNotificationsComponent::HMDLostDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 85 · function

```
void UVRNotificationsComponent::HMDLostDelegate_Handler()
```

Передаёт управление HMDLostDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает HMDLostDelegate.Broadcast()
```

<a id="sym-796265"></a>

## UVRNotificationsComponent::HMDReconnectedDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 86 · function

```
void UVRNotificationsComponent::HMDReconnectedDelegate_Handler()
```

Передаёт управление HMDReconnectedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает HMDReconnectedDelegate.Broadcast()
```

<a id="sym-796266"></a>

## UVRNotificationsComponent::HMDConnectCanceledDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 87 · function

```
void UVRNotificationsComponent::HMDConnectCanceledDelegate_Handler()
```

Передаёт управление HMDConnectCanceledDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает HMDConnectCanceledDelegate.Broadcast()
```

<a id="sym-796267"></a>

## UVRNotificationsComponent::HMDPutOnHeadDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 88 · function

```
void UVRNotificationsComponent::HMDPutOnHeadDelegate_Handler()
```

Передаёт управление HMDPutOnHeadDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает HMDPutOnHeadDelegate.Broadcast()
```

<a id="sym-796268"></a>

## UVRNotificationsComponent::HMDRemovedFromHeadDelegate_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 89 · function

```
void UVRNotificationsComponent::HMDRemovedFromHeadDelegate_Handler()
```

Передаёт управление HMDRemovedFromHeadDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает HMDRemovedFromHeadDelegate.Broadcast()
```

<a id="sym-796269"></a>

## UVRNotificationsComponent::VRControllerRecentered_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 90 · function

```
void UVRNotificationsComponent::VRControllerRecentered_Handler()
```

Передаёт управление VRControllerRecenteredDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает VRControllerRecenteredDelegate.Broadcast()
```

<a id="sym-796270"></a>

## UVRNotificationsComponent::XRTrackingOriginChanged_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 91 · function

```
void UVRNotificationsComponent::XRTrackingOriginChanged_Handler(const IXRTrackingSystem * TrackingSys)
```

Передаёт управление XRTrackingOriginChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает XRTrackingOriginChangedDelegate.Broadcast()
```

<a id="sym-796271"></a>

## UVRNotificationsComponent::XRPlayAreaChanged_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 92 · function

```
void UVRNotificationsComponent::XRPlayAreaChanged_Handler()
```

Передаёт управление XRPlayAreaChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает XRPlayAreaChangedDelegate.Broadcast()
```

<a id="sym-796272"></a>

## UVRNotificationsComponent::XRInteractionProfileChanged_Handler

Plugins/Runtime/XRBase/Source/XRBase/Public/VRNotificationsComponent.h, строка 93 · function

```
void UVRNotificationsComponent::XRInteractionProfileChanged_Handler()
```

Передаёт управление XRInteractionProfileChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает XRInteractionProfileChangedDelegate.Broadcast()
```

<a id="sym-796273"></a>

## UXRAssetFunctionLibrary::AddDeviceVisualizationComponentBlocking

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 40 · prototype

```
UPrimitiveComponent * UXRAssetFunctionLibrary::AddDeviceVisualizationComponentBlocking(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795973)

Комментарий исходника

```
Spawns a render component for the specified XR device.

NOTE: The associated XR system backend has to provide a model for this to
      work - if one is not available for the specific device, then this
      will fail and return an invalid (null) object.

@param  Target				The intended owner for the component to attach to.
@param  XRDeviceId			Specifies the device you're wanting a model for.
@param  bManualAttachment	If set, will leave the component unattached (mirror's the same option on the generic AddComponent node). When unset the component will attach to the actor's root.
@param  RelativeTransform	Specifies the component initial transform (relative to its attach parent).

@return A new component representing the specified device (invalid/null if a model for the device doesn't exist).
```

<a id="sym-796274"></a>

## UXRAssetFunctionLibrary::AddNamedDeviceVisualizationComponentBlocking

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 58 · prototype

```
UPrimitiveComponent * UXRAssetFunctionLibrary::AddNamedDeviceVisualizationComponentBlocking(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795974)

Комментарий исходника

```
Spawns a render component for the specified XR device.

NOTE: The associated XR system backend has to provide a model for this to
      work - if one is not available for the specific device, then this
      will fail and return an invalid (null) object.

@param  Target				The intended owner for the component to attach to.
@param  SystemName			(optional) Targets a specific XR system (i.e. 'Oculus', 'OpenXR', etc.). If left as 'None', then the first system found that can render the device will be used.
@param  DeviceName			Source name of the specific device - expect the same names that the MotionControllerComponent's "MotionSource" field uses ('Left', 'Right', etc.).
@param  bManualAttachment	If set, will leave the component unattached (mirror's the same option on the generic AddComponent node). When unset the component will attach to the actor's root.
@param  RelativeTransform	Specifies the component initial transform (relative to its attach parent).

@return A new component representing the specified device (invalid/null if a model for the device doesn't exist).
```

<a id="sym-796275"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 64 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FDeviceModelLoadedDelegate,const UPrimitiveComponent *,LoadedComponent)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FDeviceModelLoadedDelegate,const UPrimitiveComponent *,LoadedComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-796276"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 74 · prototype

```
UAsyncTask_LoadXRDeviceVisComponent * UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceId,UPrimitiveComponent * & NewComponent)
```

[Разбор связанной реализации](symbols-0796.md#sym-795978)

<a id="sym-796277"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 77 · prototype

```
UAsyncTask_LoadXRDeviceVisComponent * UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransform,UPrimitiveComponent * & NewComponent)
```

[Разбор связанной реализации](symbols-0796.md#sym-795976)

<a id="sym-796278"></a>

## UAsyncTask_LoadXRDeviceVisComponent::Activate

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 87 · prototype

```
void UAsyncTask_LoadXRDeviceVisComponent::Activate()
```

[Разбор связанной реализации](symbols-0796.md#sym-795980)

Комментарий исходника

```
~ UBlueprintAsyncActionBase interface
```

<a id="sym-796279"></a>

## UAsyncTask_LoadXRDeviceVisComponent::OnLoadComplete

Plugins/Runtime/XRBase/Source/XRBase/Public/XRAssetFunctionLibrary.h, строка 90 · prototype

```
void UAsyncTask_LoadXRDeviceVisComponent::OnLoadComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-0796.md#sym-795981)

<a id="sym-796280"></a>

## FXRCopyTextureOptions::FXRCopyTextureOptions

Plugins/Runtime/XRBase/Source/XRBase/Public/XRCopyTexture.h, строка 51 · function

```
FXRCopyTextureOptions::FXRCopyTextureOptions(FStaticFeatureLevel InFeatureLevel)
```

AST · строки 51–54

```
52 Инициализирует — : FeatureLevel(InFeatureLevel) , ShaderPlatform(GetFeatureLevelShaderPlatform(InFeatureLevel))
54 Пустое тело функции.
```

<a id="sym-796281"></a>

## FXRCopyTextureOptions::FXRCopyTextureOptions

Plugins/Runtime/XRBase/Source/XRBase/Public/XRCopyTexture.h, строка 55 · function

```
FXRCopyTextureOptions::FXRCopyTextureOptions(FStaticFeatureLevel InFeatureLevel,FStaticShaderPlatform InShaderPlatform)
```

AST · строки 55–58

```
56 Инициализирует — : FeatureLevel(InFeatureLevel) , ShaderPlatform(InShaderPlatform)
58 Пустое тело функции.
```

<a id="sym-796282"></a>

## FXRCopyTextureOptions::SetDisplayMappingOptions

Plugins/Runtime/XRBase/Source/XRBase/Public/XRCopyTexture.h, строка 59 · prototype

```
void FXRCopyTextureOptions::SetDisplayMappingOptions(class IStereoRenderTargetManager * HDRManager)
```

[Разбор связанной реализации](symbols-0796.md#sym-796000)

<a id="sym-796283"></a>

## AddXRCopyTexturePass

Plugins/Runtime/XRBase/Source/XRBase/Public/XRCopyTexture.h, строка 62 · prototype

```
void AddXRCopyTexturePass(FRDGBuilder & GraphBuilder,FRDGEventName && Name,FRDGTextureRef SrcTexture,FIntRect SrcRect,FRDGTextureRef DstTexture,FIntRect DstRect,const FXRCopyTextureOptions & Options)
```

[Разбор связанной реализации](symbols-0797.md#sym-796002)

<a id="sym-796284"></a>

## UXRDeviceVisualizationComponent::SetIsVisualizationActive

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 27 · prototype

```
UE_API void UXRDeviceVisualizationComponent::SetIsVisualizationActive(bool bNewVisualizationState)
```

[Разбор связанной реализации](symbols-0797.md#sym-796011)

<a id="sym-796285"></a>

## UXRDeviceVisualizationComponent::SetDisplayModelSource

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 35 · prototype

```
UE_API void UXRDeviceVisualizationComponent::SetDisplayModelSource(const FName NewDisplayModelSource)
```

[Разбор связанной реализации](symbols-0797.md#sym-796013)

<a id="sym-796286"></a>

## UXRDeviceVisualizationComponent::SetCustomDisplayMesh

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 42 · prototype

```
UE_API void UXRDeviceVisualizationComponent::SetCustomDisplayMesh(UStaticMesh * NewDisplayMesh)
```

[Разбор связанной реализации](symbols-0797.md#sym-796014)

<a id="sym-796287"></a>

## UXRDeviceVisualizationComponent::OnDisplayModelLoaded

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 49 · prototype

```
UE_API void UXRDeviceVisualizationComponent::OnDisplayModelLoaded(UPrimitiveComponent * DisplayComponent)
```

[Разбор связанной реализации](symbols-0797.md#sym-796017)

Комментарий исходника

```
Callback for asynchronous display model loads (to set materials, etc.)
```

<a id="sym-796288"></a>

## UXRDeviceVisualizationComponent::CanDeviceBeDisplayed

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 55 · prototype

```
UE_API bool UXRDeviceVisualizationComponent::CanDeviceBeDisplayed()
```

[Разбор связанной реализации](symbols-0797.md#sym-796012)

Комментарий исходника

```
Whether this component can be displayed, depending on whether the parent MotionController has activated its rendering.
```

<a id="sym-796289"></a>

## UXRDeviceVisualizationComponent::RefreshMesh

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 70 · prototype

```
UE_API void UXRDeviceVisualizationComponent::RefreshMesh()
```

[Разбор связанной реализации](symbols-0797.md#sym-796015)

<a id="sym-796290"></a>

## UXRDeviceVisualizationComponent::FindParentMotionController

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 71 · prototype

```
UE_API UMotionControllerComponent * UXRDeviceVisualizationComponent::FindParentMotionController()
```

[Разбор связанной реализации](symbols-0797.md#sym-796010)

<a id="sym-796291"></a>

## UXRDeviceVisualizationComponent::SetMaterials

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 72 · prototype

```
UE_API void UXRDeviceVisualizationComponent::SetMaterials(int32 MatCount)
```

[Разбор связанной реализации](symbols-0797.md#sym-796016)

<a id="sym-796292"></a>

## UXRDeviceVisualizationComponent::OnRegister

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 73 · prototype

```
UE_API void UXRDeviceVisualizationComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796007)

<a id="sym-796293"></a>

## UXRDeviceVisualizationComponent::OnUnregister

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 74 · prototype

```
UE_API void UXRDeviceVisualizationComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796009)

<a id="sym-796294"></a>

## UXRDeviceVisualizationComponent::OnCloseVREditor

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 76 · prototype

```
UE_API void UXRDeviceVisualizationComponent::OnCloseVREditor()
```

[Разбор связанной реализации](symbols-0797.md#sym-796006)

<a id="sym-796295"></a>

## UXRDeviceVisualizationComponent::SetIsRenderingActive

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 82 · prototype

```
UE_API void UXRDeviceVisualizationComponent::SetIsRenderingActive(bool bRenderingIsActive)
```

[Разбор связанной реализации](symbols-0797.md#sym-796018)

<a id="sym-796296"></a>

## UXRDeviceVisualizationComponent::OnInteractionProfileChanged

Plugins/Runtime/XRBase/Source/XRBase/Public/XRDeviceVisualizationComponent.h, строка 85 · prototype

```
UE_API void UXRDeviceVisualizationComponent::OnInteractionProfileChanged()
```

[Разбор связанной реализации](symbols-0797.md#sym-796008)

<a id="sym-796297"></a>

## TXRLoadingScreenBase::TXRLoadingScreenBase

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 18 · function

```
TXRLoadingScreenBase::TXRLoadingScreenBase(class IXRTrackingSystem * InTrackingSystem)
```

AST · строки 18–26

```
19 Инициализирует — : TrackingSystem(InTrackingSystem) , HMDOrientation(FQuat::Identity) , bShowing(false) , SystemDisplayInterval(1 / 90.0f) , LastTimeInSeconds(FPlatformTime::Seconds())
25 Вызывает check(TrackingSystem)
```

<a id="sym-796298"></a>

## TXRLoadingScreenBase::ClearSplashes

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 29 · function

```
void TXRLoadingScreenBase::ClearSplashes()
```

AST · строки 29–39

```
31 Если (bShowing)
33   Перебор — for (SplashType& Splash : Splashes)
35     Вызывает DoDeleteSplash(Splash)
38 Вызывает Splashes.Reset()
```

<a id="sym-796299"></a>

## TXRLoadingScreenBase::AddSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 41 · function

```
void TXRLoadingScreenBase::AddSplash(const FSplashDesc & Splash)
```

AST · строки 41–45

```
43 Вызывает Splashes.Emplace(Splash)
44 Вызывает DoAddSplash(Splashes.Last())
```

<a id="sym-796300"></a>

## TXRLoadingScreenBase::ShowLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 47 · function

```
void TXRLoadingScreenBase::ShowLoadingScreen()
```

AST · строки 47–74

```
50 Объявляет — FQuat TMPOrientation = FQuat::Identity;
51 Объявляет — FVector TMPPosition;
52 Вызывает TrackingSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, TMPOrientation, TMPPosition)
55 Объявляет — FRotator TMPRotation(TMPOrientation);
56 Записывает в TMPRotation.Pitch значение 0
57 Записывает в TMPRotation.Roll значение 0
59 Записывает в HMDOrientation значение FQuat(TMPRotation)
60 Вызывает HMDOrientation.Normalize()
63 Перебор — for (SplashType& Splash : Splashes)
65   Вызывает DoShowSplash(Splash)
68 Если (!bShowing)
70   Записывает в bShowing значение true
71   Вызывает SetTickableTickType(ETickableTickType::Always)
72   Записывает в LastTimeInSeconds значение FPlatformTime::Seconds()
```

<a id="sym-796301"></a>

## TXRLoadingScreenBase::HideLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 76 · function

```
void TXRLoadingScreenBase::HideLoadingScreen()
```

AST · строки 76–91

```
78 Если (!bShowing)
80   Завершает вызов без значения
83 Перебор — for (SplashType& Splash : Splashes)
85   Вызывает DoHideSplash(Splash)
88 Вызывает SetTickableTickType(ETickableTickType::Never)
90 Записывает в bShowing значение false
```

<a id="sym-796302"></a>

## TXRLoadingScreenBase::IsShown

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 93 · function

```
bool TXRLoadingScreenBase::IsShown() const
```

AST · строки 93–93

```
93 Возвращает bShowing
```

<a id="sym-796303"></a>

## TXRLoadingScreenBase::IsPlayingLoadingMovie

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 94 · prototype

```
bool TXRLoadingScreenBase::IsPlayingLoadingMovie() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796304"></a>

## TXRLoadingScreenBase::Tick

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 100 · function

```
void TXRLoadingScreenBase::Tick(float DeltaTime)
```

AST · строки 100–113

```
102 Объявляет — const double TimeInSeconds = FPlatformTime::Seconds();
103 Объявляет — const double DeltaTimeInSeconds = TimeInSeconds - LastTimeInSeconds;
105 Если (DeltaTimeInSeconds > 2.f * SystemDisplayInterval)
107   Перебор — for (SplashType& Splash : Splashes)
109     Вызывает ApplyDeltaRotation(Splash)
111   Записывает в LastTimeInSeconds значение TimeInSeconds
```

<a id="sym-796305"></a>

## TXRLoadingScreenBase::GetStatId

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 115 · function

```
TStatId TXRLoadingScreenBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDefaultXRLoadingScreen, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDefaultXRLoadingScreen, STATGROUP_Tickables)
```

<a id="sym-796306"></a>

## TXRLoadingScreenBase::GetTickableTickType

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 116 · function

```
ETickableTickType TXRLoadingScreenBase::GetTickableTickType() const
```

Выбирает возвращаемое выражение по условию bShowing. При истинном условии вычисляется ETickableTickType::Always, при ложном — ETickableTickType::Never.

AST · строки 116–116

```
116 Возвращает bShowing ? ETickableTickType::Always : ETickableTickType::Never
```

<a id="sym-796307"></a>

## TXRLoadingScreenBase::IsTickableWhenPaused

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 117 · function

```
bool TXRLoadingScreenBase::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-796308"></a>

## TXRLoadingScreenBase::IsTickableInEditor

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 118 · function

```
bool TXRLoadingScreenBase::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-796309"></a>

## TXRLoadingScreenBase::DoShowSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 120 · prototype

```
void TXRLoadingScreenBase::DoShowSplash(SplashType & Splash)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796310"></a>

## TXRLoadingScreenBase::DoHideSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 121 · prototype

```
void TXRLoadingScreenBase::DoHideSplash(SplashType & Splash)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796311"></a>

## TXRLoadingScreenBase::DoDeleteSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 122 · prototype

```
void TXRLoadingScreenBase::DoDeleteSplash(SplashType & Splash)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796312"></a>

## TXRLoadingScreenBase::DoAddSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 123 · prototype

```
void TXRLoadingScreenBase::DoAddSplash(SplashType & Splash)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796313"></a>

## TXRLoadingScreenBase::ApplyDeltaRotation

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenBase.h, строка 124 · prototype

```
void TXRLoadingScreenBase::ApplyDeltaRotation(const SplashType & Splash)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796314"></a>

## UXRLoadingScreenFunctionLibrary::SetLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenFunctionLibrary.h, строка 34 · prototype

```
UE_API void UXRLoadingScreenFunctionLibrary::SetLoadingScreen(class UTexture * Texture,FVector2D Scale=FVector2D (1.0f,1.0f),FVector Offset=FVector::ZeroVector,bool bShowLoadingMovie=false,bool bShowOnSet=false)
```

[Разбор связанной реализации](symbols-0797.md#sym-796021)

Комментарий исходника

```
Sets the loading screen texture for VR displays.

@param Texture			(in) A texture asset to be used for the loading screen.
@param Scale				(in) Scale of the loading screen texture quad.
@param Offset			(in) Offset of the loading screen texture quad relative to the tracking space origin, in meters.
@param bShowLoadingMovie	(in) If true, support animated texture assets, such as media textures.
@param bShowOnSet		(in) If true, immediately show the loading screen after it's set.
```

<a id="sym-796315"></a>

## UXRLoadingScreenFunctionLibrary::ClearLoadingScreenSplashes

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenFunctionLibrary.h, строка 37 · prototype

```
UE_API void UXRLoadingScreenFunctionLibrary::ClearLoadingScreenSplashes()
```

[Разбор связанной реализации](symbols-0797.md#sym-796022)

<a id="sym-796316"></a>

## UXRLoadingScreenFunctionLibrary::AddLoadingScreenSplash

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenFunctionLibrary.h, строка 50 · prototype

```
UE_API void UXRLoadingScreenFunctionLibrary::AddLoadingScreenSplash(class UTexture * Texture,FVector Translation,FRotator Rotation,FVector2D Size=FVector2D (1.0f,1.0f),FRotator DeltaRotation=FRotator::ZeroRotator,bool bClearBeforeAdd=false)
```

[Разбор связанной реализации](symbols-0797.md#sym-796023)

Комментарий исходника

```
Adds a splash element to the loading screen.

@param Texture			(in) A texture asset to be used for the splash.
@param Translation       (in) Initial translation of the center of the splash.
@param Rotation			(in) Initial rotation of the splash screen, with the origin at the center of the splash.
@param Size      		(in) Size, of the quad with the splash screen.
@param DeltaRotation		(in) Incremental rotation, that is added each 2nd frame to the quad transform. The quad is rotated around the center of the quad.
@param bClearBeforeAdd	(in) If true, clears splashes before adding a new one.
```

<a id="sym-796317"></a>

## UXRLoadingScreenFunctionLibrary::ShowLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenFunctionLibrary.h, строка 56 · prototype

```
UE_API void UXRLoadingScreenFunctionLibrary::ShowLoadingScreen()
```

[Разбор связанной реализации](symbols-0797.md#sym-796024)

Комментарий исходника

```
Show the loading screen and override the VR display
```

<a id="sym-796318"></a>

## UXRLoadingScreenFunctionLibrary::HideLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRLoadingScreenFunctionLibrary.h, строка 62 · prototype

```
UE_API void UXRLoadingScreenFunctionLibrary::HideLoadingScreen()
```

[Разбор связанной реализации](symbols-0797.md#sym-796025)

Комментарий исходника

```
Hide the splash screen and return to normal display.
```

<a id="sym-796319"></a>

## FXRMotionControllerBase::~FXRMotionControllerBase

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 22 · prototype

```
FXRMotionControllerBase::~FXRMotionControllerBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796320"></a>

## FXRMotionControllerBase::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 29 · prototype

```
bool FXRMotionControllerBase::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796321"></a>

## FXRMotionControllerBase::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 30 · prototype

```
UE_API bool FXRMotionControllerBase::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796026)

<a id="sym-796322"></a>

## FXRMotionControllerBase::GetControllerOrientationAndPositionForTime

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 31 · prototype

```
UE_API bool FXRMotionControllerBase::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796027)

<a id="sym-796323"></a>

## FXRMotionControllerBase::GetControllerTrackingStatus

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 32 · prototype

```
ETrackingStatus FXRMotionControllerBase::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796324"></a>

## FXRMotionControllerBase::EnumerateSources

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 33 · prototype

```
UE_API void FXRMotionControllerBase::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796028)

<a id="sym-796325"></a>

## FXRMotionControllerBase::GetCustomParameterValue

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 34 · function

```
float FXRMotionControllerBase::GetCustomParameterValue(const FName MotionSource,FName ParameterName,bool & bValueFound) const
```

AST · строки 34–34

```
34 Записывает в bValueFound значение false
34 Возвращает 0.f
```

<a id="sym-796326"></a>

## FXRMotionControllerBase::GetHandJointPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 35 · function

```
bool FXRMotionControllerBase::GetHandJointPosition(const FName MotionSource,int jointIndex,FVector & OutPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-796327"></a>

## FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 47 · prototype

```
UE_API bool FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796029)

Комментарий исходника

```
These are overridden to call into the backward compatibility functions below.  They are final and private because a legacy vr plugin would not use or implement these functions.
```

<a id="sym-796328"></a>

## FXRMotionControllerBaseLegacy::GetControllerTrackingStatus

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 48 · prototype

```
UE_API ETrackingStatus FXRMotionControllerBaseLegacy::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796030)

<a id="sym-796329"></a>

## FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 53 · prototype

```
bool FXRMotionControllerBaseLegacy::GetControllerOrientationAndPosition(const int32 ControllerIndex,const EControllerHand DeviceHand,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796330"></a>

## FXRMotionControllerBaseLegacy::GetControllerTrackingStatus

Plugins/Runtime/XRBase/Source/XRBase/Public/XRMotionControllerBase.h, строка 55 · prototype

```
ETrackingStatus FXRMotionControllerBaseLegacy::GetControllerTrackingStatus(const int32 ControllerIndex,const EControllerHand DeviceHand) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-796331"></a>

## FXRRenderBridge::FXRRenderBridge

Plugins/Runtime/XRBase/Source/XRBase/Public/XRRenderBridge.h, строка 13 · function

```
FXRRenderBridge::FXRRenderBridge()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-796332"></a>

## FXRRenderBridge::OnBackBufferResize

Plugins/Runtime/XRBase/Source/XRBase/Public/XRRenderBridge.h, строка 17 · function

```
void FXRRenderBridge::OnBackBufferResize()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-796333"></a>

## FXRRenderBridge::NeedsNativePresent

Plugins/Runtime/XRBase/Source/XRBase/Public/XRRenderBridge.h, строка 19 · function

```
bool FXRRenderBridge::NeedsNativePresent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-796334"></a>

## FXRRenderTargetManager::CalculateRenderTargetSize

Plugins/Runtime/XRBase/Source/XRBase/Public/XRRenderTargetManager.h, строка 20 · prototype

```
UE_API void FXRRenderTargetManager::CalculateRenderTargetSize(const class FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

[Разбор связанной реализации](symbols-0797.md#sym-796031)

Комментарий исходника

```
Calculates dimensions of the render target texture for direct rendering of distortion.
This implementation calculates the size based on the current value of xr.SecondaryScreenPercentage.HMDRenderTarget.
```

<a id="sym-796335"></a>

## FXRRenderTargetManager::NeedReAllocateViewportRenderTarget

Plugins/Runtime/XRBase/Source/XRBase/Public/XRRenderTargetManager.h, строка 25 · prototype

```
UE_API bool FXRRenderTargetManager::NeedReAllocateViewportRenderTarget(const class FViewport & Viewport)
```

[Разбор связанной реализации](symbols-0797.md#sym-796032)

Комментарий исходника

```
Returns true, if render target texture must be re-calculated.
```

<a id="sym-796336"></a>

## FXRCubemapPS::ShouldCompilePermutation

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 12 · function

```
bool FXRCubemapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-796337"></a>

## FXRCubemapPS::FXRCubemapPS

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 14 · function

```
FXRCubemapPS::FXRCubemapPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 14–20

```
14 Инициализирует — : FGlobalShader(Initializer)
17 Вызывает InTexture.Bind(Initializer.ParameterMap, TEXT("InTextureCube"), SPF_Mandatory)
18 Вызывает InTextureSampler.Bind(Initializer.ParameterMap, TEXT("InTextureSampler"))
19 Вызывает InFaceToSampleParameter.Bind(Initializer.ParameterMap, TEXT("FaceToSample"))
```

<a id="sym-796338"></a>

## FXRCubemapPS::FXRCubemapPS

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 21 · function

```
FXRCubemapPS::FXRCubemapPS()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-796339"></a>

## FXRCubemapPS::SetParameters

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 23 · function

```
void FXRCubemapPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * Texture,const FMatrix44f & FaceToSampleMatrix)
```

AST · строки 23–27

```
25 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, Texture)
26 Вызывает SetShaderValue(BatchedParameters, InFaceToSampleParameter, FaceToSampleMatrix)
```

<a id="sym-796340"></a>

## FXRCubemapPS::SetParameters

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 29 · function

```
void FXRCubemapPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI,const FMatrix44f & FaceToSampleMatrix)
```

AST · строки 29–33

```
31 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, SamplerStateRHI, TextureRHI)
32 Вызывает SetShaderValue(BatchedParameters, InFaceToSampleParameter, FaceToSampleMatrix)
```

<a id="sym-796341"></a>

## FXRCubemapPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 36 · prototype

```
FXRCubemapPS::LAYOUT_FIELD(FShaderResourceParameter,InTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-796342"></a>

## FXRCubemapPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 37 · prototype

```
FXRCubemapPS::LAYOUT_FIELD(FShaderResourceParameter,InTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-796343"></a>

## FXRCubemapPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Public/XRShaders.h, строка 38 · prototype

```
FXRCubemapPS::LAYOUT_FIELD(FShaderParameter,InFaceToSampleParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-796344"></a>

## FXRSwapChain::FXRSwapChain

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 25 · prototype

```
UE_API FXRSwapChain::FXRSwapChain(TArray<FTextureRHIRef> && InRHITextureSwapChain,const FTextureRHIRef & AliasedTexture)
```

[Разбор связанной реализации](symbols-0797.md#sym-796035)

<a id="sym-796345"></a>

## FXRSwapChain::~FXRSwapChain

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 26 · prototype

```
FXRSwapChain::~FXRSwapChain()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796346"></a>

## FXRSwapChain::GetTextureRef

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 28 · function

```
const FTextureRHIRef & FXRSwapChain::GetTextureRef() const
```

Границы Ctags · строки 28–28

```
28 Возвращает RHITexture
```

<a id="sym-796347"></a>

## FXRSwapChain::GetTexture

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 29 · function

```
FRHITexture * FXRSwapChain::GetTexture() const
```

Возвращает результат RHITexture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает RHITexture.GetReference()
```

<a id="sym-796348"></a>

## FXRSwapChain::GetTexture2D

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 30 · function

```
FRHITexture * FXRSwapChain::GetTexture2D() const
```

Возвращает результат RHITexture->GetTexture2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает RHITexture->GetTexture2D()
```

<a id="sym-796349"></a>

## FXRSwapChain::GetTexture2DArray

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 31 · function

```
FRHITexture * FXRSwapChain::GetTexture2DArray() const
```

Возвращает результат RHITexture->GetTexture2DArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает RHITexture->GetTexture2DArray()
```

<a id="sym-796350"></a>

## FXRSwapChain::GetTextureCube

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 32 · function

```
FRHITexture * FXRSwapChain::GetTextureCube() const
```

Возвращает результат RHITexture->GetTextureCube без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает RHITexture->GetTextureCube()
```

<a id="sym-796351"></a>

## FXRSwapChain::GetSwapChainLength

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 33 · function

```
uint32 FXRSwapChain::GetSwapChainLength() const
```

AST · строки 33–33

```
33 Возвращает (uint32)RHITextureSwapChain.Num()
```

<a id="sym-796352"></a>

## FXRSwapChain::GetSwapChain

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 34 · function

```
TArray<FTextureRHIRef> FXRSwapChain::GetSwapChain() const
```

AST · строки 34–34

```
34 Возвращает RHITextureSwapChain
```

<a id="sym-796353"></a>

## FXRSwapChain::GetSwapChainIndex_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 36 · function

```
uint32 FXRSwapChain::GetSwapChainIndex_RHIThread()
```

AST · строки 36–36

```
36 Возвращает SwapChainIndex_RHIThread
```

<a id="sym-796354"></a>

## FXRSwapChain::IncrementSwapChainIndex_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 38 · prototype

```
UE_API void FXRSwapChain::IncrementSwapChainIndex_RHIThread()
```

[Разбор связанной реализации](symbols-0797.md#sym-796036)

<a id="sym-796355"></a>

## FXRSwapChain::WaitCurrentImage_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 40 · function

```
void FXRSwapChain::WaitCurrentImage_RHIThread(int64 TimeoutNanoseconds=0)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-796356"></a>

## FXRSwapChain::ReleaseCurrentImage_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 41 · function

```
void FXRSwapChain::ReleaseCurrentImage_RHIThread(IRHICommandContext * RHICmdContext)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-796357"></a>

## FXRSwapChain::SetDebugLabel

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 43 · function

```
void FXRSwapChain::SetDebugLabel(FStringView NewLabel)
```

Выполняет присваивание DebugLabel из NewLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в DebugLabel значение NewLabel
```

<a id="sym-796358"></a>

## FXRSwapChain::ReleaseResources_RHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 46 · prototype

```
UE_API void FXRSwapChain::ReleaseResources_RHIThread()
```

[Разбор связанной реализации](symbols-0797.md#sym-796037)

<a id="sym-796359"></a>

## CreateXRSwapChain

Plugins/Runtime/XRBase/Source/XRBase/Public/XRSwapChain.h, строка 58 · function

```
FXRSwapChainPtr CreateXRSwapChain(TArray<FTextureRHIRef> && InRHITextureSwapChain,const FTextureRHIRef & InRHIAliasedTexture,Types...InExtraParameters)
```

AST · строки 58–62

```
60 Вызывает check(InRHITextureSwapChain.Num() >= 1)
61 Возвращает MakeShareable(new T(MoveTemp(InRHITextureSwapChain), InRHIAliasedTexture, InExtraParameters...))
```

<a id="sym-796360"></a>

## ExecuteOnRenderThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 23 · prototype

```
void ExecuteOnRenderThread_DoNotWait(const TFunction<void ()> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796038)

Комментарий исходника

```
Utility function for easily submitting TFunction to be run on the render thread. Must be invoked from the game thread.
If rendering does not use a separate thread, the TFunction will be executed immediately, otherwise it will be added to the render thread task queue.
@param Function - the Function to be invoked on the render thread.
@return true if the function was queued, false if rendering does not use a separate thread, in which case, the function has already been executed.
```

<a id="sym-796361"></a>

## ExecuteOnRenderThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 32 · prototype

```
void ExecuteOnRenderThread_DoNotWait(const TFunction<void (FRHICommandListImmediate &)> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796040)

Комментарий исходника

```
Utility function for easily submitting TFunction to be run on the render thread. Must be invoked from the game thread.
If rendering does not use a separate thread, the TFunction will be executed immediately, otherwise it will be added to the render thread task queue.
@param Function - the Function to be invoked on the render thread. When executed, it will get the current FRHICommandList instance passed in as its sole argument.
@return true if the function was queued, false if rendering does not use a separate thread, in which case, the function has already been executed.
```

<a id="sym-796362"></a>

## ExecuteOnRenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 42 · prototype

```
void ExecuteOnRenderThread(const TFunctionRef<void ()> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796042)

Комментарий исходника

```
Utility function for easily running a TFunctionRef on the render thread. Must be invoked from the game thread.
If rendering does not use a separate thread, the TFunction will be executed immediately, otherwise it will be added to the render thread task queue.
This method will flush rendering commands meaning that the function will be executed before ExecuteOnRenderThread returns.
@param Function - the Function to be invoked on the render thread.
@return true if the function was queued, false if rendering does not use a separate thread, in which case, the function has already been executed.
```

<a id="sym-796363"></a>

## ExecuteOnRenderThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 52 · prototype

```
void ExecuteOnRenderThread(const TFunctionRef<void (FRHICommandListImmediate &)> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796044)

Комментарий исходника

```
Utility function for easily running a TFunctionRef on the render thread. Must be invoked from the game thread.
If rendering does not use a separate thread, the TFunction will be executed immediately, otherwise it will be added to the render thread task queue.
This method will flush rendering commands meaning that the function will be executed before ExecuteOnRenderThread returns.
@param Function - the Function to be invoked on the render thread. When executed, it will get the current FRHICommandList instance passed in as its sole argument.
@return true if the function was queued, false if rendering does not use a separate thread, in which case, the function has already been executed.
```

<a id="sym-796364"></a>

## ExecuteOnRHIThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 61 · prototype

```
bool ExecuteOnRHIThread_DoNotWait(const TFunction<void ()> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796053)

Комментарий исходника

```
Utility function for easily submitting TFunction to be run on the RHI thread. Must be invoked from the render thread.
If RHI does not run on a separate thread, the TFunction will be executed immediately, otherwise it will be added to the RHI thread command list.
@param Function - the Function to be invoked on the RHI thread.
@return true if the function was queued, false if RHI does not use a separate thread, or if it's bypassed, in which case, the function has already been executed.
```

<a id="sym-796365"></a>

## ExecuteOnRHIThread_DoNotWait

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 70 · prototype

```
bool ExecuteOnRHIThread_DoNotWait(const TFunction<void (FRHICommandListImmediate &)> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796054)

Комментарий исходника

```
Utility function for easily submitting TFunction to be run on the RHI thread. Must be invoked from the render thread.
If RHI does not run on a separate thread, the TFunction will be executed immediately, otherwise it will be added to the RHI thread command list.
@param Function - the Function to be invoked on the RHI thread. When executed, it will get the current FRHICommandList instance passed in as its sole argument.
@return true if the function was queued, false if RHI does not use a separate thread, or if it's bypassed, in which case, the function has already been executed.
```

<a id="sym-796366"></a>

## ExecuteOnRHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 81 · prototype

```
void ExecuteOnRHIThread(const TFunctionRef<void ()> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796055)

<a id="sym-796367"></a>

## ExecuteOnRHIThread

Plugins/Runtime/XRBase/Source/XRBase/Public/XRThreadUtils.h, строка 92 · prototype

```
void ExecuteOnRHIThread(const TFunctionRef<void (FRHICommandListImmediate &)> & Function)
```

[Разбор связанной реализации](symbols-0797.md#sym-796056)

<a id="sym-796368"></a>

## FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 14 · prototype

```
FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FXRTrackingOriginChanged,const IXRTrackingSystem *)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FXRTrackingOriginChanged,const IXRTrackingSystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-796369"></a>

## FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 17 · prototype

```
FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE(FXRPlayAreaChanged)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FXRPlayAreaChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796370"></a>

## FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 20 · prototype

```
FXRTrackingSystemDelegates::DECLARE_MULTICAST_DELEGATE(FXRInteractionProfileChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FXRInteractionProfileChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796371"></a>

## FXRTrackingSystemBase::FXRTrackingSystemBase

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 31 · prototype

```
UE_API FXRTrackingSystemBase::FXRTrackingSystemBase(IARSystemSupport * InARImplementation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796057)

<a id="sym-796372"></a>

## FXRTrackingSystemBase::~FXRTrackingSystemBase

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 32 · prototype

```
UE_API FXRTrackingSystemBase::~FXRTrackingSystemBase()
```

[Разбор связанной реализации](symbols-0797.md#sym-796058)

<a id="sym-796373"></a>

## FXRTrackingSystemBase::DoesSupportPositionalTracking

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 38 · function

```
bool FXRTrackingSystemBase::DoesSupportPositionalTracking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-796374"></a>

## FXRTrackingSystemBase::HasValidTrackingPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 44 · function

```
bool FXRTrackingSystemBase::HasValidTrackingPosition()
```

Возвращает результат DoesSupportPositionalTracking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает DoesSupportPositionalTracking()
```

<a id="sym-796375"></a>

## FXRTrackingSystemBase::CountTrackedDevices

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 54 · prototype

```
UE_API uint32 FXRTrackingSystemBase::CountTrackedDevices(EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0797.md#sym-796059)

Комментарий исходника

```
Get the count of tracked devices.

@param Type Optionally limit the count to a certain type
@return the count of matching tracked devices.

The default implementation calls EnumerateTrackedDevices and returns the number of elements added to the array.
```

<a id="sym-796376"></a>

## FXRTrackingSystemBase::IsTracking

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 63 · prototype

```
UE_API bool FXRTrackingSystemBase::IsTracking(int32 DeviceId)
```

[Разбор связанной реализации](symbols-0797.md#sym-796060)

Комментарий исходника

```
Check current tracking status of a device.
@param DeviceId the device to request status for.
@return true if the system currently has valid tracking info for the given device ID.

The default implementation returns the result of calling GetCurrentPose(DeviceId, ...), ignoring the returned pose.
```

<a id="sym-796377"></a>

## FXRTrackingSystemBase::GetTrackingSensorProperties

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 75 · function

```
bool FXRTrackingSystemBase::GetTrackingSensorProperties(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition,FXRSensorProperties & OutSensorProperties)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-796378"></a>

## FXRTrackingSystemBase::GetTrackedDeviceType

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 85 · function

```
EXRTrackedDeviceType FXRTrackingSystemBase::GetTrackedDeviceType(int32 DeviceId) const
```

AST · строки 85–88

```
87 Возвращает EXRTrackedDeviceType::Invalid
```

<a id="sym-796379"></a>

## FXRTrackingSystemBase::GetTrackedDevicePropertySerialNumber

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 95 · function

```
FString FXRTrackingSystemBase::GetTrackedDevicePropertySerialNumber(int32 DeviceId)
```

AST · строки 95–98

```
97 Возвращает FString(TEXT("NoSerial"))
```

<a id="sym-796380"></a>

## FXRTrackingSystemBase::GetXRCamera

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 107 · prototype

```
UE_API TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetXRCamera(int32 DeviceId=HMDDeviceId)
```

[Разбор связанной реализации](symbols-0797.md#sym-796061)

Комментарий исходника

```
Get the IXCamera instance for the given device.
@param DeviceId the device the camera should track.
@return a shared pointer to an IXRCamera.

The default implementation only supports a single IXRCamera for the HMD Device, returning a FDefaultXRCamera instance.
```

<a id="sym-796381"></a>

## FXRTrackingSystemBase::GetVersionString

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 112 · function

```
FString FXRTrackingSystemBase::GetVersionString() const
```

AST · строки 112–112

```
112 Возвращает FString(TEXT("GenericHMD"))
```

<a id="sym-796382"></a>

## FXRTrackingSystemBase::GetRelativeEyePose

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 114 · prototype

```
UE_API bool FXRTrackingSystemBase::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0797.md#sym-796062)

<a id="sym-796383"></a>

## FXRTrackingSystemBase::SetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 121 · function

```
void FXRTrackingSystemBase::SetTrackingOrigin(EHMDTrackingOrigin::Type NewOrigin)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-796384"></a>

## FXRTrackingSystemBase::GetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 128 · function

```
EHMDTrackingOrigin::Type FXRTrackingSystemBase::GetTrackingOrigin() const
```

AST · строки 128–131

```
130 Возвращает EHMDTrackingOrigin::Local
```

<a id="sym-796385"></a>

## FXRTrackingSystemBase::GetTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 136 · prototype

```
UE_API FTransform FXRTrackingSystemBase::GetTrackingToWorldTransform() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796063)

Комментарий исходника

```
Returns the system's latest known tracking-to-world transform.
```

<a id="sym-796386"></a>

## FXRTrackingSystemBase::GetFloorToEyeTrackingTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 142 · function

```
bool FXRTrackingSystemBase::GetFloorToEyeTrackingTransform(FTransform & OutFloorToEye) const
```

AST · строки 142–142

```
142 Записывает в OutFloorToEye значение FTransform::Identity
142 Возвращает false
```

<a id="sym-796387"></a>

## FXRTrackingSystemBase::UpdateTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 147 · prototype

```
UE_API void FXRTrackingSystemBase::UpdateTrackingToWorldTransform(const FTransform & TrackingToWorldOverride)
```

[Разбор связанной реализации](symbols-0797.md#sym-796064)

Комментарий исходника

```
Refreshes the system's known tracking-to-world transform.
```

<a id="sym-796388"></a>

## FXRTrackingSystemBase::CalibrateExternalTrackingSource

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 158 · prototype

```
UE_API void FXRTrackingSystemBase::CalibrateExternalTrackingSource(const FTransform & ExternalTrackingTransform)
```

[Разбор связанной реализации](symbols-0797.md#sym-796065)

Комментарий исходника

```
Called to calibrate the offset transform between an external tracking source and the internal tracking source
(e.g. mocap tracker to and HMD tracker).  This should be called once per session, or when the physical relationship
between the external tracker and internal tracker changes (e.g. it was bumped or reattached).  After calibration,
calling UpdateExternalTrackingPosition will try to correct the internal tracker to the calibrated offset to prevent
drift between the two systems

@param ExternalTrackingTransform		The transform in world-coordinates, of the reference marker of the external tracking system
```

<a id="sym-796389"></a>

## FXRTrackingSystemBase::UpdateExternalTrackingPosition

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 168 · prototype

```
UE_API void FXRTrackingSystemBase::UpdateExternalTrackingPosition(const FTransform & ExternalTrackingTransform)
```

[Разбор связанной реализации](symbols-0797.md#sym-796066)

Комментарий исходника

```
Called after calibration to attempt to pull the internal tracker (e.g. HMD tracking) in line with the external tracker
(e.g. mocap tracker).  This will set the internal tracker's base offset and rotation to match and realign the two systems.
This can be called every tick, or whenever realignment is desired.  Note that this may cause choppy movement if the two
systems diverge relative to each other, or a big jump if called infrequently when there has been significant drift

@param ExternalTrackingTransform		The transform in world-coordinates, of the reference marker of the external tracking system
```

<a id="sym-796390"></a>

## FXRTrackingSystemBase::GetLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 169 · prototype

```
UE_API class IXRLoadingScreen * FXRTrackingSystemBase::GetLoadingScreen()
```

[Разбор связанной реализации](symbols-0797.md#sym-796070)

<a id="sym-796391"></a>

## FXRTrackingSystemBase::GetMotionControllerState

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 171 · prototype

```
UE_API void FXRTrackingSystemBase::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType XRControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

[Разбор связанной реализации](symbols-0797.md#sym-796067)

<a id="sym-796392"></a>

## FXRTrackingSystemBase::GetHandTrackingState

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 172 · prototype

```
UE_API void FXRTrackingSystemBase::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

[Разбор связанной реализации](symbols-0797.md#sym-796068)

<a id="sym-796393"></a>

## FXRTrackingSystemBase::GetCurrentInteractionProfile

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 173 · prototype

```
UE_API bool FXRTrackingSystemBase::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

[Разбор связанной реализации](symbols-0797.md#sym-796069)

<a id="sym-796394"></a>

## FXRTrackingSystemBase::GetARCompositionComponent

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 175 · prototype

```
UE_API TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetARCompositionComponent()
```

[Разбор связанной реализации](symbols-0797.md#sym-796072)

<a id="sym-796395"></a>

## FXRTrackingSystemBase::GetARCompositionComponent

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 176 · prototype

```
UE_API const TSharedPtr<const FARSupportInterface,ESPMode::ThreadSafe> FXRTrackingSystemBase::GetARCompositionComponent() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796073)

<a id="sym-796396"></a>

## FXRTrackingSystemBase::CreateLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 182 · prototype

```
UE_API class IXRLoadingScreen * FXRTrackingSystemBase::CreateLoadingScreen()
```

[Разбор связанной реализации](symbols-0797.md#sym-796071)

Комментарий исходника

```
Override this method if you need to customize the IXRLoadingScreen implementation.
 It will be called from GetLoadingScreen() if LoadingScreen is not valid
```

<a id="sym-796397"></a>

## FXRTrackingSystemBase::OnTrackingOriginChanged

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 187 · function

```
void FXRTrackingSystemBase::OnTrackingOriginChanged()
```

Передаёт управление FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.Broadcast(this)
```

<a id="sym-796398"></a>

## FXRTrackingSystemBase::OnPlayAreaChanged

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 192 · function

```
void FXRTrackingSystemBase::OnPlayAreaChanged()
```

Передаёт управление FXRTrackingSystemDelegates::OnXRPlayAreaChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает FXRTrackingSystemDelegates::OnXRPlayAreaChanged.Broadcast()
```

<a id="sym-796399"></a>

## FXRTrackingSystemBase::OnInteractionProfileChanged

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 200 · function

```
void FXRTrackingSystemBase::OnInteractionProfileChanged()
```

Передаёт управление FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.Broadcast()
```

<a id="sym-796400"></a>

## FXRTrackingSystemBase::RefreshTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 212 · prototype

```
UE_API FTransform FXRTrackingSystemBase::RefreshTrackingToWorldTransform(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0797.md#sym-796074)

Комментарий исходника

```
Computes the project's tracking-to-world transform based off how the user 
has set up their camera system (assumes the camera is parented to the XR 
origin, and in turn uses that transform).

Intended to be called from OnStartGameFrame()
```

<a id="sym-796401"></a>

## FXRTrackingSystemBase::ComputeTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Public/XRTrackingSystemBase.h, строка 213 · prototype

```
UE_API FTransform FXRTrackingSystemBase::ComputeTrackingToWorldTransform(FWorldContext & WorldContext) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796075)

<a id="sym-796402"></a>

## FXRBaseEditorModule::FXRBaseEditorModule

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRBaseEditorModule.cpp, строка 16 · function

```
FXRBaseEditorModule::FXRBaseEditorModule()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-796403"></a>

## FXRBaseEditorModule::~FXRBaseEditorModule

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRBaseEditorModule.cpp, строка 20 · function

```
FXRBaseEditorModule::~FXRBaseEditorModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-796404"></a>

## FXRBaseEditorModule::StartupModule

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRBaseEditorModule.cpp, строка 28 · function

```
void FXRBaseEditorModule::StartupModule()
```

AST · строки 28–33

```
31 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Вызывает PropertyModule.RegisterCustomClassLayout("XRDeviceVisualizationComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FXRDeviceVisualizationDetails::MakeInstance))
```

<a id="sym-796405"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRBaseEditorModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FXRBaseEditorModule,XRBaseEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-796406"></a>

## FXRDeviceVisualizationDetails::MakeInstance

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FXRDeviceVisualizationDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FXRDeviceVisualizationDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FXRDeviceVisualizationDetails)
```

<a id="sym-796407"></a>

## FXRDeviceVisualizationDetails::CustomizeDetails

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 29 · function

```
void FXRDeviceVisualizationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 29–60

```
31 Вызывает DetailLayout.GetObjectsBeingCustomized(SelectedObjects)
32 Объявляет — IDetailCategoryBuilder& VisualizationDetails = DetailLayout.EditCategory("Visualization");
34 Объявляет — TSharedRef<IPropertyHandle> ModelSrcProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXRDeviceVisualizationComponent, DisplayModelSource));
35 Если (ensure(ModelSrcProperty->IsValidHandle()))
37   Записывает в XRSourceProperty значение ModelSrcProperty
40 Объявляет — TSharedRef<IPropertyHandle> CustomMeshProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXRDeviceVisualizationComponent, CustomDisplayMesh));
41 Объявляет — TSharedRef<IPropertyHandle> CustomMaterialsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXRDeviceVisualizationComponent, DisplayMeshMaterialOverrides));
43 Объявляет — TArray<TSharedRef<IPropertyHandle>> VisualizationProperties;
44 Вызывает VisualizationDetails.GetDefaultProperties(VisualizationProperties)
46 Перебор — for (TSharedRef<IPropertyHandle> VisProp : VisualizationProperties)
48   Объявляет — IDetailPropertyRow& PropertyRow = VisualizationDetails.AddProperty(VisProp);
50   Объявляет — FProperty* RawProperty = VisProp->GetProperty();
51   Если (RawProperty == ModelSrcProperty->GetProperty())
53     Вызывает CustomizeModelSourceRow(ModelSrcProperty, PropertyRow)
55   Иначе
55     Если (RawProperty == CustomMeshProperty->GetProperty())
57       Вызывает CustomizeCustomMeshRow(PropertyRow)
```

<a id="sym-796408"></a>

## FXRDeviceVisualizationDetails::RefreshXRSourceList

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 62 · function

```
void FXRDeviceVisualizationDetails::RefreshXRSourceList()
```

AST · строки 62–123

```
64 Объявляет — TSharedPtr<FName> DefaultOption;
65 Объявляет — TSharedPtr<FName> CustomOption;
66 Если (XRSourceNames.Num() > 0)
68   Записывает в DefaultOption значение XRSourceNames[0]
69   Записывает в CustomOption значение XRSourceNames.Last()
72 Объявляет — TArray<IXRSystemAssets*> XRAssetSystems = IModularFeatures::Get().GetModularFeatureImplementations<IXRSystemAssets>(IXRSystemAssets::GetModularFeatureName());
73 Вызывает XRSourceNames.Empty(XRAssetSystems.Num() + CustomSourceNames.Num() + 2)
75 Если (!DefaultOption.IsValid())
77   Записывает в DefaultOption значение MakeShareable(new FName())
79 Вызывает XRSourceNames.Add(DefaultOption)
81 Объявляет — TArray<FName> ListedNames;
82 Объявляет — TArray<FName> StaleCustomNames;
84 Перебор — for (auto& CustomNameIt : CustomSourceNames)
86   Объявляет — UObject* CustomizedController = FindObject<UMotionControllerComponent>(/*Outer =*/nullptr, *CustomNameIt.Key.ToString());
87   Если (CustomizedController)
89     Если (!CustomNameIt.Value->IsNone() && *CustomNameIt.Value != UXRDeviceVisualizationComponent::CustomModelSourceId)
91       Вызывает ListedNames.AddUnique(*CustomNameIt.Value)
92       Вызывает XRSourceNames.AddUnique(CustomNameIt.Value)
95   Иначе
97     Вызывает StaleCustomNames.Add(CustomNameIt.Key)
100 Перебор — for (FName& DeadEntry : StaleCustomNames)
102   Вызывает CustomSourceNames.Remove(DeadEntry)
105 Перебор — for (IXRSystemAssets* AssetSys : XRAssetSystems)
107   Объявляет — FName SystemName = AssetSys->GetSystemName();
108   Если (!ListedNames.Contains(SystemName))
110     Вызывает ListedNames.Add(SystemName)
113     Объявляет — TSharedPtr<FName> SystemNamePtr = MakeShareable(new FName(SystemName));
114     Вызывает XRSourceNames.AddUnique(SystemNamePtr)
118 Если (!CustomOption.IsValid())
120   Записывает в CustomOption значение MakeShareable(new FName(UXRDeviceVisualizationComponent::CustomModelSourceId))
122 Вызывает XRSourceNames.AddUnique(CustomOption)
```

<a id="sym-796409"></a>

## FXRDeviceVisualizationDetails::SetSourcePropertyValue

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 125 · function

```
void FXRDeviceVisualizationDetails::SetSourcePropertyValue(const FName NewSystemName)
```

AST · строки 125–131

```
127 Если (XRSourceProperty.IsValid())
129   Вызывает XRSourceProperty->SetValue(NewSystemName)
```

<a id="sym-796410"></a>

## FXRDeviceVisualizationDetails::UpdateSourceSelection

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 133 · function

```
void FXRDeviceVisualizationDetails::UpdateSourceSelection(TSharedPtr<FName> NewSelection)
```

AST · строки 133–143

```
135 Перебор — for (TWeakObjectPtr<UObject> SelectedObj : SelectedObjects)
137   Если (SelectedObj.IsValid())
139     Вызывает CustomSourceNames.Add(*SelectedObj->GetPathName(), NewSelection)
142 Вызывает SetSourcePropertyValue(*NewSelection)
```

<a id="sym-796411"></a>

## FXRDeviceVisualizationDetails::CustomizeModelSourceRow

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 145 · function

```
void FXRDeviceVisualizationDetails::CustomizeModelSourceRow(TSharedRef<IPropertyHandle> & Property,IDetailPropertyRow & PropertyRow)
```

AST · строки 145–194

```
147 Объявляет — const FText ToolTip = Property->GetToolTipText();
149 Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FXRDeviceVisualizationDetails::IsSourceValueModified), FResetToDefaultHandler::CreateSP(this, &FXRDeviceVisualizationDetails::OnResetSourceValue) );
153 Вызывает PropertyRow.OverrideResetToDefault(ResetOverride)
155 Операция — PropertyRow.CustomWidget() .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .ContentPadding(FMargin(0,0,5,0)) .OnComboBoxOpened(this, &FXRDeviceVisualizationDetails::OnSourceMenuOpened) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FXRDeviceVisualizationDetails::OnGetSelectedSourceText) .OnTextCommitted(this, &FXRDeviceVisualizationDetails::OnSourceNameCommited) .ToolTipText(ToolTip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SNew(SListView< TSharedPtr<FName> >) .ListItemsSource(&XRSourceNames) .OnGenerateRow(this, &FXRDeviceVisualizationDetails::MakeSourceSelectionWidget) .OnSelectionChanged(this, &FXRDeviceVisualizationDetails::OnSourceSelectionChanged) ] ] ]
```

<a id="sym-796412"></a>

## FXRDeviceVisualizationDetails::OnResetSourceValue

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 196 · function

```
void FXRDeviceVisualizationDetails::OnResetSourceValue(TSharedPtr<IPropertyHandle>)
```

AST · строки 196–209

```
198 Объявляет — TSharedPtr<FName> DefaultOption;
199 Если (XRSourceNames.Num() > 0)
201   Записывает в DefaultOption значение XRSourceNames[0]
203 Иначе
205   Записывает в DefaultOption значение MakeShareable(new FName())
206   Вызывает XRSourceNames.Add(DefaultOption)
208 Вызывает UpdateSourceSelection(DefaultOption)
```

<a id="sym-796413"></a>

## FXRDeviceVisualizationDetails::IsSourceValueModified

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 211 · function

```
bool FXRDeviceVisualizationDetails::IsSourceValueModified(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 211–217

```
213 Объявляет — FName CurrentValue;
214 Вызывает PropertyHandle->GetValue(CurrentValue)
216 Возвращает !CurrentValue.IsNone()
```

<a id="sym-796414"></a>

## FXRDeviceVisualizationDetails::OnSourceMenuOpened

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 219 · function

```
void FXRDeviceVisualizationDetails::OnSourceMenuOpened()
```

Передаёт управление RefreshXRSourceList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает RefreshXRSourceList()
```

<a id="sym-796415"></a>

## FXRDeviceVisualizationDetails::OnGetSelectedSourceText

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 224 · function

```
FText FXRDeviceVisualizationDetails::OnGetSelectedSourceText() const
```

AST · строки 224–242

```
226 Объявляет — FText DisplayText = LOCTEXT("DefaultModelSrc", "Default");
227 Если (XRSourceProperty.IsValid())
229   Объявляет — FName PropertyValue;
230   Вызывает XRSourceProperty->GetValue(PropertyValue)
232   Если (PropertyValue == UXRDeviceVisualizationComponent::CustomModelSourceId)
234     Записывает в DisplayText значение LOCTEXT("CustomModelSrc", "Custom...")
236   Иначе
236     Если (!PropertyValue.IsNone())
238       Записывает в DisplayText значение FText::FromName(PropertyValue)
241 Возвращает DisplayText
```

<a id="sym-796416"></a>

## FXRDeviceVisualizationDetails::OnSourceNameCommited

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 244 · function

```
void FXRDeviceVisualizationDetails::OnSourceNameCommited(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 244–277

```
246 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
248   Объявляет — const FName NewName = *NewText.ToString();
249   Вызывает RefreshXRSourceList()
251   Если (NewText.IsEmpty())
253     Вызывает UpdateSourceSelection(XRSourceNames[0])
254     Завершает вызов без значения
256   Иначе
256     Если (NewName == UXRDeviceVisualizationComponent::CustomModelSourceId)
258       Вызывает UpdateSourceSelection(XRSourceNames.Last())
259       Завершает вызов без значения
262   Объявляет — TSharedPtr<FName> SelectedName;
263   Перебор — for (const TSharedPtr<FName>& SystemName : XRSourceNames)
265     Если (*SystemName == NewName)
267       Записывает в SelectedName значение SystemName
271   Если (!SelectedName.IsValid())
273     Записывает в SelectedName значение MakeShareable(new FName(NewName))
275   Вызывает UpdateSourceSelection(SelectedName)
```

<a id="sym-796417"></a>

## FXRDeviceVisualizationDetails::MakeSourceSelectionWidget

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 279 · function

```
TSharedRef<ITableRow> FXRDeviceVisualizationDetails::MakeSourceSelectionWidget(TSharedPtr<FName> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 279–292

```
281 Объявляет — FText DisplayText;
282 Если (Item.IsValid() && !Item->IsNone())
284   Записывает в DisplayText значение FText::FromName(*Item)
287 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(DisplayText) ]
```

<a id="sym-796418"></a>

## FXRDeviceVisualizationDetails::OnSourceSelectionChanged

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 294 · function

```
void FXRDeviceVisualizationDetails::OnSourceSelectionChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type)
```

Передаёт управление UpdateSourceSelection с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает UpdateSourceSelection(NewSelection)
```

<a id="sym-796419"></a>

## FXRDeviceVisualizationDetails::CustomizeCustomMeshRow

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 299 · function

```
void FXRDeviceVisualizationDetails::CustomizeCustomMeshRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 299–306

```
301 Если (!UseCustomMeshAttr.IsBound())
303   Вызывает UseCustomMeshAttr.Bind(this, &FXRDeviceVisualizationDetails::IsCustomMeshPropertyEnabled)
305 Вызывает PropertyRow.EditCondition(UseCustomMeshAttr, nullptr)
```

<a id="sym-796420"></a>

## FXRDeviceVisualizationDetails::IsCustomMeshPropertyEnabled

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.cpp, строка 308 · function

```
bool FXRDeviceVisualizationDetails::IsCustomMeshPropertyEnabled() const
```

AST · строки 308–316

```
310 Объявляет — FName SourceSetting;
311 Если (XRSourceProperty.IsValid())
313   Вызывает XRSourceProperty->GetValue(SourceSetting)
315 Возвращает SourceSetting == UXRDeviceVisualizationComponent::CustomModelSourceId
```

<a id="sym-796421"></a>

## FXRDeviceVisualizationDetails::MakeInstance

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FXRDeviceVisualizationDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0797.md#sym-796406)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-796422"></a>

## FXRDeviceVisualizationDetails::CustomizeDetails

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 24 · prototype

```
void FXRDeviceVisualizationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0797.md#sym-796407)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-796423"></a>

## FXRDeviceVisualizationDetails::RefreshXRSourceList

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 27 · prototype

```
void FXRDeviceVisualizationDetails::RefreshXRSourceList()
```

[Разбор связанной реализации](symbols-0797.md#sym-796408)

<a id="sym-796424"></a>

## FXRDeviceVisualizationDetails::SetSourcePropertyValue

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 28 · prototype

```
void FXRDeviceVisualizationDetails::SetSourcePropertyValue(const FName NewSystemName)
```

[Разбор связанной реализации](symbols-0797.md#sym-796409)

<a id="sym-796425"></a>

## FXRDeviceVisualizationDetails::UpdateSourceSelection

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 29 · prototype

```
void FXRDeviceVisualizationDetails::UpdateSourceSelection(TSharedPtr<FName> NewSelection)
```

[Разбор связанной реализации](symbols-0797.md#sym-796410)

<a id="sym-796426"></a>

## FXRDeviceVisualizationDetails::CustomizeModelSourceRow

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 31 · prototype

```
void FXRDeviceVisualizationDetails::CustomizeModelSourceRow(TSharedRef<IPropertyHandle> & Property,IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0797.md#sym-796411)

<a id="sym-796427"></a>

## FXRDeviceVisualizationDetails::OnResetSourceValue

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 32 · prototype

```
void FXRDeviceVisualizationDetails::OnResetSourceValue(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0797.md#sym-796412)

<a id="sym-796428"></a>

## FXRDeviceVisualizationDetails::IsSourceValueModified

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 33 · prototype

```
bool FXRDeviceVisualizationDetails::IsSourceValueModified(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0797.md#sym-796413)

<a id="sym-796429"></a>

## FXRDeviceVisualizationDetails::OnGetSelectedSourceText

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 34 · prototype

```
FText FXRDeviceVisualizationDetails::OnGetSelectedSourceText() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796415)

<a id="sym-796430"></a>

## FXRDeviceVisualizationDetails::OnSourceMenuOpened

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 35 · prototype

```
void FXRDeviceVisualizationDetails::OnSourceMenuOpened()
```

[Разбор связанной реализации](symbols-0797.md#sym-796414)

<a id="sym-796431"></a>

## FXRDeviceVisualizationDetails::OnSourceNameCommited

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 36 · prototype

```
void FXRDeviceVisualizationDetails::OnSourceNameCommited(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0797.md#sym-796416)

<a id="sym-796432"></a>

## FXRDeviceVisualizationDetails::MakeSourceSelectionWidget

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 37 · prototype

```
TSharedRef<ITableRow> FXRDeviceVisualizationDetails::MakeSourceSelectionWidget(TSharedPtr<FName> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0797.md#sym-796417)

<a id="sym-796433"></a>

## FXRDeviceVisualizationDetails::OnSourceSelectionChanged

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 38 · prototype

```
void FXRDeviceVisualizationDetails::OnSourceSelectionChanged(TSharedPtr<FName> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0797.md#sym-796418)

<a id="sym-796434"></a>

## FXRDeviceVisualizationDetails::CustomizeCustomMeshRow

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 40 · prototype

```
void FXRDeviceVisualizationDetails::CustomizeCustomMeshRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0797.md#sym-796419)

<a id="sym-796435"></a>

## FXRDeviceVisualizationDetails::IsCustomMeshPropertyEnabled

Plugins/Runtime/XRBase/Source/XRBaseEditor/Private/XRDeviceVisualizationDetails.h, строка 41 · prototype

```
bool FXRDeviceVisualizationDetails::IsCustomMeshPropertyEnabled() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796420)

<a id="sym-796436"></a>

## FZoneGraphAStarWrapper::GetNeighbourCountV2

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphAStar.cpp, строка 7 · function

```
int32 FZoneGraphAStarWrapper::GetNeighbourCountV2(const FZoneGraphAStarNode & Node) const
```

AST · строки 7–15

```
13 Объявляет — const FZoneLaneData& Lane = ZoneGraph.Lanes[Node.NodeRef];
14 Возвращает Lane.GetLinkCount()
```

<a id="sym-796437"></a>

## FZoneGraphAStarWrapper::GetNeighbour

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphAStar.cpp, строка 17 · function

```
FZoneGraphAStarWrapper::FNodeRef FZoneGraphAStarWrapper::GetNeighbour(const FZoneGraphAStarNode & Node,const int32 NeighbourIndex) const
```

AST · строки 17–45

```
21 Объявляет — const FZoneLaneData& Lane = ZoneGraph.Lanes[Node.NodeRef];
22 Вызывает check(NeighbourIndex < Lane.GetLinkCount())
24 Объявляет — const int32 LinkIndex = Lane.LinksBegin + NeighbourIndex;
25 Объявляет — const FZoneLaneLinkData& Link = ZoneGraph.LaneLinks[Lane.LinksBegin + NeighbourIndex];
29 Если (Node.IsStartOrIsEnd())
32   Если (Link.Type == EZoneLaneLinkType::Adjacent && Link.HasFlags(EZoneLaneLinkFlags::Left | EZoneLaneLinkFlags::Right))
34     Возвращает Link.DestLaneIndex
39 Если (Link.Type == EZoneLaneLinkType::Outgoing)
41   Возвращает Link.DestLaneIndex
44 Возвращает INDEX_NONE
```

<a id="sym-796438"></a>

## UE::ZoneGraph::BVTree::GetLongestAxis

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 11 · function

```
int32 UE::ZoneGraph::BVTree::GetLongestAxis(const FZoneGraphBVNode & Node)
```

AST · строки 11–26

```
13 Объявляет — const uint16 DimX = Node.MaxX - Node.MinX;
14 Объявляет — const uint16 DimY = Node.MaxY - Node.MinY;
15 Объявляет — const uint16 DimZ = Node.MaxZ - Node.MinZ;
17 Если (DimX > DimY && DimX > DimZ)
19   Возвращает 0
21 Иначе
21   Если (DimY > DimZ)
23     Возвращает 1
25 Возвращает 2
```

<a id="sym-796439"></a>

## UE::ZoneGraph::BVTree::CalcNodeBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 29 · function

```
FZoneGraphBVNode UE::ZoneGraph::BVTree::CalcNodeBounds(const TArray<FZoneGraphBVNode> & Items,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 29–47

```
31 Вызывает check(EndIndex > BeginIndex)
33 Объявляет — FZoneGraphBVNode Result = Items[BeginIndex];
35 Цикл — for (int32 Index = BeginIndex + 1; Index < EndIndex; ++Index)
37   Объявляет — const FZoneGraphBVNode& Node = Items[Index];
38   Записывает в Result.MinX значение FMath::Min(Result.MinX, Node.MinX)
39   Записывает в Result.MinY значение FMath::Min(Result.MinY, Node.MinY)
40   Записывает в Result.MinZ значение FMath::Min(Result.MinZ, Node.MinZ)
41   Записывает в Result.MaxX значение FMath::Max(Result.MaxX, Node.MaxX)
42   Записывает в Result.MaxY значение FMath::Max(Result.MaxY, Node.MaxY)
43   Записывает в Result.MaxZ значение FMath::Max(Result.MaxZ, Node.MaxZ)
46 Возвращает Result
```

<a id="sym-796440"></a>

## UE::ZoneGraph::BVTree::Subdivide

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 50 · function

```
void UE::ZoneGraph::BVTree::Subdivide(TArray<FZoneGraphBVNode> & Items,const int32 BeginIndex,const int32 EndIndex,TArray<FZoneGraphBVNode> & OutNodes)
```

AST · строки 50–95

```
52 Операция — struct FAxisSort { const int Axis; FAxisSort(const int InAxis) : Axis(InAxis) {} bool operator()(const FZoneGraphBVNode& A, const FZoneGraphBVNode& B) const { // Pointer trick stolen from FVector. const uint16 ValueA = (&A.MinX)[Axis]; const uint16 ValueB = (&B.MinX)[Axis]; return ValueA < ValueB; } }
66 Объявляет — const int32 Count = EndIndex - BeginIndex;
67 Объявляет — const int32 CurrentNodeIndex = OutNodes.Num();
69 Объявляет — FZoneGraphBVNode& Node = OutNodes.AddDefaulted_GetRef();
71 Если (Count == 1)
74   Записывает в Node значение Items[BeginIndex]
76 Иначе
79   Записывает в Node значение CalcNodeBounds(Items, BeginIndex, EndIndex)
81   Объявляет — const int32 Axis = GetLongestAxis(Node);
82   Вызывает Algo::Sort(MakeArrayView(Items.GetData() + BeginIndex, Count), FAxisSort(Axis))
84   Объявляет — const int32 SplitIndex = BeginIndex + Count / 2;
87   Вызывает Subdivide(Items, BeginIndex, SplitIndex, OutNodes)
89   Вызывает Subdivide(Items, SplitIndex, EndIndex, OutNodes)
92   Объявляет — const int32 NextSiblingIndex = OutNodes.Num() - CurrentNodeIndex;
93   Записывает в Node.Index значение -NextSiblingIndex
```

<a id="sym-796441"></a>

## UE::ZoneGraph::BVTree::Subdivide::FAxisSort::FAxisSort

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 55 · function

```
UE::ZoneGraph::BVTree::Subdivide::FAxisSort::FAxisSort(const int InAxis)
```

AST · строки 55–55

```
55 Инициализирует — : Axis(InAxis)
55 Пустое тело функции.
```

<a id="sym-796442"></a>

## UE::ZoneGraph::BVTree::Subdivide::FAxisSort::operator ()

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 57 · function

```
bool UE::ZoneGraph::BVTree::Subdivide::FAxisSort::operator ()(const FZoneGraphBVNode & A,const FZoneGraphBVNode & B) const
```

AST · строки 57–63

```
60 Объявляет — const uint16 ValueA = (&A.MinX)[Axis];
61 Объявляет — const uint16 ValueB = (&B.MinX)[Axis];
62 Возвращает ValueA < ValueB
```

<a id="sym-796443"></a>

## FZoneGraphBVTree::Build

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 100 · function

```
void FZoneGraphBVTree::Build(TStridedView<const FBox> Boxes)
```

AST · строки 100–137

```
103 Вызывает Nodes.Reset()
104 Записывает в Origin значение FVector::ZeroVector
105 Записывает в QuantizationScale значение 0.0f
107 Если (Boxes.Num() == 0)
109   Завершает вызов без значения
113 Объявляет — FBox TotalBounds(ForceInit);
114 Перебор — for (const FBox& Box : Boxes)
116   Обновляет TotalBounds операцией += с Box
119 Объявляет — const FVector BoxSize = TotalBounds.GetSize();
120 Объявляет — const float MaxDimension = FMath::Max(1.0f, BoxSize.GetMax());
121 Записывает в QuantizationScale значение MaxQuantizedCoord / MaxDimension
122 Записывает в Origin значение TotalBounds.Min
125 Объявляет — TArray<FZoneGraphBVNode> Items;
126 Объявляет — int32 Index = 0;
127 Перебор — for (const FBox& Box : Boxes)
129   Объявляет — FZoneGraphBVNode& Item = Items.AddDefaulted_GetRef();
130   Записывает в Item значение CalcNodeBounds(Box)
131   Записывает в Item.Index значение Index++
135 Вызывает Nodes.Reserve(Items.Num() * 2 - 1)
136 Вызывает UE::ZoneGraph::BVTree::Subdivide(Items, 0, Items.Num(), Nodes)
```

<a id="sym-796444"></a>

## FZoneGraphBVTree::Query

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 139 · function

```
void FZoneGraphBVTree::Query(const FBox & Bounds,TArray<int32> & OutItems) const
```

AST · строки 139–146

```
141 Вызывает OutItems.Reset()
142 Вызывает Query(Bounds, [&OutItems](const FZoneGraphBVNode& Node) { OutItems.Add(Node.Index); })
```

<a id="sym-796445"></a>

## FZoneGraphBVTree::Query::__anonde3c94b40102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBVTree.cpp, строка 143 · function

```
FZoneGraphBVTree::Query::__anonde3c94b40102(const FZoneGraphBVNode& Node)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [&OutItems]
144 Вызывает OutItems.Add(Node.Index)
```

<a id="sym-796446"></a>

## UE::ZoneGraph::Internal::InRange

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 16 · function

```
bool UE::ZoneGraph::Internal::InRange(const double Value,const double Min,const double Max)
```

AST · строки 16–19

```
18 Возвращает Value >= Min && Value <= Max
```

<a id="sym-796447"></a>

## FZoneGraphBuilder::FZoneGraphBuilder

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 23 · function

```
FZoneGraphBuilder::FZoneGraphBuilder()
```

AST · строки 23–32

```
24 Инициализирует — : HashGrid(500.0f)
26 Ветка препроцессора — #if WITH_EDITOR
27   Записывает в OnTagsChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphTagsChanged.AddRaw(this, &FZoneGraphBuilder::RequestRebuild)
28   Записывает в OnLaneProfileChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphLaneProfileChanged.AddRaw(this, &FZoneGraphBuilder::OnLaneProfileChanged)
29   Записывает в OnBuildSettingsChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphBuildSettingsChanged.AddRaw(this, &FZoneGraphBuilder::RequestRebuild)
```

<a id="sym-796448"></a>

## FZoneGraphBuilder::~FZoneGraphBuilder

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 34 · function

```
FZoneGraphBuilder::~FZoneGraphBuilder()
```

AST · строки 34–41

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает UE::ZoneGraphDelegates::OnZoneGraphTagsChanged.Remove(OnTagsChangedHandle)
38   Вызывает UE::ZoneGraphDelegates::OnZoneGraphLaneProfileChanged.Remove(OnLaneProfileChangedHandle)
39   Вызывает UE::ZoneGraphDelegates::OnZoneGraphBuildSettingsChanged.Remove(OnBuildSettingsChangedHandle)
```

<a id="sym-796449"></a>

## FZoneGraphBuilder::OnLaneProfileChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 43 · function

```
void FZoneGraphBuilder::OnLaneProfileChanged(const FZoneLaneProfileRef & ChangedLaneProfileRef)
```

AST · строки 43–47

```
45 Записывает в bSkipHashCheck значение true
46 Записывает в bIsDirty значение true
```

<a id="sym-796450"></a>

## FZoneGraphBuilder::RequestRebuild

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 49 · function

```
void FZoneGraphBuilder::RequestRebuild()
```

AST · строки 49–53

```
51 Записывает в bSkipHashCheck значение true
52 Записывает в bIsDirty значение true
```

<a id="sym-796451"></a>

## FZoneGraphBuilder::RegisterZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 55 · function

```
void FZoneGraphBuilder::RegisterZoneShapeComponent(UZoneShapeComponent & ShapeComp)
```

AST · строки 55–74

```
58 Ветка препроцессора — #if WITH_EDITOR
61   Объявляет — int32 Index = ShapeComponentsFreeList.IsEmpty() ? ShapeComponents.AddDefaulted() : ShapeComponentsFreeList.Pop();
62   Объявляет — FZoneGraphBuilderRegisteredComponent& Registered = ShapeComponents[Index];
63   Записывает в Registered.Component значение &ShapeComp
65   Объявляет — const FBoxSphereBounds Bounds = ShapeComp.CalcBounds(ShapeComp.GetComponentTransform());
66   Записывает в Registered.CellLoc значение HashGrid.Add(uint32(Index), Bounds.GetBox())
68   Вызывает ShapeComponentToIndex.Add(&ShapeComp, Index)
70   Записывает в Registered.ShapeHash значение ShapeComp.GetShapeHash()
72   Записывает в bIsDirty значение true
```

<a id="sym-796452"></a>

## FZoneGraphBuilder::UnregisterZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 76 · function

```
void FZoneGraphBuilder::UnregisterZoneShapeComponent(UZoneShapeComponent & ShapeComp)
```

AST · строки 76–95

```
79 Ветка препроцессора — #if WITH_EDITOR
80   Если (int32* Index = ShapeComponentToIndex.Find(&ShapeComp))
82     Вызывает check(ShapeComponents.IsValidIndex(*Index))
83     Объявляет — FZoneGraphBuilderRegisteredComponent& Registered = ShapeComponents[*Index];
85     Вызывает HashGrid.Remove(uint32(*Index), Registered.CellLoc)
87     Вызывает ShapeComponentToIndex.Remove(Registered.Component)
89     Записывает в Registered.Component значение nullptr
90     Вызывает ShapeComponentsFreeList.Add(*Index)
93   Записывает в bIsDirty значение true
```

<a id="sym-796453"></a>

## FZoneGraphBuilder::OnZoneShapeComponentChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 97 · function

```
void FZoneGraphBuilder::OnZoneShapeComponentChanged(UZoneShapeComponent & ShapeComp)
```

AST · строки 97–115

```
100 Ветка препроцессора — #if WITH_EDITOR
101   Если (int32* Index = ShapeComponentToIndex.Find(&ShapeComp))
103     Вызывает check(ShapeComponents.IsValidIndex(*Index))
104     Объявляет — FZoneGraphBuilderRegisteredComponent& Registered = ShapeComponents[*Index];
105     Если (Registered.Component)
107       Объявляет — const FBoxSphereBounds NewBounds = Registered.Component->CalcBounds(ShapeComp.GetComponentTransform());
108       Записывает в Registered.CellLoc значение HashGrid.Move(uint32(*Index), Registered.CellLoc, NewBounds.GetBox())
109       Записывает в Registered.ShapeHash значение Registered.Component->GetShapeHash()
113   Записывает в bIsDirty значение true
```

<a id="sym-796454"></a>

## FZoneGraphBuilder::CalculateCombinedShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 117 · function

```
uint32 FZoneGraphBuilder::CalculateCombinedShapeHash(const AZoneGraphData & ZoneGraphData) const
```

AST · строки 117–142

```
120 Ветка препроцессора — #if WITH_EDITOR
121   Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
122   Объявляет — ULevel* CurrentLevel = ZoneGraphData.GetLevel();
123   Вызывает check(ZoneGraphSettings)
124   Вызывает check(CurrentLevel)
127   Объявляет — uint32 CombinedHash = ZoneGraphSettings->GetBuildHash();
130   Перебор — for (const FZoneGraphBuilderRegisteredComponent& Registered : ShapeComponents)
132     Если (Registered.Component && Registered.Component->GetComponentLevel() == CurrentLevel)
134       Записывает в CombinedHash значение HashCombine(CombinedHash, Registered.ShapeHash)
138   Возвращает CombinedHash
139   Ветка препроцессора — #else
140     Возвращает 0
```

<a id="sym-796455"></a>

## FZoneGraphBuilder::BuildAll

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 144 · function

```
void FZoneGraphBuilder::BuildAll(const TArray<AZoneGraphData * > & AllZoneGraphData,const bool bForceRebuild)
```

AST · строки 144–225

```
146 Вызывает BuildData.Reset()
148 Записывает в bSkipHashCheck значение bSkipHashCheck || bForceRebuild
150 Объявляет — bool bAllHashesMatch = true;
151 Объявляет — TArray<uint32> PerDataShapeHash;
152 Вызывает PerDataShapeHash.SetNumZeroed(AllZoneGraphData.Num())
153 Цикл — for (int32 Index = 0; Index < AllZoneGraphData.Num(); Index++)
155   Объявляет — const AZoneGraphData* ZoneGraphData = AllZoneGraphData[Index];
156   Если (ZoneGraphData)
158     Объявляет — const uint32 CombinedHash = CalculateCombinedShapeHash(*ZoneGraphData);
159     Если (ZoneGraphData->GetCombinedShapeHash() != CombinedHash)
161       Записывает в bAllHashesMatch значение false
163     Записывает в PerDataShapeHash[Index] значение CombinedHash
166 Если (!bSkipHashCheck && bAllHashesMatch)
168   Записывает в bIsDirty значение false
169   Завершает вызов без значения
177 Ветка препроцессора — #if WITH_EDITOR
178   Перебор — for (FZoneGraphBuilderRegisteredComponent& Registered : ShapeComponents)
180     Если (Registered.Component)
182       Записывает в Registered.ShapeHash значение Registered.Component->GetShapeHash()
188 Перебор — for (FZoneGraphBuilderRegisteredComponent& Registered : ShapeComponents)
190   Если (Registered.Component)
192     Вызывает Registered.Component->UpdateConnectedShapes()
198 Цикл — for (int32 Index = 0; Index < AllZoneGraphData.Num(); Index++)
200   Объявляет — AZoneGraphData* ZoneGraphData = AllZoneGraphData[Index];
201   Если (ZoneGraphData)
203     Если (bSkipHashCheck || (ZoneGraphData->GetCombinedShapeHash() != PerDataShapeHash[Index]))
205       Вызывает Build(*ZoneGraphData)
211 Перебор — for (FZoneGraphBuilderRegisteredComponent& Registered : ShapeComponents)
213   Если (Registered.Component)
215     Вызывает Registered.Component->MarkRenderStateDirty()
219 Ветка препроцессора — #if WITH_EDITOR
220   Вызывает UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.Broadcast(BuildData)
223 Записывает в bSkipHashCheck значение false
224 Записывает в bIsDirty значение false
```

<a id="sym-796456"></a>

## FZoneGraphBuilder::FindShapeConnections

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 227 · function

```
void FZoneGraphBuilder::FindShapeConnections(const UZoneShapeComponent & SourceShapeComp,TArray<FZoneShapeConnection> & OutShapeConnections) const
```

AST · строки 227–312

```
229 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
230 Вызывает check(ZoneGraphSettings)
231 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
233 Объявляет — static const float ConnectionSnapDistance = BuildSettings.ConnectionSnapDistance;
234 Объявляет — static const float ConnectionSnapAngleCos = FMath::Cos(FMath::DegreesToRadians(BuildSettings.ConnectionSnapAngle));
236 Объявляет — const FTransform& SourceTransform = SourceShapeComp.GetComponentTransform();
237 Объявляет — TConstArrayView<FZoneShapeConnector> SourceConnectors = SourceShapeComp.GetShapeConnectors();
239 Объявляет — const ULevel* SourceLevel = SourceShapeComp.GetComponentLevel();
241 Вызывает OutShapeConnections.SetNum(SourceConnectors.Num())
243 Объявляет — TArray<uint32> QueryResults;
245 Цикл — for (int32 i = 0; i < SourceConnectors.Num(); i++)
247   Объявляет — const FZoneShapeConnector& SourceConnector = SourceConnectors[i];
248   Объявляет — const FVector SourceWorldPosition = SourceTransform.TransformPosition(SourceConnector.Position);
249   Объявляет — const FVector SourceWorldNormal = SourceTransform.TransformVector(SourceConnector.Normal);
252   Записывает в OutShapeConnections[i].ShapeComponent значение nullptr
253   Записывает в OutShapeConnections[i].ConnectorIndex значение 0
255   Объявляет — bool bFound = false;
257   Вызывает QueryResults.Reset()
258   Вызывает HashGrid.Query(FBox::BuildAABB(SourceWorldPosition, FVector(ConnectionSnapDistance)), QueryResults)
260   Перебор — for (uint32 Index : QueryResults)
262     Вызывает check(ShapeComponents.IsValidIndex(int32(Index)))
263     Объявляет — UZoneShapeComponent* DestShapeComp = ShapeComponents[Index].Component;
264     Если (!DestShapeComp)
266       Переходит к следующей итерации — continue;
268     Если (DestShapeComp == &SourceShapeComp)
271       Переходит к следующей итерации — continue;
273     Если (SourceLevel != DestShapeComp->GetComponentLevel())
276       Переходит к следующей итерации — continue;
279     Объявляет — const FTransform& DestTransform = DestShapeComp->GetComponentTransform();
280     Объявляет — TConstArrayView<FZoneShapeConnector> DestConnectors = DestShapeComp->GetShapeConnectors();
282     Цикл — for (int32 j = 0; j < DestConnectors.Num(); j++)
284       Объявляет — const FZoneShapeConnector& DestConnector = DestConnectors[j];
285       Объявляет — const FVector DestWorldPosition = DestTransform.TransformPosition(DestConnector.Position);
286       Объявляет — const FVector DestWorldNormal = DestTransform.TransformVector(DestConnector.Normal);
288       Если (SourceConnector.LaneProfile == DestConnector.LaneProfile && FVector::Dist(SourceWorldPosition, DestWorldPosition) < ConnectionSnapDistance && FVector::DotProduct(SourceWorldNormal, -DestWorldNormal) > ConnectionSnapAngleCos)
293         Если (const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(SourceConnector.LaneProfile))
295           Если (LaneProfile->IsSymmetrical() || SourceConnector.bReverseLaneProfile != DestConnector.bReverseLaneProfile)
297             Записывает в OutShapeConnections[i].ShapeComponent значение DestShapeComp
298             Записывает в OutShapeConnections[i].ConnectorIndex значение j
299             Записывает в bFound значение true
300             Выходит из ближайшего цикла или switch — break;
306     Если (bFound)
308       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-796457"></a>

## FZoneGraphBuilder::BuildSingleShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 314 · function

```
void FZoneGraphBuilder::BuildSingleShape(const UZoneShapeComponent & ShapeComp,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage)
```

AST · строки 314–319

```
316 Объявляет — TArray<FZoneShapeLaneInternalLink> InternalLinks;
317 Вызывает AppendShapeToZoneStorage(ShapeComp, LocalToWorld, OutZoneStorage, InternalLinks)
318 Вызывает ConnectLanes(InternalLinks, OutZoneStorage)
```

<a id="sym-796458"></a>

## FZoneGraphBuilder::AppendShapeToZoneStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 321 · function

```
void FZoneGraphBuilder::AppendShapeToZoneStorage(const UZoneShapeComponent & ShapeComp,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks,FZoneGraphBuildData * InBuildData)
```

AST · строки 321–464

```
326 Объявляет — TArray<FZoneShapePoint> AdjustedPoints(ShapeComp.GetPoints());
327 Объявляет — TConstArrayView<FZoneShapeConnector> ShapeConnectors = ShapeComp.GetShapeConnectors();
328 Объявляет — TConstArrayView<FZoneShapeConnection> ConnectedShapes = ShapeComp.GetConnectedShapes();
330 Если (ConnectedShapes.Num() == ShapeConnectors.Num())
332   Объявляет — FTransform WorldToSource = ShapeComp.GetComponentTransform().Inverse();
335   Цикл — for (int32 i = 0; i < ShapeConnectors.Num(); i++)
337     Объявляет — const FZoneShapeConnector& SourceConnector = ShapeConnectors[i];
338     Объявляет — const FZoneShapeType SourceShapeType = ShapeComp.GetShapeType();
340     Объявляет — const FZoneShapeConnection& Connection = ConnectedShapes[i];
341     Если (const UZoneShapeComponent* DestShapeComp = Connection.ShapeComponent.Get())
343       Объявляет — TConstArrayView<FZoneShapeConnector> DestConnectors = DestShapeComp->GetShapeConnectors();
344       Вызывает check(Connection.ConnectorIndex < DestConnectors.Num())
345       Объявляет — const FZoneShapeConnector& DestConnector = DestConnectors[Connection.ConnectorIndex];
346       Объявляет — const FZoneShapeType DestShapeType = DestShapeComp->GetShapeType();
349       Объявляет — float BlendFactor = 1.0f;
350       Если (SourceShapeType == FZoneShapeType::Spline)
352         Если (DestShapeType == FZoneShapeType::Spline)
354           Записывает в BlendFactor значение 0.5f
356         Иначе
358           Записывает в BlendFactor значение 0.0f
361       Иначе
363         Если (DestShapeType == FZoneShapeType::Spline)
365           Записывает в BlendFactor значение 1.0f
367         Иначе
369           Записывает в BlendFactor значение 0.5f
373       Если (BlendFactor > 0.0f)
376         Объявляет — const FTransform DestToSource = DestShapeComp->GetComponentTransform() * WorldToSource;
377         Объявляет — const FVector LocalDestPosition = DestToSource.TransformPosition(DestConnector.Position);
378         Объявляет — const FVector LocalDestNormal = DestToSource.TransformVector(DestConnector.Normal);
379         Объявляет — const FVector LocalDestUp = DestToSource.TransformVector(DestConnector.Up);
381         Объявляет — const FVector NewPosition = FMath::Lerp(SourceConnector.Position, LocalDestPosition, BlendFactor);
382         Объявляет — const FVector NewNormal = FMath::Lerp(SourceConnector.Normal, -LocalDestNormal, BlendFactor).GetSafeNormal();
383         Объявляет — const FVector NewUp = FMath::Lerp(SourceConnector.Up, LocalDestUp, BlendFactor).GetSafeNormal();
385         Если (SourceShapeType == FZoneShapeType::Spline)
388           Объявляет — FZoneShapePoint& Point = AdjustedPoints[SourceConnector.PointIndex];
389           Записывает в Point.Position значение NewPosition
391           Объявляет — const float FlipNormal = SourceConnector.PointIndex == 0 ? -1.0f : 1.0f;
392           Вызывает Point.SetRotationFromForwardAndUp(NewNormal * FlipNormal, NewUp)
394         Иначе
397           Объявляет — FZoneShapePoint& Point = AdjustedPoints[SourceConnector.PointIndex];
398           Вызывает check(Point.Type == FZoneShapePointType::LaneProfile)
399           Записывает в Point.Position значение NewPosition
401           Вызывает Point.SetRotationFromForwardAndUp(-NewNormal, NewUp)
408 Объявляет — int32 ZoneIndex = OutZoneStorage.Zones.Num();
409 Если (ShapeComp.GetShapeType() == FZoneShapeType::Spline)
411   Объявляет — FZoneLaneProfile SplineLaneProfile;
412   Вызывает ShapeComp.GetSplineLaneProfile(SplineLaneProfile)
413   Если (ShapeComp.IsLaneProfileReversed())
415     Вызывает SplineLaneProfile.ReverseLanes()
418   Вызывает UE::ZoneShape::Utilities::TessellateSplineShape(AdjustedPoints, SplineLaneProfile, ShapeComp.GetTags(), LocalToWorld, OutZoneStorage, OutInternalLinks)
420 Иначе
420   Если (ShapeComp.GetShapeType() == FZoneShapeType::Polygon)
422     Объявляет — TArray<FZoneLaneProfile> PolyLaneProfiles;
423     Вызывает ShapeComp.GetPolygonLaneProfiles(PolyLaneProfiles)
425     Объявляет — TConstArrayView<FZoneShapePoint> Points = ShapeComp.GetPoints();
426     Вызывает check(Points.Num() == PolyLaneProfiles.Num())
428     Цикл — for (int32 i = 0; i < Points.Num(); i++)
430       Объявляет — const FZoneShapePoint& Point = Points[i];
431       Объявляет — bool bReverse = Point.bReverseLaneProfile;
432       Если (Point.LaneProfile == FZoneShapePoint::InheritLaneProfile && ShapeComp.IsLaneProfileReversed())
434         Записывает в bReverse значение !bReverse
436       Если (bReverse)
438         Вызывает PolyLaneProfiles[i].ReverseLanes()
442     Вызывает UE::ZoneShape::Utilities::TessellatePolygonShape(AdjustedPoints, ShapeComp.GetPolygonRoutingType(), PolyLaneProfiles, ShapeComp.GetTags(), LocalToWorld, OutZoneStorage, OutInternalLinks)
444   Иначе
446     Вызывает ensureMsgf(false, TEXT("Missing tessellation for shape type %d"), (int32)(ShapeComp.GetShapeType()))
447     Записывает в ZoneIndex значение INDEX_NONE
451 Если (InBuildData && ZoneIndex != INDEX_NONE)
453   Объявляет — FZoneData& Zone = OutZoneStorage.Zones[ZoneIndex];
455   Объявляет — FZoneShapeComponentBuildData ComponentBuildData;
456   Записывает в ComponentBuildData.ZoneIndex значение ZoneIndex
457   Цикл — for (int32 i = Zone.LanesBegin; i != Zone.LanesEnd; i++)
459     Вызывает ComponentBuildData.Lanes.Add(FZoneGraphLaneHandle(i, OutZoneStorage.DataHandle))
462   Вызывает InBuildData->ZoneShapeComponentBuildData.Add(&ShapeComp, ComponentBuildData)
```

<a id="sym-796459"></a>

## FZoneGraphBuilder::Build

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 466 · function

```
void FZoneGraphBuilder::Build(AZoneGraphData & ZoneGraphData)
```

AST · строки 466–506

```
468 Объявляет — FScopeLock RegistrationLock(&(ZoneGraphData.GetStorageLock()));
470 Объявляет — ULevel* CurrentLevel = ZoneGraphData.GetLevel();
471 Вызывает ZoneGraphData.Modify()
473 Объявляет — FZoneGraphStorage& ZoneStorage = ZoneGraphData.GetStorageMutable();
474 Вызывает ZoneStorage.Reset()
476 Объявляет — TArray<FZoneShapeLaneInternalLink> InternalLinks;
479 Перебор — for (FZoneGraphBuilderRegisteredComponent& Registered : ShapeComponents)
481   Если (Registered.Component && Registered.Component->GetComponentLevel() == CurrentLevel)
484     Вызывает AppendShapeToZoneStorage(*Registered.Component, Registered.Component->GetComponentTransform().ToMatrixWithScale(), ZoneStorage, InternalLinks, &BuildData)
489 Вызывает ConnectLanes(InternalLinks, ZoneStorage)
492 Записывает в ZoneStorage.Bounds значение FBox(ForceInit)
493 Перебор — for (FZoneData& Zone : ZoneStorage.Zones)
495   Обновляет ZoneStorage.Bounds операцией += с Zone.Bounds
499 Вызывает ZoneStorage.ZoneBVTree.Build(MakeStridedView(ZoneStorage.Zones, &FZoneData::Bounds))
502 Объявляет — const uint32 NewHash = CalculateCombinedShapeHash(ZoneGraphData);
503 Вызывает ZoneGraphData.SetCombinedShapeHash(NewHash)
505 Вызывает ZoneGraphData.UpdateDrawing()
```

<a id="sym-796460"></a>

## FZoneGraphBuilder::ConnectLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 508 · function

```
void FZoneGraphBuilder::ConnectLanes(TArray<FZoneShapeLaneInternalLink> & InternalLinks,FZoneGraphStorage & ZoneStorage)
```

AST · строки 508–755

```
510 Операция — enum class ELaneExtremity : uint8 { Start, End, }
516 Операция — struct FLanePointID { FLanePointID() = default; FLanePointID(const int32 InIndex, const ELaneExtremity InExtremity) : Index(InIndex), Extremity(InExtremity) {} int32 Index; ELaneExtremity Extremity; }
525 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
526 Вызывает check(ZoneGraphSettings)
527 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
530 Объявляет — TMap<int32, int32> FirstLinkByLane;
533 Вызывает InternalLinks.Sort()
536 Объявляет — int32 PrevLaneIndex = INDEX_NONE;
537 Цикл — for (int32 LinkIdx = 0; LinkIdx < InternalLinks.Num(); LinkIdx++)
539   Объявляет — const FZoneShapeLaneInternalLink& Link = InternalLinks[LinkIdx];
540   Если (Link.LaneIndex != PrevLaneIndex)
542     Вызывает FirstLinkByLane.Add(Link.LaneIndex, LinkIdx)
543     Записывает в PrevLaneIndex значение Link.LaneIndex
548 Объявляет — THierarchicalHashGrid2D<1, 1, FLanePointID> LinkGrid(100.0f);
550 Объявляет — static const float ConnectionTolerance = 2.0f;
551 Объявляет — static const float ConnectionToleranceSqr = FMath::Square(ConnectionTolerance);
552 Объявляет — static const FVector ConnectionToleranceExtent(ConnectionTolerance);
554 Цикл — for (int32 LaneIdx = 0; LaneIdx < ZoneStorage.Lanes.Num(); LaneIdx++)
556   Объявляет — FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIdx];
557   Вызывает LinkGrid.Add(FLanePointID(LaneIdx, ELaneExtremity::Start), FBox::BuildAABB(ZoneStorage.LanePoints[Lane.PointsBegin], FVector::ZeroVector))
558   Вызывает LinkGrid.Add(FLanePointID(LaneIdx, ELaneExtremity::End), FBox::BuildAABB(ZoneStorage.LanePoints[Lane.PointsEnd - 1], FVector::ZeroVector))
562 Объявляет — TArray<FLanePointID> QueryResults;
563 Цикл — for (int32 LaneIndex = 0; LaneIndex < ZoneStorage.Lanes.Num(); LaneIndex++)
565   Объявляет — FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIndex];
566   Записывает в Lane.LinksBegin значение ZoneStorage.LaneLinks.Num()
569   Объявляет — int32 AdjacentLaneCount = 0;
570   Если (const int32* FirstLink = FirstLinkByLane.Find(LaneIndex))
572     Цикл — for (int32 LinkIdx = *FirstLink; LinkIdx < InternalLinks.Num(); LinkIdx++)
574       Объявляет — const FZoneShapeLaneInternalLink& Link = InternalLinks[LinkIdx];
575       Если (Link.LaneIndex != LaneIndex)
577         Выходит из ближайшего цикла или switch — break;
579       Вызывает ZoneStorage.LaneLinks.Add(Link.LinkData)
580       Если (Link.LinkData.Type == EZoneLaneLinkType::Adjacent)
582         Операция — AdjacentLaneCount++
588   Объявляет — const FZoneLaneData& SourceLane = ZoneStorage.Lanes[LaneIndex];
589   Объявляет — const FVector& SourceStartPosition = ZoneStorage.LanePoints[SourceLane.PointsBegin];
590   Объявляет — const FVector& SourceEndPosition = ZoneStorage.LanePoints[SourceLane.PointsEnd - 1];
593   Вызывает QueryResults.Reset()
594   Вызывает LinkGrid.Query(FBox::BuildAABB(SourceStartPosition, ConnectionToleranceExtent), QueryResults)
595   Перебор — for (FLanePointID LaneID : QueryResults)
598     Если (LaneID.Index == LaneIndex)
600       Переходит к следующей итерации — continue;
603     Объявляет — const FZoneLaneData& DestLane = ZoneStorage.Lanes[LaneID.Index];
604     Объявляет — const FVector& DestStartPosition = ZoneStorage.LanePoints[DestLane.PointsBegin];
605     Объявляет — const FVector& DestEndPosition = ZoneStorage.LanePoints[DestLane.PointsEnd - 1];
607     Если (SourceLane.Tags.ContainsAny(DestLane.Tags & BuildSettings.LaneConnectionMask))
609       Если (SourceLane.ZoneIndex != DestLane.ZoneIndex && LaneID.Extremity == ELaneExtremity::End && FVector::DistSquared(SourceStartPosition, DestEndPosition) < ConnectionToleranceSqr)
614         Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
615         Записывает в Link.DestLaneIndex значение LaneID.Index
616         Записывает в Link.Type значение EZoneLaneLinkType::Incoming
617         Вызывает Link.SetFlags(EZoneLaneLinkFlags::None)
619       Иначе
619         Если (SourceLane.ZoneIndex == DestLane.ZoneIndex && LaneID.Extremity == ELaneExtremity::Start && FVector::DistSquared(SourceStartPosition, DestStartPosition) < ConnectionToleranceSqr)
624           Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
625           Записывает в Link.DestLaneIndex значение LaneID.Index
626           Записывает в Link.Type значение EZoneLaneLinkType::Adjacent
627           Вызывает Link.SetFlags(EZoneLaneLinkFlags::Splitting)
633   Вызывает QueryResults.Reset()
634   Вызывает LinkGrid.Query(FBox::BuildAABB(SourceEndPosition, ConnectionToleranceExtent), QueryResults)
635   Перебор — for (FLanePointID LaneID : QueryResults)
638     Если (LaneID.Index == LaneIndex)
640       Переходит к следующей итерации — continue;
643     Объявляет — const FZoneLaneData& DestLane = ZoneStorage.Lanes[LaneID.Index];
644     Объявляет — const FVector& DestStartPosition = ZoneStorage.LanePoints[DestLane.PointsBegin];
645     Объявляет — const FVector& DestEndPosition = ZoneStorage.LanePoints[DestLane.PointsEnd - 1];
647     Если (SourceLane.Tags.ContainsAny(DestLane.Tags & BuildSettings.LaneConnectionMask))
649       Если (SourceLane.ZoneIndex != DestLane.ZoneIndex && LaneID.Extremity == ELaneExtremity::Start && FVector::DistSquared(SourceEndPosition, DestStartPosition) < ConnectionToleranceSqr)
654         Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
655         Записывает в Link.DestLaneIndex значение LaneID.Index
656         Записывает в Link.Type значение EZoneLaneLinkType::Outgoing
657         Вызывает Link.SetFlags(EZoneLaneLinkFlags::None)
659       Иначе
659         Если (SourceLane.ZoneIndex == DestLane.ZoneIndex && LaneID.Extremity == ELaneExtremity::End && FVector::DistSquared(SourceEndPosition, DestEndPosition) < ConnectionToleranceSqr)
664           Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
665           Записывает в Link.DestLaneIndex значение LaneID.Index
666           Записывает в Link.Type значение EZoneLaneLinkType::Adjacent
667           Вызывает Link.SetFlags(EZoneLaneLinkFlags::Merging)
673   Если (AdjacentLaneCount == 0)
675     Объявляет — const float AdjacentRadius = SourceLane.Width + ConnectionTolerance;
676     Объявляет — const float AdjacentRadiusSqr = FMath::Square(AdjacentRadius);
677     Объявляет — const FVector AdjacentExt(AdjacentRadius);
678     Вызывает QueryResults.Reset()
679     Вызывает LinkGrid.Query(FBox::BuildAABB(SourceStartPosition, AdjacentExt), QueryResults)
681     Объявляет — const FVector SourceStartSide = FVector::CrossProduct(ZoneStorage.LaneTangentVectors[SourceLane.PointsBegin], ZoneStorage.LaneUpVectors[SourceLane.PointsBegin]);
682     Объявляет — const FVector SourceEndSide = FVector::CrossProduct(ZoneStorage.LaneTangentVectors[SourceLane.PointsEnd - 1], ZoneStorage.LaneUpVectors[SourceLane.PointsEnd - 1]);
684     Перебор — for (FLanePointID LaneID : QueryResults)
687       Если (LaneID.Index == LaneIndex)
689         Переходит к следующей итерации — continue;
692       Объявляет — const FZoneLaneData& DestLane = ZoneStorage.Lanes[LaneID.Index];
693       Если (SourceLane.ZoneIndex == DestLane.ZoneIndex && SourceLane.Tags.ContainsAny(DestLane.Tags & BuildSettings.LaneConnectionMask))
697         Объявляет — bool bLinkExists = false;
698         Цикл — for (int32 LinkIndex = Lane.LinksBegin; LinkIndex < ZoneStorage.LaneLinks.Num(); LinkIndex++)
700           Объявляет — const FZoneLaneLinkData& Link = ZoneStorage.LaneLinks[LinkIndex];
701           Если (Link.DestLaneIndex == LaneID.Index)
703             Записывает в bLinkExists значение true
704             Выходит из ближайшего цикла или switch — break;
707         Если (bLinkExists)
709           Переходит к следующей итерации — continue;
712         Объявляет — const FVector& DestStartPosition = ZoneStorage.LanePoints[DestLane.PointsBegin];
713         Объявляет — const FVector& DestEndPosition = ZoneStorage.LanePoints[DestLane.PointsEnd - 1];
717         Если (UE::ZoneGraph::Internal::InRange(FVector::DistSquared(SourceStartPosition, DestStartPosition), ConnectionToleranceSqr, AdjacentRadiusSqr) && UE::ZoneGraph::Internal::InRange(FVector::DistSquared(SourceEndPosition, DestEndPosition), ConnectionToleranceSqr, AdjacentRadiusSqr))
721           Объявляет — const bool bStartIsLeft = FVector::DotProduct(SourceStartSide, DestStartPosition - SourceStartPosition) > 0.0f;
722           Объявляет — const bool bEndIsLeft = FVector::DotProduct(SourceEndSide, DestEndPosition - SourceEndPosition) > 0.0f;
725           Если (bStartIsLeft == bEndIsLeft)
727             Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
728             Записывает в Link.DestLaneIndex значение LaneID.Index
729             Записывает в Link.Type значение EZoneLaneLinkType::Adjacent
730             Вызывает Link.SetFlags(bStartIsLeft ? EZoneLaneLinkFlags::Left : EZoneLaneLinkFlags::Right)
733         Иначе
733           Если (UE::ZoneGraph::Internal::InRange(FVector::DistSquared(SourceStartPosition, DestEndPosition), ConnectionToleranceSqr, AdjacentRadiusSqr) && UE::ZoneGraph::Internal::InRange(FVector::DistSquared(SourceEndPosition, DestStartPosition), ConnectionToleranceSqr, AdjacentRadiusSqr))
737             Объявляет — const bool bStartIsLeft = FVector::DotProduct(SourceStartSide, DestEndPosition - SourceStartPosition) > 0.0f;
738             Объявляет — const bool bEndIsLeft = FVector::DotProduct(SourceEndSide, DestStartPosition - SourceEndPosition) > 0.0f;
741             Если (bStartIsLeft == bEndIsLeft)
743               Объявляет — FZoneLaneLinkData& Link = ZoneStorage.LaneLinks.AddDefaulted_GetRef();
744               Записывает в Link.DestLaneIndex значение LaneID.Index
745               Записывает в Link.Type значение EZoneLaneLinkType::Adjacent
746               Вызывает Link.SetFlags((bStartIsLeft ? EZoneLaneLinkFlags::Left : EZoneLaneLinkFlags::Right) | EZoneLaneLinkFlags::OppositeDirection)
753   Записывает в Lane.LinksEnd значение ZoneStorage.LaneLinks.Num()
```

<a id="sym-796461"></a>

## FZoneGraphBuilder::ConnectLanes::FLanePointID::FLanePointID

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 518 · prototype

```
FZoneGraphBuilder::ConnectLanes::FLanePointID::FLanePointID()
```

Явное объявление · строки 518–518

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796462"></a>

## FZoneGraphBuilder::ConnectLanes::FLanePointID::FLanePointID

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 519 · function

```
FZoneGraphBuilder::ConnectLanes::FLanePointID::FLanePointID(const int32 InIndex,const ELaneExtremity InExtremity)
```

AST · строки 519–519

```
519 Инициализирует — : Index(InIndex), Extremity(InExtremity)
519 Пустое тело функции.
```

<a id="sym-796463"></a>

## FZoneGraphBuilder::QueryHashGrid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphBuilder.cpp, строка 757 · function

```
void FZoneGraphBuilder::QueryHashGrid(const FBox & Bounds,TArray<FZoneGraphBuilderHashGrid2D::ItemIDType> & OutResults)
```

Передаёт управление HashGrid.Query с аргументами Bounds, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 757–760

```
759 Вызывает HashGrid.Query(Bounds, OutResults)
```

<a id="sym-796464"></a>

## AZoneGraphData::AZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 14 · function

```
AZoneGraphData::AZoneGraphData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–32

```
15 Инициализирует — : Super(ObjectInitializer) , bEnableDrawing(true) , RenderingComp(nullptr)
19 Записывает в PrimaryActorTick.bCanEverTick значение false
20 Записывает в bNetLoadOnClient значение true
21 Вызывает SetCanBeDamaged(false)
23 Ветка препроцессора — #if !UE_BUILD_SHIPPING
24   Записывает в RenderingComp значение CreateDefaultSubobject<UZoneGraphRenderingComponent>(TEXT("ZoneGraphRenderingComp"), true)
25   Вызывает RenderingComp->SetVisibility(bEnableDrawing)
26   Записывает в RootComponent значение RenderingComp
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-796465"></a>

## AZoneGraphData::PostLoad

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 78 · function

```
void AZoneGraphData::PostLoad()
```

AST · строки 78–108

```
81 Вызывает Super::PostLoad()
85 Если (ZoneStorage.LaneUpVectors.Num() != ZoneStorage.LanePoints.Num())
87   Вызывает UE_LOGF(LogZoneGraph, Warning, "\'%ls\' Is missing LaneUpVectors, generating default up vectors.", *GetName())
88   Вызывает ZoneStorage.LaneUpVectors.Init(FVector::UpVector, ZoneStorage.LanePoints.Num())
90 Если (ZoneStorage.LaneTangentVectors.Num() != ZoneStorage.LanePoints.Num())
92   Вызывает UE_LOGF(LogZoneGraph, Warning, "\'%ls\' Is missing LaneTangentVectors, generating zero tangents.", *GetName())
93   Вызывает ZoneStorage.LaneTangentVectors.Init(FVector::ZeroVector, ZoneStorage.LanePoints.Num())
95 Если (ZoneStorage.ZoneBVTree.GetNumNodes() == 0 && ZoneStorage.Zones.Num() > 0)
97   Вызывает UE_LOGF(LogZoneGraph, Warning, "\'%ls\' Is missing ZoneBVTree, generating for %d zones...", *GetName(),ZoneStorage.Zones.Num())
99   Объявляет — FAutoScopedDurationTimer Timer;
100   Вызывает Timer.Start()
101   Вызывает ZoneStorage.ZoneBVTree.Build(MakeStridedView(ZoneStorage.Zones, &FZoneData::Bounds))
103   Вызывает UE_LOGF(LogZoneGraph, Warning, "  - Generated in %.2fms", Timer.GetTime() * 1000.0)
106 Объявляет — const bool bSucceeded = RegisterWithSubsystem();
107 Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PostLoad - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796466"></a>

## AZoneGraphData::Destroyed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 110 · function

```
void AZoneGraphData::Destroyed()
```

AST · строки 110–116

```
113 Объявляет — const bool bSucceeded = UnregisterWithSubsystem();
114 Вызывает Super::Destroyed()
115 Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) Destroyed - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796467"></a>

## AZoneGraphData::EndPlay

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 118 · function

```
void AZoneGraphData::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 118–124

```
121 Объявляет — const bool bSucceeded = UnregisterWithSubsystem();
122 Вызывает Super::EndPlay(EndPlayReason)
123 Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) EndPlay - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796468"></a>

## AZoneGraphData::PostActorCreated

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 126 · function

```
void AZoneGraphData::PostActorCreated()
```

AST · строки 126–132

```
129 Вызывает Super::PostActorCreated()
130 Объявляет — const bool bSucceeded = RegisterWithSubsystem();
131 Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PostActorCreated - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796469"></a>

## AZoneGraphData::PreRegisterAllComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 134 · function

```
void AZoneGraphData::PreRegisterAllComponents()
```

AST · строки 134–148

```
136 Вызывает Super::PreRegisterAllComponents()
139 Если (const ULevel* Level = GetLevel())
142   Если (Level->bIsAssociatingLevel)
144     Объявляет — const bool bSucceeded = RegisterWithSubsystem();
145     Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PreRegisterAllComponents - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796470"></a>

## AZoneGraphData::PostUnregisterAllComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 150 · function

```
void AZoneGraphData::PostUnregisterAllComponents()
```

AST · строки 150–164

```
153 Если (const ULevel* Level = GetLevel())
156   Если (Level->bIsDisassociatingLevel)
158     Объявляет — const bool bSucceeded = UnregisterWithSubsystem();
159     Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PostUnregisterAllComponents - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
163 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-796471"></a>

## AZoneGraphData::PostEditUndo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 167 · function

```
void AZoneGraphData::PostEditUndo()
```

AST · строки 167–181

```
169 Вызывает Super::PostEditUndo()
171 Если (IsPendingKillPending())
173   Объявляет — const bool bSucceeded = UnregisterWithSubsystem();
174   Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PostEditUndo/PendingKill - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
176 Иначе
178   Объявляет — const bool bSucceeded = RegisterWithSubsystem();
179   Вызывает UE_LOGF(LogZoneGraph, Verbose, "\'%ls\' (0x%llx) PostEditUndo - %ls", *GetName(), UPTRINT(this), bSucceeded ? TEXT("Succeeded") : TEXT("Failed"))
```

<a id="sym-796472"></a>

## AZoneGraphData::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 183 · function

```
void AZoneGraphData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 183–195

```
185 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
187 Если (PropertyChangedEvent.Property)
189   Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
190   Если (PropName == GET_MEMBER_NAME_CHECKED(AZoneGraphData, bEnableDrawing))
192     Вызывает UpdateDrawing()
```

<a id="sym-796473"></a>

## AZoneGraphData::UpdateDrawing

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 198 · function

```
void AZoneGraphData::UpdateDrawing() const
```

AST · строки 198–210

```
200 Ветка препроцессора — #if !UE_BUILD_SHIPPING
201   Если (RenderingComp)
203     Вызывает RenderingComp->SetVisibility(bEnableDrawing)
204     Если (bEnableDrawing)
206       Вызывает RenderingComp->MarkRenderStateDirty()
```

<a id="sym-796474"></a>

## AZoneGraphData::GetBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 213 · function

```
FBox AZoneGraphData::GetBounds() const
```

AST · строки 213–216

```
215 Возвращает ZoneStorage.Bounds
```

<a id="sym-796475"></a>

## AZoneGraphData::RegisterWithSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 218 · function

```
bool AZoneGraphData::RegisterWithSubsystem()
```

AST · строки 218–230

```
220 Если (!bRegistered && HasAnyFlags(RF_ClassDefaultObject) == false)
222   Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
224     Вызывает ZoneGraph->RegisterZoneGraphData(*this)
225     Вызывает UpdateDrawing()
226     Возвращает true
229 Возвращает false
```

<a id="sym-796476"></a>

## AZoneGraphData::UnregisterWithSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 232 · function

```
bool AZoneGraphData::UnregisterWithSubsystem()
```

AST · строки 232–245

```
234 Если (bRegistered)
236   Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
238     Вызывает ZoneGraph->UnregisterZoneGraphData(*this)
239     Вызывает ZoneStorage.DataHandle.Reset()
240     Вызывает UpdateDrawing()
241     Возвращает true
244 Возвращает false
```

<a id="sym-796477"></a>

## AZoneGraphData::OnRegistered

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 247 · function

```
void AZoneGraphData::OnRegistered(const FZoneGraphDataHandle DataHandle)
```

AST · строки 247–251

```
249 Записывает в ZoneStorage.DataHandle значение DataHandle
250 Записывает в bRegistered значение true
```

<a id="sym-796478"></a>

## AZoneGraphData::OnUnregistered

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphData.cpp, строка 253 · function

```
void AZoneGraphData::OnUnregistered()
```

Выполняет присваивание bRegistered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в bRegistered значение false
```

<a id="sym-796479"></a>

## FZoneGraphModule::StartupModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphModule.cpp, строка 17 · prototype

```
void FZoneGraphModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-796480"></a>

## FZoneGraphModule::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphModule.cpp, строка 18 · prototype

```
void FZoneGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0797.md#sym-796482)

<a id="sym-796481"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphModule.cpp, строка 21 · function

```
IMPLEMENT_MODULE(FZoneGraphModule,ZoneGraph)
```

Границы Ctags · строки 21–28

```
26 Пустое тело функции.
```

<a id="sym-796482"></a>

## FZoneGraphModule::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphModule.cpp, строка 31 · function

```
void FZoneGraphModule::ShutdownModule()
```

AST · строки 31–35

```
32 Пустое тело функции.
```

<a id="sym-796483"></a>

## UE::ZoneGraph::Query::ClosestTimeOnSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 11 · function

```
float UE::ZoneGraph::Query::ClosestTimeOnSegment(const FVector & Point,const FVector & StartPoint,const FVector & EndPoint)
```

AST · строки 11–32

```
13 Объявляет — const FVector Segment = EndPoint - StartPoint;
14 Объявляет — const FVector VectToPoint = Point - StartPoint;
17 Объявляет — const FVector::FReal Dot1 = VectToPoint | Segment;
18 Если (Dot1 <= 0.0)
20   Возвращает 0.0f
24 Объявляет — const FVector::FReal Dot2 = Segment | Segment;
25 Если (Dot2 <= Dot1)
27   Возвращает 1.0f
31 Возвращает FloatCastChecked<float>(Dot1 / Dot2, /* Precision */ 1./128.)
```

<a id="sym-796484"></a>

## UE::ZoneGraph::Query::EnsureLaneHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 34 · function

```
bool UE::ZoneGraph::Query::EnsureLaneHandle(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const char * Function)
```

AST · строки 34–43

```
36 Если (LaneHandle.DataHandle != Storage.DataHandle || LaneHandle.Index >= Storage.Lanes.Num())
38   Вызывает ensureMsgf(false, TEXT("%s: Bad lane handle: index = %d data = %d/%d), expected: index < %d data = %d/%d)"), ANSI_TO_TCHAR(Function), LaneHandle.Index, LaneHandle.DataHandle.Index, LaneHandle.DataHandle.Generation, Storage.Lanes.Num(), Storage.DataHandle.Index, Storage.DataHandle.Generation)
40   Возвращает false
42 Возвращает true
```

<a id="sym-796485"></a>

## UE::ZoneGraph::Query::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 46 · function

```
bool UE::ZoneGraph::Query::GetLaneLength(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,float & OutLength)
```

AST · строки 46–53

```
48 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
50   Возвращает false
52 Возвращает GetLaneLength(Storage, LaneHandle.Index, OutLength)
```

<a id="sym-796486"></a>

## UE::ZoneGraph::Query::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 55 · function

```
bool UE::ZoneGraph::Query::GetLaneLength(const FZoneGraphStorage & Storage,const uint32 LaneIndex,float & OutLength)
```

AST · строки 55–60

```
57 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
58 Записывает в OutLength значение Storage.LanePointProgressions[Lane.PointsEnd - 1]
59 Возвращает true
```

<a id="sym-796487"></a>

## UE::ZoneGraph::Query::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 62 · function

```
bool UE::ZoneGraph::Query::GetLaneWidth(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,float & OutWidth)
```

AST · строки 62–70

```
65 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
67   Возвращает false
69 Возвращает GetLaneWidth(Storage, LaneHandle.Index, OutWidth)
```

<a id="sym-796488"></a>

## UE::ZoneGraph::Query::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 72 · function

```
bool UE::ZoneGraph::Query::GetLaneWidth(const FZoneGraphStorage & Storage,const uint32 LaneIndex,float & OutWidth)
```

AST · строки 72–78

```
75 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
76 Записывает в OutWidth значение Lane.Width
77 Возвращает true
```

<a id="sym-796489"></a>

## UE::ZoneGraph::Query::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 80 · function

```
bool UE::ZoneGraph::Query::GetLaneTags(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle & LaneHandle,FZoneGraphTagMask & OutTags)
```

AST · строки 80–87

```
82 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
84   Возвращает false
86 Возвращает GetLaneTags(Storage, LaneHandle.Index, OutTags)
```

<a id="sym-796490"></a>

## UE::ZoneGraph::Query::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 89 · function

```
bool UE::ZoneGraph::Query::GetLaneTags(const FZoneGraphStorage & Storage,const uint32 LaneIndex,FZoneGraphTagMask & OutTags)
```

AST · строки 89–94

```
91 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
92 Записывает в OutTags значение Lane.Tags
93 Возвращает true
```

<a id="sym-796491"></a>

## UE::ZoneGraph::Query::LinkMatches

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 96 · function

```
bool UE::ZoneGraph::Query::LinkMatches(const FZoneLaneLinkData & Link,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags)
```

AST · строки 96–108

```
98 Если ((Link.Type & Types) != EZoneLaneLinkType::None)
101   Если (Link.Type == EZoneLaneLinkType::Adjacent)
103     Возвращает Link.HasFlags(IncludeFlags) && !Link.HasFlags(ExcludeFlags)
105   Возвращает true
107 Возвращает false
```

<a id="sym-796492"></a>

## UE::ZoneGraph::Query::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 110 · function

```
bool UE::ZoneGraph::Query::GetLinkedLanes(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes)
```

AST · строки 110–126

```
112 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
113 Вызывает OutLinkedLanes.Reset()
115 Цикл — for (int32 i = Lane.LinksBegin; i < Lane.LinksEnd; i++)
117   Объявляет — const FZoneLaneLinkData& Link = Storage.LaneLinks[i];
118   Если (LinkMatches(Link, Types, IncludeFlags, ExcludeFlags))
120     Объявляет — const FZoneGraphLaneHandle DestLaneHandle(Link.DestLaneIndex, Storage.DataHandle);
121     Вызывает OutLinkedLanes.Emplace(DestLaneHandle, Link.Type, (EZoneLaneLinkFlags)Link.Flags)
125 Возвращает true
```

<a id="sym-796493"></a>

## UE::ZoneGraph::Query::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 128 · function

```
bool UE::ZoneGraph::Query::GetLinkedLanes(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes)
```

AST · строки 128–135

```
130 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
132   Возвращает false
134 Возвращает GetLinkedLanes(Storage, LaneHandle.Index, Types, IncludeFlags, ExcludeFlags, OutLinkedLanes)
```

<a id="sym-796494"></a>

## UE::ZoneGraph::Query::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 138 · function

```
bool UE::ZoneGraph::Query::GetFirstLinkedLane(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane)
```

AST · строки 138–156

```
140 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
141 Вызывает OutLinkedLane.Reset()
143 Цикл — for (int32 i = Lane.LinksBegin; i < Lane.LinksEnd; i++)
145   Объявляет — const FZoneLaneLinkData& Link = Storage.LaneLinks[i];
146   Если (LinkMatches(Link, Types, IncludeFlags, ExcludeFlags))
148     Записывает в OutLinkedLane.DestLane значение FZoneGraphLaneHandle(Link.DestLaneIndex, Storage.DataHandle)
149     Записывает в OutLinkedLane.Type значение Link.Type
150     Записывает в OutLinkedLane.Flags значение Link.Flags
151     Выходит из ближайшего цикла или switch — break;
155 Возвращает true
```

<a id="sym-796495"></a>

## UE::ZoneGraph::Query::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 158 · function

```
bool UE::ZoneGraph::Query::GetFirstLinkedLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane)
```

AST · строки 158–165

```
160 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
162   Возвращает false
164 Возвращает GetFirstLinkedLane(Storage, LaneHandle.Index, Types, IncludeFlags, ExcludeFlags, OutLinkedLane)
```

<a id="sym-796496"></a>

## UE::ZoneGraph::Query::AdvanceLaneLocationInternal

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 167 · function

```
bool UE::ZoneGraph::Query::AdvanceLaneLocationInternal(const FZoneGraphStorage & Storage,const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,FZoneGraphLaneLocation & OutLaneLocation,TArray<FZoneGraphLaneLocation> * OutAllLaneLocations=nullptr)
```

AST · строки 167–229

```
169 Если (!EnsureLaneHandle(Storage, InLaneLocation.LaneHandle, __FUNCTION__))
171   Возвращает false
174 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[InLaneLocation.LaneHandle.Index];
175 Объявляет — const int32 NumLanePoints = Lane.PointsEnd - Lane.PointsBegin;
176 Вызывает check(NumLanePoints >= 2)
178 Объявляет — int32 CurrentSegment = InLaneLocation.LaneSegment;
179 Вызывает check(CurrentSegment < Storage.LanePoints.Num())
182 Объявляет — float AdvancedDistance = InLaneLocation.DistanceAlongLane + FMath::Max(0.0f, AdvanceDistance);
184 Объявляет — float d = Storage.LanePointProgressions[CurrentSegment];
187 Цикл с условием — while (CurrentSegment < (Lane.PointsEnd - 2))
189   Объявляет — const float SegEndDistance = Storage.LanePointProgressions[CurrentSegment + 1];
190   Если (AdvancedDistance < SegEndDistance)
192     Выходит из ближайшего цикла или switch — break;
194   Операция — CurrentSegment++
196   Если (OutAllLaneLocations != nullptr)
198     Объявляет — FZoneGraphLaneLocation& LaneLocation = (*OutAllLaneLocations).AddDefaulted_GetRef();
199     Записывает в LaneLocation.LaneHandle значение InLaneLocation.LaneHandle
200     Записывает в LaneLocation.DistanceAlongLane значение SegEndDistance
201     Записывает в LaneLocation.LaneSegment значение CurrentSegment
202     Записывает в LaneLocation.Position значение Storage.LanePoints[CurrentSegment]
203     Записывает в LaneLocation.Direction значение (Storage.LanePoints[CurrentSegment+1] - Storage.LanePoints[CurrentSegment]).GetSafeNormal()
204     Записывает в LaneLocation.Tangent значение Storage.LaneTangentVectors[CurrentSegment]
205     Записывает в LaneLocation.Up значение Storage.LaneUpVectors[CurrentSegment]
209 Записывает в AdvancedDistance значение FMath::Min(AdvancedDistance, Storage.LanePointProgressions[CurrentSegment + 1])
212 Объявляет — const float SegLength = Storage.LanePointProgressions[CurrentSegment + 1] - Storage.LanePointProgressions[CurrentSegment];
213 Объявляет — const float InvSegLength = SegLength > KINDA_SMALL_NUMBER ? 1.0f / SegLength : 0.0f;
214 Объявляет — const float t = FMath::Clamp((AdvancedDistance - Storage.LanePointProgressions[CurrentSegment]) * InvSegLength, 0.0f, 1.0f);
216 Записывает в OutLaneLocation.LaneHandle значение InLaneLocation.LaneHandle
217 Записывает в OutLaneLocation.DistanceAlongLane значение AdvancedDistance
218 Записывает в OutLaneLocation.LaneSegment значение CurrentSegment
219 Записывает в OutLaneLocation.Position значение FMath::Lerp(Storage.LanePoints[CurrentSegment], Storage.LanePoints[CurrentSegment + 1], t)
220 Записывает в OutLaneLocation.Direction значение (Storage.LanePoints[CurrentSegment + 1] - Storage.LanePoints[CurrentSegment]).GetSafeNormal()
221 Записывает в OutLaneLocation.Tangent значение FMath::Lerp(Storage.LaneTangentVectors[CurrentSegment], Storage.LaneTangentVectors[CurrentSegment + 1], t).GetSafeNormal()
222 Записывает в OutLaneLocation.Up значение FMath::Lerp(Storage.LaneUpVectors[CurrentSegment], Storage.LaneUpVectors[CurrentSegment + 1], t).GetSafeNormal()
224 Если (OutAllLaneLocations != nullptr)
226   Вызывает (*OutAllLaneLocations).Add(OutLaneLocation)
228 Возвращает true
```

<a id="sym-796497"></a>

## UE::ZoneGraph::Query::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 231 · function

```
bool UE::ZoneGraph::Query::AdvanceLaneLocation(const FZoneGraphStorage & Storage,const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,FZoneGraphLaneLocation & OutLaneLocation)
```

Возвращает результат AdvanceLaneLocationInternal с аргументами Storage, InLaneLocation, AdvanceDistance, OutLaneLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает AdvanceLaneLocationInternal(Storage, InLaneLocation, AdvanceDistance, OutLaneLocation)
```

<a id="sym-796498"></a>

## UE::ZoneGraph::Query::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 236 · function

```
bool UE::ZoneGraph::Query::AdvanceLaneLocation(const FZoneGraphStorage & Storage,const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,TArray<FZoneGraphLaneLocation> & OutLaneLocations)
```

AST · строки 236–240

```
238 Объявляет — FZoneGraphLaneLocation DummyLocation;
239 Возвращает AdvanceLaneLocationInternal(Storage, InLaneLocation, AdvanceDistance, DummyLocation, &OutLaneLocations)
```

<a id="sym-796499"></a>

## UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 242 · function

```
bool UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Distance,int32 & OutSegmentIndex)
```

AST · строки 242–249

```
244 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
246   Возвращает false
248 Возвращает CalculateLaneSegmentIndexAtDistance(Storage, LaneHandle.Index, Distance, OutSegmentIndex)
```

<a id="sym-796500"></a>

## UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 251 · function

```
bool UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Distance,int32 & OutSegmentIndex)
```

AST · строки 251–278

```
253 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
254 Объявляет — const int32 NumLanePoints = Lane.PointsEnd - Lane.PointsBegin;
255 Вызывает check(NumLanePoints >= 2)
258 Если (Distance <= Storage.LanePointProgressions[Lane.PointsBegin])
261   Записывает в OutSegmentIndex значение Lane.PointsBegin
263 Иначе
263   Если (Distance >= Storage.LanePointProgressions[Lane.PointsEnd - 1])
266     Записывает в OutSegmentIndex значение Lane.PointsEnd - 2
268   Иначе
271     Объявляет — TArrayView<const float> LanePointProgressionsView(&Storage.LanePointProgressions[Lane.PointsBegin], NumLanePoints);
274     Записывает в OutSegmentIndex значение FMath::Clamp(Algo::UpperBound(LanePointProgressionsView, Distance) - 1, 0, NumLanePoints - 2) + Lane.PointsBegin
277 Возвращает true
```

<a id="sym-796501"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 280 · function

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Ratio,FZoneGraphLaneLocation & OutLaneLocation)
```

AST · строки 280–287

```
282 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
284   Возвращает false
286 Возвращает CalculateLocationAlongLaneFromRatio(Storage, LaneHandle.Index, Ratio, OutLaneLocation)
```

<a id="sym-796502"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 289 · function

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Ratio,FZoneGraphLaneLocation & OutLaneLocation)
```

AST · строки 289–299

```
291 Объявляет — const float ValidRatio = ensureMsgf(Ratio >= 0.0f && Ratio <= 1.0f, TEXT("Ratio must be in range [0..1]")) ? Ratio : FMath::Clamp(Ratio, 0.f, 1.0f);
292 Объявляет — float LaneLength = 0.0f;
293 Если (!GetLaneLength(Storage, LaneIndex, LaneLength))
295   Возвращает false
298 Возвращает CalculateLocationAlongLane(Storage, LaneIndex, LaneLength * ValidRatio, OutLaneLocation)
```

<a id="sym-796503"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 301 · function

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Distance,FZoneGraphLaneLocation & OutLaneLocation)
```

AST · строки 301–308

```
303 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
305   Возвращает false
307 Возвращает CalculateLocationAlongLane(Storage, LaneHandle.Index, Distance, OutLaneLocation)
```

<a id="sym-796504"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 310 · function

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLane(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Distance,FZoneGraphLaneLocation & OutLaneLocation)
```

AST · строки 310–366

```
312 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
313 Объявляет — const int32 NumLanePoints = Lane.PointsEnd - Lane.PointsBegin;
314 Вызывает check(NumLanePoints >= 2)
317 Объявляет — float t = 0.0f;
318 Объявляет — float ClampedDistance = Distance;
319 Объявляет — int32 SegStart = 0, SegEnd = 1;
320 Если (Distance <= Storage.LanePointProgressions[Lane.PointsBegin])
323   Записывает в SegStart значение Lane.PointsBegin
324   Записывает в SegEnd значение Lane.PointsBegin + 1
325   Записывает в t значение 0.0f
326   Записывает в ClampedDistance значение 0.0f
328 Иначе
328   Если (Distance >= Storage.LanePointProgressions[Lane.PointsEnd - 1])
331     Записывает в SegStart значение Lane.PointsEnd - 2
332     Записывает в SegEnd значение Lane.PointsEnd - 1
333     Записывает в t значение 1.0f
334     Записывает в ClampedDistance значение Storage.LanePointProgressions[Lane.PointsEnd - 1]
336   Иначе
338     Если (NumLanePoints == 2)
340       Записывает в SegStart значение Lane.PointsBegin
341       Записывает в SegEnd значение Lane.PointsBegin + 1
343     Иначе
346       Объявляет — TArrayView<const float> LanePointProgressionsView(&Storage.LanePointProgressions[Lane.PointsBegin], NumLanePoints);
349       Записывает в SegStart значение FMath::Clamp(Algo::UpperBound(LanePointProgressionsView, Distance) - 1, 0, NumLanePoints - 2) + Lane.PointsBegin
350       Записывает в SegEnd значение SegStart + 1
352     Объявляет — const float SegLength = Storage.LanePointProgressions[SegEnd] - Storage.LanePointProgressions[SegStart];
353     Объявляет — const float InvSegLength = SegLength > KINDA_SMALL_NUMBER ? 1.0f / SegLength : 0.0f;
354     Записывает в t значение FMath::Clamp((Distance - Storage.LanePointProgressions[SegStart]) * InvSegLength, 0.0f, 1.0f)
357 Записывает в OutLaneLocation.LaneHandle значение FZoneGraphLaneHandle(LaneIndex, Storage.DataHandle)
358 Записывает в OutLaneLocation.DistanceAlongLane значение ClampedDistance
359 Записывает в OutLaneLocation.LaneSegment значение SegStart
360 Записывает в OutLaneLocation.Position значение FMath::Lerp(Storage.LanePoints[SegStart], Storage.LanePoints[SegEnd], t)
361 Записывает в OutLaneLocation.Direction значение (Storage.LanePoints[SegEnd] - Storage.LanePoints[SegStart]).GetSafeNormal()
362 Записывает в OutLaneLocation.Tangent значение FMath::Lerp(Storage.LaneTangentVectors[SegStart], Storage.LaneTangentVectors[SegEnd], t).GetSafeNormal()
363 Записывает в OutLaneLocation.Up значение FMath::Lerp(Storage.LaneUpVectors[SegStart], Storage.LaneUpVectors[SegEnd], t).GetSafeNormal()
365 Возвращает true
```

<a id="sym-796505"></a>

## UE::ZoneGraph::Query::FindNearestLocationOnLaneInternal

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 368 · function

```
bool UE::ZoneGraph::Query::FindNearestLocationOnLaneInternal(const FZoneGraphStorage & Storage,const int32 LaneIndex,const FVector & Center,const float RangeSqr,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

AST · строки 368–414

```
370 Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
372 Объявляет — float NearestDistanceSqr = RangeSqr;
373 Объявляет — int32 NearestLaneSegment = 0;
374 Объявляет — float NearestLaneSegmentT = 0.0f;
375 Объявляет — FVector NearestLanePosition(ForceInitToZero);
376 Объявляет — bool bResult = false;
378 Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++)
380   Объявляет — const FVector& SegStart = Storage.LanePoints[i];
381   Объявляет — const FVector& SegEnd = Storage.LanePoints[i + 1];
382   Объявляет — const float SegT = ClosestTimeOnSegment(Center, SegStart, SegEnd);
383   Объявляет — const FVector ClosestPt = FMath::Lerp(SegStart, SegEnd, SegT);
384   Объявляет — const float DistSqr = FVector::DistSquared(Center, ClosestPt);
385   Если (DistSqr < NearestDistanceSqr)
387     Записывает в NearestDistanceSqr значение DistSqr
388     Записывает в NearestLaneSegment значение i
389     Записывает в NearestLaneSegmentT значение SegT
390     Записывает в NearestLanePosition значение ClosestPt
391     Записывает в bResult значение true
395 Если (bResult)
397   Записывает в OutLaneLocation.LaneHandle.DataHandle значение Storage.DataHandle
398   Записывает в OutLaneLocation.LaneHandle.Index значение LaneIndex
399   Записывает в OutLaneLocation.LaneSegment значение NearestLaneSegment
400   Записывает в OutLaneLocation.DistanceAlongLane значение FMath::Lerp(Storage.LanePointProgressions[NearestLaneSegment], Storage.LanePointProgressions[NearestLaneSegment + 1], NearestLaneSegmentT)
401   Записывает в OutLaneLocation.Position значение NearestLanePosition
402   Записывает в OutLaneLocation.Direction значение (Storage.LanePoints[NearestLaneSegment + 1] - Storage.LanePoints[NearestLaneSegment]).GetSafeNormal()
403   Записывает в OutLaneLocation.Tangent значение FMath::Lerp(Storage.LaneTangentVectors[NearestLaneSegment], Storage.LaneTangentVectors[NearestLaneSegment + 1], NearestLaneSegmentT).GetSafeNormal()
404   Записывает в OutLaneLocation.Up значение FMath::Lerp(Storage.LaneUpVectors[NearestLaneSegment], Storage.LaneUpVectors[NearestLaneSegment + 1], NearestLaneSegmentT).GetSafeNormal()
405   Записывает в OutDistanceSqr значение NearestDistanceSqr
407 Иначе
409   Вызывает OutLaneLocation.Reset()
410   Записывает в OutDistanceSqr значение 0.0f
413 Возвращает bResult
```

<a id="sym-796506"></a>

## UE::ZoneGraph::Query::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 417 · function

```
bool UE::ZoneGraph::Query::FindNearestLocationOnLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const FBox & Bounds,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

AST · строки 417–438

```
419 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
421   Возвращает false
424 Если (!FindNearestLocationOnLaneInternal(Storage, LaneHandle.Index, Bounds.GetCenter(), Bounds.GetExtent().SizeSquared(), OutLaneLocation, OutDistanceSqr))
426   Возвращает false
430 Если (!Bounds.IsInside(OutLaneLocation.Position))
432   Вызывает OutLaneLocation.Reset()
433   Записывает в OutDistanceSqr значение 0.0f
434   Возвращает false
437 Возвращает true
```

<a id="sym-796507"></a>

## UE::ZoneGraph::Query::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 440 · function

```
bool UE::ZoneGraph::Query::FindNearestLocationOnLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const FVector & Center,const float Range,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

AST · строки 440–448

```
442 Если (!EnsureLaneHandle(Storage, LaneHandle, __FUNCTION__))
444   Возвращает false
447 Возвращает FindNearestLocationOnLaneInternal(Storage, LaneHandle.Index, Center, FMath::Square(Range), OutLaneLocation, OutDistanceSqr)
```

<a id="sym-796508"></a>

## UE::ZoneGraph::Query::FindNearestLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 450 · function

```
bool UE::ZoneGraph::Query::FindNearestLane(const FZoneGraphStorage & Storage,const FBox & Bounds,const FZoneGraphTagFilter TagFilter,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

AST · строки 450–518

```
452 Операция — struct FQueryResult { float NearestDistanceSqr = 0.0f; int32 NearestLaneIdx = 0; int32 NearestLaneSegment = 0; float NearestLaneSegmentT = 0; FVector NearestLanePosition = FVector::ZeroVector; bool bValid = false; }
462 Объявляет — FQueryResult Result;
463 Записывает в Result.NearestDistanceSqr значение Bounds.GetExtent().SizeSquared()
465 Объявляет — FVector Center(Bounds.GetCenter());
467 Вызывает Storage.ZoneBVTree.Query(Bounds, [&Storage, &Bounds, &TagFilter, &Center, &Result](const FZoneGraphBVNode& Node) { const FZoneData& Zone = Storage.Zones[Node.Index]; for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++) { const FZoneLaneData& Lane = Storage.Lanes[LaneIdx]; if (TagFilter.Pass(Lane.Tags)) { for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++) { const FVector& SegStart = Storage.LanePoints[i]; const FVector& SegEnd = Storage.LanePoints[i + 1]; const float SegT = ClosestTimeOnSegment(Center, SegStart, SegEnd); const FVector ClosestPt = FMath::Lerp(SegStart, SegEnd, SegT); if (Bounds.IsInside(ClosestPt)) { const float DistSqr = FVector::DistSquared(Center, ClosestPt); if (DistSqr < Result.NearestDistanceSqr) { Result.NearestDistanceSqr = DistSqr; Result.NearestLaneIdx = LaneIdx; Result.NearestLaneSegment = i; Result.NearestLaneSegmentT = SegT; Result.NearestLanePosition = ClosestPt; Result.bValid = true; } } } } } })
499 Если (Result.bValid)
501   Записывает в OutLaneLocation.LaneHandle.DataHandle значение Storage.DataHandle
502   Записывает в OutLaneLocation.LaneHandle.Index значение uint32(Result.NearestLaneIdx)
503   Записывает в OutLaneLocation.LaneSegment значение Result.NearestLaneSegment
504   Записывает в OutLaneLocation.DistanceAlongLane значение FMath::Lerp(Storage.LanePointProgressions[Result.NearestLaneSegment], Storage.LanePointProgressions[Result.NearestLaneSegment + 1], Result.NearestLaneSegmentT)
505   Записывает в OutLaneLocation.Position значение Result.NearestLanePosition
506   Записывает в OutLaneLocation.Direction значение (Storage.LanePoints[Result.NearestLaneSegment + 1] - Storage.LanePoints[Result.NearestLaneSegment]).GetSafeNormal()
507   Записывает в OutLaneLocation.Tangent значение FMath::Lerp(Storage.LaneTangentVectors[Result.NearestLaneSegment], Storage.LaneTangentVectors[Result.NearestLaneSegment + 1], Result.NearestLaneSegmentT).GetSafeNormal()
508   Записывает в OutLaneLocation.Up значение FMath::Lerp(Storage.LaneUpVectors[Result.NearestLaneSegment], Storage.LaneUpVectors[Result.NearestLaneSegment + 1], Result.NearestLaneSegmentT).GetSafeNormal()
509   Записывает в OutDistanceSqr значение Result.NearestDistanceSqr
511 Иначе
513   Вызывает OutLaneLocation.Reset()
514   Записывает в OutDistanceSqr значение 0.0f
517 Возвращает Result.bValid
```

<a id="sym-796509"></a>

## UE::ZoneGraph::Query::FindNearestLane::__anon08472f420102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 468 · function

```
UE::ZoneGraph::Query::FindNearestLane::__anon08472f420102(const FZoneGraphBVNode& Node)
```

Лямбда AST · строки 468–497

```
467 Захват лямбды — [&Storage, &Bounds, &TagFilter, &Center, &Result]
469 Объявляет — const FZoneData& Zone = Storage.Zones[Node.Index];
470 Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
472   Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIdx];
473   Если (TagFilter.Pass(Lane.Tags))
475     Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++)
477       Объявляет — const FVector& SegStart = Storage.LanePoints[i];
478       Объявляет — const FVector& SegEnd = Storage.LanePoints[i + 1];
479       Объявляет — const float SegT = ClosestTimeOnSegment(Center, SegStart, SegEnd);
480       Объявляет — const FVector ClosestPt = FMath::Lerp(SegStart, SegEnd, SegT);
481       Если (Bounds.IsInside(ClosestPt))
483         Объявляет — const float DistSqr = FVector::DistSquared(Center, ClosestPt);
484         Если (DistSqr < Result.NearestDistanceSqr)
486           Записывает в Result.NearestDistanceSqr значение DistSqr
487           Записывает в Result.NearestLaneIdx значение LaneIdx
488           Записывает в Result.NearestLaneSegment значение i
489           Записывает в Result.NearestLaneSegmentT значение SegT
490           Записывает в Result.NearestLanePosition значение ClosestPt
491           Записывает в Result.bValid значение true
```

<a id="sym-796510"></a>

## UE::ZoneGraph::Query::FindOverlappingLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 520 · function

```
bool UE::ZoneGraph::Query::FindOverlappingLanes(const FZoneGraphStorage & Storage,const FBox & Bounds,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneHandle> & OutLanes)
```

AST · строки 520–546

```
522 Вызывает Storage.ZoneBVTree.Query(Bounds, [&Storage, &Bounds, &OutLanes, &TagFilter](const FZoneGraphBVNode& Node) { const FZoneData& Zone = Storage.Zones[Node.Index]; for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++) { const FZoneLaneData& Lane = Storage.Lanes[LaneIdx]; if (TagFilter.Pass(Lane.Tags)) { for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++) { const FVector& SegStart = Storage.LanePoints[i]; const FVector& SegEnd = Storage.LanePoints[i + 1]; if (FMath::LineBoxIntersection(Bounds, SegStart, SegEnd, SegEnd - SegStart)) { OutLanes.Emplace(uint32(LaneIdx), Storage.DataHandle); break; } } } } })
545 Возвращает OutLanes.Num() > 0
```

<a id="sym-796511"></a>

## UE::ZoneGraph::Query::FindOverlappingLanes::__anon08472f420202

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 523 · function

```
UE::ZoneGraph::Query::FindOverlappingLanes::__anon08472f420202(const FZoneGraphBVNode& Node)
```

Лямбда AST · строки 523–543

```
522 Захват лямбды — [&Storage, &Bounds, &OutLanes, &TagFilter]
524 Объявляет — const FZoneData& Zone = Storage.Zones[Node.Index];
526 Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
528   Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIdx];
529   Если (TagFilter.Pass(Lane.Tags))
531     Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++)
533       Объявляет — const FVector& SegStart = Storage.LanePoints[i];
534       Объявляет — const FVector& SegEnd = Storage.LanePoints[i + 1];
535       Если (FMath::LineBoxIntersection(Bounds, SegStart, SegEnd, SegEnd - SegStart))
537         Вызывает OutLanes.Emplace(uint32(LaneIdx), Storage.DataHandle)
538         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-796512"></a>

## UE::ZoneGraph::Query::FindLaneOverlaps

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 548 · function

```
bool UE::ZoneGraph::Query::FindLaneOverlaps(const FZoneGraphStorage & Storage,const FVector & Center,const float Radius,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneSection> & OutLaneSections)
```

AST · строки 548–591

```
550 Объявляет — FBox Bounds(Center, Center);
551 Записывает в Bounds значение Bounds.ExpandBy(Radius)
553 Вызывает Storage.ZoneBVTree.Query(Bounds, [&Storage, Center, Radius, &OutLaneSections, &TagFilter](const FZoneGraphBVNode& Node) { const FZoneData& Zone = Storage.Zones[Node.Index]; for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++) { const FZoneLaneData& Lane = Storage.Lanes[LaneIdx]; if (TagFilter.Pass(Lane.Tags)) { for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++) { const FVector& SegStart = Storage.LanePoints[i]; const FVector& SegEnd = Storage.LanePoints[i + 1]; const float SegT = ClosestTimeOnSegment(Center, SegStart, SegEnd); const FVector ClosestPt = FMath::Lerp(SegStart, SegEnd, SegT); const float DistToSegSq = FVector::DistSquared(Center, ClosestPt); const float HalfWidth = 0.5f*Lane.Width; // Check if the radius fully overlaps the lane width (computed as a lane radius). if (Radius > HalfWidth && DistToSegSq < FMath::Square(Radius - HalfWidth)) { FZoneGraphLaneSection& Section = OutLaneSections.Emplace_GetRef(); Section.LaneHandle = FZoneGraphLaneHandle(uint32(LaneIdx), Storage.DataHandle); // Approximate the section size using the full radius. const float DistAlongLane = FMath::Lerp(Storage.LanePointProgressions[i], Storage.LanePointProgressions[i + 1], SegT); Section.StartDistanceAlongLane = FMath::Max(0.f, DistAlongLane - Radius); Section.EndDistanceAlongLane = FMath::Min(DistAlongLane + Radius, Storage.LanePointProgressions[Lane.GetLastPoint()]); break; } } } } })
590 Возвращает OutLaneSections.Num() > 0
```

<a id="sym-796513"></a>

## UE::ZoneGraph::Query::FindLaneOverlaps::__anon08472f420302

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphQuery.cpp, строка 554 · function

```
UE::ZoneGraph::Query::FindLaneOverlaps::__anon08472f420302(const FZoneGraphBVNode& Node)
```

Лямбда AST · строки 554–588

```
553 Захват лямбды — [&Storage, Center, Radius, &OutLaneSections, &TagFilter]
555 Объявляет — const FZoneData& Zone = Storage.Zones[Node.Index];
557 Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
559   Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIdx];
560   Если (TagFilter.Pass(Lane.Tags))
562     Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++)
564       Объявляет — const FVector& SegStart = Storage.LanePoints[i];
565       Объявляет — const FVector& SegEnd = Storage.LanePoints[i + 1];
567       Объявляет — const float SegT = ClosestTimeOnSegment(Center, SegStart, SegEnd);
568       Объявляет — const FVector ClosestPt = FMath::Lerp(SegStart, SegEnd, SegT);
569       Объявляет — const float DistToSegSq = FVector::DistSquared(Center, ClosestPt);
570       Объявляет — const float HalfWidth = 0.5f*Lane.Width;
573       Если (Radius > HalfWidth && DistToSegSq < FMath::Square(Radius - HalfWidth))
575         Объявляет — FZoneGraphLaneSection& Section = OutLaneSections.Emplace_GetRef();
576         Записывает в Section.LaneHandle значение FZoneGraphLaneHandle(uint32(LaneIdx), Storage.DataHandle)
579         Объявляет — const float DistAlongLane = FMath::Lerp(Storage.LanePointProgressions[i], Storage.LanePointProgressions[i + 1], SegT);
580         Записывает в Section.StartDistanceAlongLane значение FMath::Max(0.f, DistAlongLane - Radius)
581         Записывает в Section.EndDistanceAlongLane значение FMath::Min(DistAlongLane + Radius, Storage.LanePointProgressions[Lane.GetLastPoint()])
583         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-796514"></a>

## FZoneGraphSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 46 · function

```
SIZE_T FZoneGraphSceneProxy::GetTypeHash() const
```

AST · строки 46–50

```
48 Объявляет — static size_t UniquePointer;
49 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-796515"></a>

## FZoneGraphSceneProxy::FZoneGraphSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 52 · function

```
FZoneGraphSceneProxy::FZoneGraphSceneProxy(const UPrimitiveComponent & InComponent,const AZoneGraphData & ZoneGraph)
```

AST · строки 52–60

```
53 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
55 Записывает в DrawType значение EDrawType::SolidAndWireMeshes
57 Записывает в WeakRenderingComponent значение MakeWeakObjectPtr(const_cast<UZoneGraphRenderingComponent*>(Cast<UZoneGraphRenderingComponent>(&InComponent)))
58 Записывает в bSkipDistanceCheck значение GIsEditor && (GEngine->GetDebugLocalPlayer() == nullptr)
```

<a id="sym-796516"></a>

## FZoneGraphSceneProxy::~FZoneGraphSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 62 · function

```
FZoneGraphSceneProxy::~FZoneGraphSceneProxy()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-796517"></a>

## FZoneGraphSceneProxy::GetDynamicMeshElements

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 66 · function

```
void FZoneGraphSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 66–138

```
68 Вызывает FDebugRenderSceneProxy::GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector)
70 Объявляет — UZoneGraphRenderingComponent* RenderingComp = WeakRenderingComponent.Get();
71 Объявляет — const AZoneGraphData* ZoneGraphData = RenderingComp ? Cast<AZoneGraphData>(RenderingComp->GetOwner()) : nullptr;
72 Если (!ZoneGraphData)
74   Завершает вызов без значения
77 Объявляет — FScopeLock RegistrationLock(&(ZoneGraphData->GetStorageLock()));
78 Объявляет — const FZoneGraphStorage& ZoneStorage = ZoneGraphData->GetStorage();
80 Объявляет — static const float DepthBias = 0.0001f;
81 Объявляет — static const float LaneLineThickness = 2.0f;
82 Объявляет — static const float BoundaryLineThickness = 0.0f;
84 Объявляет — const FDrawDistances Distances = GetDrawDistances(GetMinDrawDistance(), GetMaxDrawDistance());
85 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
87   Если (VisibilityMap & (1 << ViewIndex))
89     Объявляет — const FSceneView* View = Views[ViewIndex];
90     Если (!ShouldRenderZoneGraph(*View))
92       Переходит к следующей итерации — continue;
94     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
96     Объявляет — const FVector Origin = View->ViewMatrices.GetViewOrigin();
98     Цикл — for (int i = 0; i < ZoneStorage.Zones.Num(); i++)
100       Объявляет — const FZoneData& Zone = ZoneStorage.Zones[i];
101       Объявляет — const FZoneVisibility DrawInfo = CalculateZoneVisibility(Distances, Origin, Zone.Bounds.GetCenter());
103       Если (!DrawInfo.bVisible)
105         Переходит к следующей итерации — continue;
109       Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(ZoneStorage, i, PDI, FMatrix::Identity, BoundaryLineThickness, DepthBias, DrawInfo.Alpha)
111       Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(ZoneStorage, i, PDI, FMatrix::Identity, LaneLineThickness, DepthBias, DrawInfo.Alpha, DrawInfo.bDetailsVisible)
114     Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
115       Если (UE::ZoneGraph::Debug::bDisplayZoneBVTree)
117         Объявляет — const FColor NodeColor(64,64,64);
118         Объявляет — const FColor LeafNodeColor(255,64,0);
120         Объявляет — const FVector ViewExt(FMath::Sqrt(Distances.MaxDrawDistanceSqr));
121         Объявляет — FZoneGraphBVNode ViewBounds = ZoneStorage.ZoneBVTree.CalcNodeBounds(FBox(Origin - ViewExt, Origin + ViewExt));
123         Объявляет — TConstArrayView<FZoneGraphBVNode> Nodes = ZoneStorage.ZoneBVTree.GetNodes();
124         Перебор — for (const FZoneGraphBVNode& Node : Nodes)
126           Если (ViewBounds.DoesOverlap(Node))
128             Объявляет — const FColor Color = Node.Index >= 0 ? LeafNodeColor : NodeColor;
129             Объявляет — const float Thickness = Node.Index >= 0 ? 2.0f : 1.0f;
130             Объявляет — const FBox NodeWorldBounds = ZoneStorage.ZoneBVTree.CalcWorldBounds(Node);
131             Вызывает DrawWireBox(PDI, NodeWorldBounds, Color, SDPG_World, Thickness, 0, /*bScreenSpace*/true)
```

<a id="sym-796518"></a>

## FZoneGraphSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 140 · function

```
FPrimitiveViewRelevance FZoneGraphSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 140–149

```
142 Объявляет — const bool bVisible = !!View->Family->EngineShowFlags.Navigation;
143 Объявляет — FPrimitiveViewRelevance Result;
144 Записывает в Result.bDrawRelevance значение bVisible && IsShown(View)
145 Записывает в Result.bDynamicRelevance значение true
147 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = bVisible && IsShown(View)
148 Возвращает Result
```

<a id="sym-796519"></a>

## FZoneGraphSceneProxy::GetDrawDistances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 151 · function

```
FZoneGraphSceneProxy::FDrawDistances FZoneGraphSceneProxy::GetDrawDistances(const float MinDrawDistance,const float MaxDrawDistance)
```

AST · строки 151–168

```
153 Объявляет — float ShapeMaxDrawDistance = 0.5f;
154 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
156   Записывает в ShapeMaxDrawDistance значение ZoneGraphSettings->GetShapeMaxDrawDistance()
159 Объявляет — const float CombinedMaxDrawDistance = FMath::Min(ShapeMaxDrawDistance, MaxDrawDistance);
161 Объявляет — FDrawDistances Distances;
162 Записывает в Distances.MinDrawDistanceSqr значение FMath::Square(MinDrawDistance)
163 Записывает в Distances.MaxDrawDistanceSqr значение FMath::Square(CombinedMaxDrawDistance)
164 Записывает в Distances.FadeDrawDistanceSqr значение FMath::Square(CombinedMaxDrawDistance * 0.9f)
165 Записывает в Distances.DetailDrawDistanceSqr значение FMath::Square(CombinedMaxDrawDistance * 0.5f)
167 Возвращает Distances
```

<a id="sym-796520"></a>

## FZoneGraphSceneProxy::CalculateZoneVisibility

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 170 · function

```
FZoneGraphSceneProxy::FZoneVisibility FZoneGraphSceneProxy::CalculateZoneVisibility(const FZoneGraphSceneProxy::FDrawDistances & Distances,const FVector Origin,const FVector Position)
```

AST · строки 170–188

```
172 Объявляет — FZoneVisibility DrawInfo;
175 Объявляет — const float DistanceSqr = FVector::DistSquared(Position, Origin);
176 Записывает в DrawInfo.bVisible значение !(DistanceSqr < Distances.MinDrawDistanceSqr || DistanceSqr > Distances.MaxDrawDistanceSqr)
179 Если (DrawInfo.bVisible)
182   Записывает в DrawInfo.bDetailsVisible значение DistanceSqr < Distances.DetailDrawDistanceSqr
184   Записывает в DrawInfo.Alpha значение 1.0f - FMath::Clamp((DistanceSqr - Distances.FadeDrawDistanceSqr) / (Distances.MaxDrawDistanceSqr - Distances.FadeDrawDistanceSqr), 0.0f, 1.0f)
187 Возвращает DrawInfo
```

<a id="sym-796521"></a>

## FZoneGraphSceneProxy::ShouldRenderZoneGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 190 · function

```
bool FZoneGraphSceneProxy::ShouldRenderZoneGraph(const FSceneView & View)
```

AST · строки 190–193

```
192 Возвращает !!View.Family->EngineShowFlags.Navigation
```

<a id="sym-796522"></a>

## UZoneGraphRenderingComponent::UZoneGraphRenderingComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 198 · function

```
UZoneGraphRenderingComponent::UZoneGraphRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 198–204

```
199 Инициализирует — : Super(ObjectInitializer)
201 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
202 Записывает в bSelectable значение false
203 Записывает в bPreviousShowNavigation значение false
```

<a id="sym-796523"></a>

## UZoneGraphRenderingComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 206 · function

```
FPrimitiveSceneProxy * UZoneGraphRenderingComponent::CreateSceneProxy()
```

AST · строки 206–220

```
208 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
209   Объявляет — FZoneGraphSceneProxy* ZoneGraphSceneProxy = nullptr;
210   Объявляет — const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner());
211   Если (ZoneGraphData != nullptr && IsVisible() && IsNavigationShowFlagSet(GetWorld()))
213     Записывает в ZoneGraphSceneProxy значение new FZoneGraphSceneProxy(*this, *ZoneGraphData)
216   Возвращает ZoneGraphSceneProxy
217   Ветка препроцессора — #else
218     Возвращает nullptr
```

<a id="sym-796524"></a>

## UZoneGraphRenderingComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 222 · function

```
void UZoneGraphRenderingComponent::OnRegister()
```

AST с фрагментами · строки 222–319

```
224 Вызывает Super::OnRegister()
226 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
227   Записывает в DebugTextDrawingDelegateHandle значение UDebugDrawService::Register(TEXT("ZoneGraph"), FDebugDrawDelegate::CreateLambda([this](UCanvas* Canvas, APlayerController*) { if (!UE::ZoneGraph::Debug::bDisplayLaneIndex && !UE::ZoneGraph::Debug::bDisplayLaneEntryID && !UE::ZoneGraph::Debug::bDisplayLaneTags) { return; } const FSceneView* View = Canvas->SceneView; if (!FZoneGraphSceneProxy::ShouldRenderZoneGraph(*View)) { return; } TGuardValue<FColor> ColorGuard(Canvas->DrawColor, FColor::White); const UFont* Font = GEngine->GetSmallFont(); const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner()); const FZoneGraphStorage& ZoneStorage = ZoneGraphData->GetStorage(); // * A CachedMaxDrawDistance of 0 indicates that the primitive should not be culled by distance. const float MaxDrawDistance = CachedMaxDrawDistance > 0 ? CachedMaxDrawDistance : FLT_MAX; const FZoneGraphSceneProxy::FDrawDistances Distances = FZoneGraphSceneProxy::GetDrawDistances(MinDrawDistance, MaxDrawDistance); const FVector Origin = View->ViewMatrices.GetViewOrigin(); for (const FZoneData& Zone : ZoneStorage.Zones) { const FZoneGraphSceneProxy::FZoneVisibility DrawInfo = FZoneGraphSceneProxy::CalculateZoneVisibility(Distances, Origin, Zone.Bounds.GetCenter()); if (!DrawInfo.bVisible || !DrawInfo.bDetailsVisible) { continue; } for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++) { if (UE::ZoneGraph::Debug::bDisplayLaneIndex || UE::ZoneGraph::Debug::bDisplayLaneTags) { FZoneGraphLaneLocation CenterLoc; UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(ZoneStorage, LaneIdx, 0.5f, CenterLoc); const FVector Location = FVector(GetComponentTransform().TransformPosition(CenterLoc.Position)); const FVector ScreenLoc = Canvas->Project(Location); FString Text; // Display Index + Tags if (UE::ZoneGraph::Debug::bDisplayLaneIndex && UE::ZoneGraph::Debug::bDisplayLaneTags) { const FZoneGraphTagMask Mask = ZoneStorage.Lanes[LaneIdx].Tags; Text = FString::Printf(TEXT("%d\n%s\n0x%08X"), LaneIdx, *UE::ZoneGraph::Helpers::GetTagMaskString(Mask, TEXT(", ")), Mask.GetValue()); } // Display Index only else if (UE::ZoneGraph::Debug::bDisplayLaneIndex) { Text = FString::Printf(TEXT("%d"), LaneIdx); } // Display Tags only else // UE::ZoneGraph::Debug::bDisplayLaneTags { const FZoneGraphTagMask Mask = ZoneStorage.Lanes[LaneIdx].Tags; Text = FString::Printf(TEXT("%s\n0x%08X"), *UE::ZoneGraph::Helpers::GetTagMaskString(Mask, TEXT(", ")), Mask.GetValue()); } Canvas->DrawText(Font, Text, ScreenLoc.X, ScreenLoc.Y); } if (UE::ZoneGraph::Debug::bDisplayLaneEntryID) { const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIdx]; const FVector StartLocalPos = ZoneStorage.LanePoints[Lane.PointsBegin]; const FVector StartLocalDir = (ZoneStorage.LanePoints[Lane.PointsBegin + 1] - StartLocalPos).GetSafeNormal(); const FVector EndLocalPos = ZoneStorage.LanePoints[Lane.PointsEnd - 1]; const FVector EndLocalDir = (ZoneStorage.LanePoints[Lane.PointsEnd - 2] - EndLocalPos).GetSafeNormal(); static const float Offset = Lane.Width * 0.1f; const FVector StartPos = FVector(GetComponentTransform().TransformPosition(StartLocalPos + StartLocalDir * Offset)); const FVector EndPos = FVector(GetComponentTransform().TransformPosition(EndLocalPos + EndLocalDir * Offset)); const FVector StartScreenLoc = Canvas->Project(StartPos); const FVector EndScreenLoc = Canvas->Project(EndPos); Canvas->DrawText(Font, FString::Printf(TEXT("S%d"), Lane.StartEntryId), StartScreenLoc.X, StartScreenLoc.Y); Canvas->DrawText(Font, FString::Printf(TEXT("E%d"), Lane.EndEntryId), EndScreenLoc.X, EndScreenLoc.Y); } } } }))
308   Ветка препроцессора — #if WITH_EDITOR
309     Если (GEditor)
311       Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, FTimerDelegate::CreateUObject(this, &UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction), 1, true)
313     Фрагмент с неоднозначным синтаксисом — else
316   Вызывает GetWorld()->GetTimerManager().SetTimer(TimerHandle, FTimerDelegate::CreateUObject(this, &UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction), 1, true)
```

<a id="sym-796525"></a>

## UZoneGraphRenderingComponent::OnRegister::__anon480507fd0102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 229 · function

```
UZoneGraphRenderingComponent::OnRegister::__anon480507fd0102(UCanvas* Canvas, APlayerController*)
```

Лямбда AST · строки 229–305

```
228 Захват лямбды — [this]
230 Если (!UE::ZoneGraph::Debug::bDisplayLaneIndex && !UE::ZoneGraph::Debug::bDisplayLaneEntryID && !UE::ZoneGraph::Debug::bDisplayLaneTags)
232   Завершает вызов без значения
235 Объявляет — const FSceneView* View = Canvas->SceneView;
236 Если (!FZoneGraphSceneProxy::ShouldRenderZoneGraph(*View))
238   Завершает вызов без значения
241 Объявляет — TGuardValue<FColor> ColorGuard(Canvas->DrawColor, FColor::White);
242 Объявляет — const UFont* Font = GEngine->GetSmallFont();
243 Объявляет — const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner());
244 Объявляет — const FZoneGraphStorage& ZoneStorage = ZoneGraphData->GetStorage();
246 Объявляет — const float MaxDrawDistance = CachedMaxDrawDistance > 0 ? CachedMaxDrawDistance : FLT_MAX;
247 Объявляет — const FZoneGraphSceneProxy::FDrawDistances Distances = FZoneGraphSceneProxy::GetDrawDistances(MinDrawDistance, MaxDrawDistance);
248 Объявляет — const FVector Origin = View->ViewMatrices.GetViewOrigin();
250 Перебор — for (const FZoneData& Zone : ZoneStorage.Zones)
252   Объявляет — const FZoneGraphSceneProxy::FZoneVisibility DrawInfo = FZoneGraphSceneProxy::CalculateZoneVisibility(Distances, Origin, Zone.Bounds.GetCenter());
253   Если (!DrawInfo.bVisible || !DrawInfo.bDetailsVisible)
255     Переходит к следующей итерации — continue;
258   Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
260     Если (UE::ZoneGraph::Debug::bDisplayLaneIndex || UE::ZoneGraph::Debug::bDisplayLaneTags)
262       Объявляет — FZoneGraphLaneLocation CenterLoc;
263       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(ZoneStorage, LaneIdx, 0.5f, CenterLoc)
264       Объявляет — const FVector Location = FVector(GetComponentTransform().TransformPosition(CenterLoc.Position));
265       Объявляет — const FVector ScreenLoc = Canvas->Project(Location);
267       Объявляет — FString Text;
269       Если (UE::ZoneGraph::Debug::bDisplayLaneIndex && UE::ZoneGraph::Debug::bDisplayLaneTags)
271         Объявляет — const FZoneGraphTagMask Mask = ZoneStorage.Lanes[LaneIdx].Tags;
272         Записывает в Text значение FString::Printf(TEXT("%d\n%s\n0x%08X"), LaneIdx, *UE::ZoneGraph::Helpers::GetTagMaskString(Mask, TEXT(", ")), Mask.GetValue())
275       Иначе
275         Если (UE::ZoneGraph::Debug::bDisplayLaneIndex)
277           Записывает в Text значение FString::Printf(TEXT("%d"), LaneIdx)
280         Иначе
282           Объявляет — const FZoneGraphTagMask Mask = ZoneStorage.Lanes[LaneIdx].Tags;
283           Записывает в Text значение FString::Printf(TEXT("%s\n0x%08X"), *UE::ZoneGraph::Helpers::GetTagMaskString(Mask, TEXT(", ")), Mask.GetValue())
286       Вызывает Canvas->DrawText(Font, Text, ScreenLoc.X, ScreenLoc.Y)
288     Если (UE::ZoneGraph::Debug::bDisplayLaneEntryID)
290       Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIdx];
291       Объявляет — const FVector StartLocalPos = ZoneStorage.LanePoints[Lane.PointsBegin];
292       Объявляет — const FVector StartLocalDir = (ZoneStorage.LanePoints[Lane.PointsBegin + 1] - StartLocalPos).GetSafeNormal();
293       Объявляет — const FVector EndLocalPos = ZoneStorage.LanePoints[Lane.PointsEnd - 1];
294       Объявляет — const FVector EndLocalDir = (ZoneStorage.LanePoints[Lane.PointsEnd - 2] - EndLocalPos).GetSafeNormal();
295       Объявляет — static const float Offset = Lane.Width * 0.1f;
296       Объявляет — const FVector StartPos = FVector(GetComponentTransform().TransformPosition(StartLocalPos + StartLocalDir * Offset));
297       Объявляет — const FVector EndPos = FVector(GetComponentTransform().TransformPosition(EndLocalPos + EndLocalDir * Offset));
298       Объявляет — const FVector StartScreenLoc = Canvas->Project(StartPos);
299       Объявляет — const FVector EndScreenLoc = Canvas->Project(EndPos);
300       Вызывает Canvas->DrawText(Font, FString::Printf(TEXT("S%d"), Lane.StartEntryId), StartScreenLoc.X, StartScreenLoc.Y)
301       Вызывает Canvas->DrawText(Font, FString::Printf(TEXT("E%d"), Lane.EndEntryId), EndScreenLoc.X, EndScreenLoc.Y)
```

<a id="sym-796526"></a>

## UZoneGraphRenderingComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 321 · function

```
void UZoneGraphRenderingComponent::OnUnregister()
```

AST с фрагментами · строки 321–339

```
323 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
324   Вызывает UDebugDrawService::Unregister(DebugTextDrawingDelegateHandle)
327   Ветка препроцессора — #if WITH_EDITOR
328     Если (GEditor)
330       Вызывает GEditor->GetTimerManager()->ClearTimer(TimerHandle)
332     Фрагмент с неоднозначным синтаксисом — else
335   Вызывает GetWorld()->GetTimerManager().ClearTimer(TimerHandle)
338 Вызывает Super::OnUnregister()
```

<a id="sym-796527"></a>

## UZoneGraphRenderingComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 341 · function

```
FBoxSphereBounds UZoneGraphRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 341–351

```
343 Объявляет — FBox BoundingBox(ForceInit);
345 Объявляет — const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner());
346 Если (ZoneGraphData)
348   Записывает в BoundingBox значение ZoneGraphData->GetBounds()
350 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-796528"></a>

## UZoneGraphRenderingComponent::IsNavigationShowFlagSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 353 · function

```
bool UZoneGraphRenderingComponent::IsNavigationShowFlagSet(const UWorld * World)
```

AST с фрагментами · строки 353–383

```
355 Объявляет — bool bShowNavigation = false;
357 Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
359 Ветка препроцессора — #if WITH_EDITOR
360   Если (GEditor && WorldContext && WorldContext->WorldType != EWorldType::Game)
362     Записывает в bShowNavigation значение WorldContext->GameViewport != nullptr && WorldContext->GameViewport->EngineShowFlags.Navigation
363     Если (bShowNavigation == false)
366       Перебор — for (FEditorViewportClient* CurrentViewport : GEditor->GetAllViewportClients())
368         Если (CurrentViewport && CurrentViewport->EngineShowFlags.Navigation)
370           Записывает в bShowNavigation значение true
371           Выходит из ближайшего цикла или switch — break;
376   Фрагмент с неоднозначным синтаксисом — else
379 Записывает в bShowNavigation значение WorldContext && WorldContext->GameViewport && WorldContext->GameViewport->EngineShowFlags.Navigation
382 Возвращает bShowNavigation
```

<a id="sym-796529"></a>

## UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingComponent.cpp, строка 385 · function

```
void UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction()
```

AST · строки 385–397

```
387 Объявляет — const UWorld* World = GetWorld();
389 Объявляет — const bool bShowNavigation = bForceUpdate || IsNavigationShowFlagSet(World);
391 Если (bShowNavigation && bPreviousShowNavigation != bShowNavigation)
393   Записывает в bForceUpdate значение false
394   Записывает в bPreviousShowNavigation значение bShowNavigation
395   Вызывает MarkRenderStateDirty()
```

<a id="sym-796530"></a>

## UE::ZoneGraph::RenderingUtilities::GetTagMaskColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 15 · function

```
FColor UE::ZoneGraph::RenderingUtilities::GetTagMaskColor(const FZoneGraphTagMask TagMask,TConstArrayView<FZoneGraphTagInfo> TagInfos)
```

AST · строки 15–30

```
18 Объявляет — FLinearColor Color = FLinearColor::Black;
19 Объявляет — float Weight = 0.0f;
20 Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
22   Если (TagMask.Contains(Info.Tag))
24     Обновляет Color операцией += с FLinearColor(Info.Color)
25     Обновляет Weight операцией += с 1.0f
29 Возвращает Weight > 0.0f ? (Color / Weight).ToFColor(true /*bSRGB*/) : FColor::Black
```

<a id="sym-796531"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 32 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(const FZoneGraphStorage & ZoneStorage,int32 ZoneIndex,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float LineThickness,const float DepthBias,const float Alpha,const FZoneDrawAnnotator & Annotator)
```

AST · строки 32–56

```
34 Если (ZoneIndex < 0 || ZoneIndex >= ZoneStorage.Zones.Num())
36   Завершает вызов без значения
39 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
40 Вызывает check(ZoneGraphSettings)
41 Объявляет — FZoneGraphTagMask VisTagMask = Annotator.VisualizedTagsOverride.Get(ZoneGraphSettings->GetVisualizedTags());
42 Объявляет — TConstArrayView<FZoneGraphTagInfo>TagInfo = ZoneGraphSettings->GetTagInfos();
44 Объявляет — const FZoneData& Zone = ZoneStorage.Zones[ZoneIndex];
45 Объявляет — const bool bTransform = !LocalToWorld.Equals(FMatrix::Identity);
46 Объявляет — FColor Color = GetTagMaskColor(Annotator.ZoneTagsOverride.Get(Zone.Tags) & VisTagMask, TagInfo);
47 Записывает в Color.A значение uint8(128 * Alpha)
49 Объявляет — FVector PrevPoint = bTransform ? FVector(LocalToWorld.TransformPosition(ZoneStorage.BoundaryPoints[Zone.BoundaryPointsEnd - 1])) : ZoneStorage.BoundaryPoints[Zone.BoundaryPointsEnd - 1];
50 Цикл — for (int32 i = Zone.BoundaryPointsBegin; i < Zone.BoundaryPointsEnd; i++)
52   Объявляет — const FVector Point = bTransform ? FVector(LocalToWorld.TransformPosition(ZoneStorage.BoundaryPoints[i])) : ZoneStorage.BoundaryPoints[i];
53   Вызывает PDI->DrawTranslucentLine(PrevPoint, Point, Color, SDPG_World, LineThickness, 0/*DepthBias*/, true)
54   Записывает в PrevPoint значение Point
```

<a id="sym-796532"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 58 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLane(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle & LaneHandle,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 58–74

```
60 Если (!ensure(LaneHandle.IsValid()))
62   Завершает вызов без значения
65 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
66 Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneHandle.Index];
67 Объявляет — FVector PrevPoint = ZoneStorage.LanePoints[Lane.PointsBegin] + Offset;
68 Цикл — for (int32 i = Lane.PointsBegin + 1; i < Lane.PointsEnd; i++)
70   Объявляет — const FVector Point = ZoneStorage.LanePoints[i] + Offset;
71   Вызывает PDI->DrawLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, SDPG_World, LineThickness)
72   Записывает в PrevPoint значение Point
```

<a id="sym-796533"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 76 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLane(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneLocation & InStartLocation,const FZoneGraphLaneLocation & InEndLocation,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 76–117

```
80 Объявляет — FZoneGraphLaneLocation StartLocation = InStartLocation;
81 Объявляет — FZoneGraphLaneLocation EndLocation = InEndLocation;
84 Вызывает ensure(StartLocation.LaneHandle.IsValid() || EndLocation.LaneHandle.IsValid())
85 Объявляет — const FZoneLaneData& Lane = StartLocation.IsValid() ? ZoneStorage.Lanes[StartLocation.LaneHandle.Index] : ZoneStorage.Lanes[EndLocation.LaneHandle.Index];
88 Если (StartLocation.LaneHandle.IsValid() && EndLocation.LaneHandle.IsValid())
90   Вызывает ensure(StartLocation.LaneHandle.Index == EndLocation.LaneHandle.Index)
92   Если (InStartLocation.DistanceAlongLane > InEndLocation.DistanceAlongLane)
95     Записывает в StartLocation значение InEndLocation
96     Записывает в EndLocation значение InStartLocation
100 Объявляет — const FVector OffsetZ = Offset + FVector(0.f, 0.f, 0.1f);
101 Объявляет — const int32 PointsBegin = StartLocation.LaneHandle.IsValid() ? StartLocation.LaneSegment : Lane.PointsBegin;
102 Объявляет — const int32 PointsEnd = EndLocation.LaneHandle.IsValid() ? EndLocation.LaneSegment + 1 : Lane.PointsEnd;
104 Объявляет — FVector PrevPoint = StartLocation.LaneHandle.IsValid() ? StartLocation.Position : ZoneStorage.LanePoints[Lane.PointsBegin];
105 Цикл — for (int32 i = PointsBegin + 1; i < PointsEnd; i++)
107   Объявляет — const FVector Point = ZoneStorage.LanePoints[i];
108   Вызывает PDI->DrawLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, SDPG_World, LineThickness)
109   Записывает в PrevPoint значение Point
112 Если (EndLocation.LaneHandle.IsValid())
115   Вызывает PDI->DrawLine(PrevPoint + OffsetZ, EndLocation.Position + OffsetZ, Color, SDPG_World, LineThickness, /*screenspace*/true)
```

<a id="sym-796534"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 119 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLanes(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const TArray<FZoneGraphLaneHandle> & Lanes,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 119–125

```
121 Перебор — for (const FZoneGraphLaneHandle& LaneHandle : Lanes)
123   Вызывает DrawLane(ZoneStorage, PDI, LaneHandle, Color, LineThickness, Offset)
```

<a id="sym-796535"></a>

## UE::ZoneGraph::RenderingUtilities::GetLinkColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 127 · function

```
FLinearColor UE::ZoneGraph::RenderingUtilities::GetLinkColor(const FZoneGraphLinkedLane & LinkedLane)
```

AST · строки 127–159

```
129 Если (LinkedLane.Type == EZoneLaneLinkType::Adjacent)
131   Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Left))
133     Объявляет — const float Scale = LinkedLane.HasFlags(EZoneLaneLinkFlags::OppositeDirection) ? 1.0f : 0.5f;
134     Возвращает FLinearColor::Green * Scale
136   Иначе
136     Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Right))
138       Объявляет — const float Scale = LinkedLane.HasFlags(EZoneLaneLinkFlags::OppositeDirection) ? 1.0f : 0.5f;
139       Возвращает FLinearColor::Red * Scale
141     Иначе
141       Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Merging))
143         Возвращает FLinearColor::Yellow
145       Иначе
145         Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Splitting))
147           Возвращает FMath::Lerp(FLinearColor::Yellow, FLinearColor::Red, 0.3f)
150 Иначе
150   Если (LinkedLane.Type == EZoneLaneLinkType::Outgoing)
152     Возвращает FLinearColor::Blue
154   Иначе
154     Если (LinkedLane.Type == EZoneLaneLinkType::Incoming)
156       Возвращает FMath::Lerp(FLinearColor::Blue, FLinearColor::Red, 0.3f)
158 Возвращает FLinearColor::Black
```

<a id="sym-796536"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 161 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle & SourceLaneHandle,const TArray<FZoneGraphLinkedLane> & LinkedLanes,const float LineThickness)
```

AST · строки 161–172

```
163 Объявляет — static const float OffsetIncrement = 10.0f;
164 Объявляет — FVector Offset(0, 0, OffsetIncrement);
165 Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
168   Объявляет — FLinearColor LinkColor = GetLinkColor(LinkedLane);
169   Вызывает DrawLane(ZoneStorage, PDI, LinkedLane.DestLane, LinkColor.ToFColor(/*SRGB*/true), LineThickness, Offset)
170   Обновляет Offset.Z операцией += с OffsetIncrement
```

<a id="sym-796537"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLanePath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 174 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLanePath(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLanePath & LanePath,const FColor Color,const float LineThickness)
```

AST · строки 174–274

```
177 Объявляет — const float PointSize = 1.5f;
178 Вызывает PDI->DrawPoint(LanePath.StartLaneLocation.Position, FColor::Green, PointSize*LineThickness, SDPG_World)
179 Вызывает PDI->DrawPoint(LanePath.EndLaneLocation.Position, FColor::Red, PointSize*LineThickness, SDPG_World)
181 Объявляет — FZoneGraphLaneLocation CurLocation = LanePath.StartLaneLocation;
182 Если (!CurLocation.IsValid())
185   Завершает вызов без значения
188 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
189 Объявляет — const int32 LanePathCount = LanePath.Lanes.Num();
190 Объявляет — const int32 LastLanePathIndex = LanePathCount - 1;
191 Цикл — for (int32 LanePathIndex = 0; LanePathIndex < LanePathCount; ++LanePathIndex)
194   Если (LanePathIndex+1 < LanePathCount)
196     Объявляет — const int32 CurLaneIndex = LanePath.Lanes[LanePathIndex].Index;
197     Объявляет — const int32 NextLaneIndex = LanePath.Lanes[LanePathIndex+1].Index;
198     Объявляет — const int32 CurZoneIndex = ZoneStorage.Lanes[CurLaneIndex].ZoneIndex;
199     Объявляет — const int32 NextZoneIndex = ZoneStorage.Lanes[NextLaneIndex].ZoneIndex;
200     Если (CurZoneIndex == NextZoneIndex)
202       Объявляет — float Width = 0.f;
203       Вызывает UE::ZoneGraph::Query::GetLaneWidth(ZoneStorage, CurLaneIndex, Width)
204       Объявляет — const float SearchDistance = 5.f * Width;
205       Объявляет — FZoneGraphLaneLocation FoundLocation;
206       Объявляет — float DistanceSqr = 0.f;
207       Объявляет — FBox Bounds(CurLocation.Position, CurLocation.Position);
208       Записывает в Bounds значение Bounds.ExpandBy(SearchDistance)
209       Объявляет — const bool bFound = UE::ZoneGraph::Query::FindNearestLocationOnLane( // Find nearest location on the next lane ZoneStorage, FZoneGraphLaneHandle(NextLaneIndex, ZoneStorage.DataHandle), Bounds, FoundLocation, DistanceSqr );
217       Если (bFound)
219         Вызывает PDI->DrawLine(CurLocation.Position + OffsetZ, FoundLocation.Position + OffsetZ, Color, SDPG_World, LineThickness, /*screenspace*/true)
220         Записывает в CurLocation значение FoundLocation
221         Переходит к следующей итерации — continue;
223       Иначе
226         Выходит из ближайшего цикла или switch — break;
231   Если (CurLocation.IsValid())
234     Объявляет — FZoneGraphLaneLocation TempLocation;
235     Вызывает TempLocation.Reset()
236     Если (LanePathIndex == LastLanePathIndex)
238       Записывает в TempLocation значение LanePath.EndLaneLocation
242     Вызывает DrawLane(ZoneStorage, PDI, CurLocation, TempLocation, Color, LineThickness)
243     Вызывает CurLocation.Reset()
245   Иначе
245     Если (LanePathIndex < LastLanePathIndex)
248       Вызывает DrawLane(ZoneStorage, PDI, LanePath.Lanes[LanePathIndex], Color, LineThickness)
250     Иначе
253       Вызывает check(LanePathIndex == LastLanePathIndex)
254       Объявляет — const FZoneGraphLaneLocation& Location = LanePath.EndLaneLocation;
255       Если (!ensure(Location.LaneHandle.IsValid()))
257         Выходит из ближайшего цикла или switch — break;
260       Объявляет — const int32 SegEnd = Location.LaneSegment;
261       Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[Location.LaneHandle.Index];
262       Объявляет — FVector PrevPoint = ZoneStorage.LanePoints[Lane.PointsBegin];
263       Цикл — for (int32 SegIndex = Lane.PointsBegin + 1; SegIndex < SegEnd; SegIndex++)
265         Объявляет — const FVector Point = ZoneStorage.LanePoints[SegIndex];
266         Вызывает PDI->DrawLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, SDPG_World, LineThickness, /*screenspace*/true)
267         Записывает в PrevPoint значение Point
271       Вызывает PDI->DrawLine(PrevPoint + OffsetZ, Location.Position + OffsetZ, Color, SDPG_World, LineThickness, /*screenspace*/true)
```

<a id="sym-796538"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 276 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(const FZoneGraphStorage & ZoneStorage,int32 ZoneIndex,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float LineThickness,const float DepthBias,const float Alpha,const bool bDrawDetails,const FLaneHighlight & LaneHighlight,const FZoneDrawAnnotator & Annotator)
```

AST · строки 276–385

```
278 Если (ZoneIndex < 0 || ZoneIndex >= ZoneStorage.Zones.Num())
280   Завершает вызов без значения
283 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
284 Вызывает check(ZoneGraphSettings)
285 Объявляет — FZoneGraphTagMask VisTagMask = Annotator.VisualizedTagsOverride.Get(ZoneGraphSettings->GetVisualizedTags());
286 Объявляет — TConstArrayView<FZoneGraphTagInfo>TagInfo = ZoneGraphSettings->GetTagInfos();
288 Объявляет — const FZoneData& Zone = ZoneStorage.Zones[ZoneIndex];
289 Объявляет — const bool bTransform = !LocalToWorld.Equals(FMatrix::Identity);
290 Объявляет — const bool bHasAlpha = Alpha > 0.0f;
292 Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
294   Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIdx];
295   Объявляет — FColor Color = GetTagMaskColor((Annotator.GetLaneTagsOverride.IsSet() ? Annotator.GetLaneTagsOverride.GetValue()(LaneIdx, Lane) : Lane.Tags) & VisTagMask, TagInfo);
296   Объявляет — bool bDrawTransparent = false;
298   Объявляет — FVector PrevPoint = bTransform ? FVector(LocalToWorld.TransformPosition(ZoneStorage.LanePoints[Lane.PointsBegin])) : ZoneStorage.LanePoints[Lane.PointsBegin];
300   Если (LaneHighlight.IsValid())
304     Объявляет — static const float Threshold = 50.0f;
305     Объявляет — const float ThresholdX = Threshold;
306     Объявляет — const float ThresholdY = LaneHighlight.Width + Threshold;
307     Объявляет — const float ThresholdZ = LaneHighlight.Width + Threshold;
308     Объявляет — const FVector LocalPosition = LaneHighlight.Rotation.UnrotateVector(PrevPoint - LaneHighlight.Position).GetAbs();
309     Объявляет — const bool bInside = LocalPosition.X < ThresholdX && LocalPosition.Y < ThresholdY && LocalPosition.Z < ThresholdZ;
310     Если (!bInside)
312       Записывает в Color.A значение 64
314     Записывает в bDrawTransparent значение true
317   Если (bHasAlpha)
319     Записывает в Color.A значение uint8(Color.A * Alpha)
320     Записывает в bDrawTransparent значение true
323   Если (bDrawTransparent)
325     Цикл — for (int32 i = Lane.PointsBegin + 1; i < Lane.PointsEnd; i++)
327       Объявляет — const FVector Point = bTransform ? FVector(LocalToWorld.TransformPosition(ZoneStorage.LanePoints[i])) : ZoneStorage.LanePoints[i];
328       Вызывает PDI->DrawTranslucentLine(PrevPoint, Point, Color, SDPG_World, LineThickness, DepthBias, true)
329       Записывает в PrevPoint значение Point
332   Иначе
334     Цикл — for (int32 i = Lane.PointsBegin + 1; i < Lane.PointsEnd; i++)
336       Объявляет — const FVector Point = bTransform ? FVector(LocalToWorld.TransformPosition(ZoneStorage.LanePoints[i])) : ZoneStorage.LanePoints[i];
337       Вызывает PDI->DrawLine(PrevPoint, Point, Color, SDPG_World, LineThickness, DepthBias, true)
338       Записывает в PrevPoint значение Point
344   Если (bDrawDetails)
347     Объявляет — float LaneLength = 0.0f;
348     Вызывает UE::ZoneGraph::Query::GetLaneLength(ZoneStorage, LaneIdx, LaneLength)
349     Объявляет — const int NumArrows = LaneLength > Lane.Width * 1.5f ? 2 : 1;
350     Объявляет — const float ArrowDist = FMath::Min(Lane.Width * 0.5f, LaneLength / 2.0f);
351     Объявляет — const float ArrowSize = Lane.Width * 0.2f;
353     Цикл — for (int i = 0; i < NumArrows; i++)
355       Объявляет — FZoneGraphLaneLocation ArrowLoc;
356       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(ZoneStorage, LaneIdx, i == 0 ? ArrowDist : (LaneLength - ArrowDist), ArrowLoc)
357       Объявляет — const FVector ArrowPos = bTransform ? FVector(LocalToWorld.TransformPosition(ArrowLoc.Position)) : ArrowLoc.Position;
358       Объявляет — const FVector ArrowDir = bTransform ? FVector(LocalToWorld.TransformVector(ArrowLoc.Direction)) : ArrowLoc.Direction;
359       Объявляет — const FVector ArrowOrigin = ArrowPos;
360       Объявляет — const FVector ArrowTip = ArrowPos + ArrowDir * ArrowSize;
362       Вызывает FPrimitiveSceneProxy::DrawArrowHead(PDI, ArrowTip, ArrowOrigin, ArrowSize, Color, SDPG_World, LineThickness, true)
366     Объявляет — FZoneGraphLaneLocation StartLoc;
367     Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(ZoneStorage, LaneIdx, LaneLength * 0.3f, StartLoc)
368     Объявляет — const FVector LaneStartPoint = bTransform ? FVector(LocalToWorld.TransformPosition(StartLoc.Position)) : StartLoc.Position;
369     Объявляет — const FVector LaneStartDir = bTransform ? FVector(LocalToWorld.TransformVector(StartLoc.Direction)) : StartLoc.Direction;
370     Объявляет — const FVector LaneStartSide = FVector::CrossProduct(LaneStartDir, FVector::UpVector);
373     Объявляет — FZoneGraphLinkedLane LeftLinkedLane;
374     Если (UE::ZoneGraph::Query::GetFirstLinkedLane(ZoneStorage, LaneIdx, EZoneLaneLinkType::Adjacent, EZoneLaneLinkFlags::Left, EZoneLaneLinkFlags::None, LeftLinkedLane) && LeftLinkedLane.IsValid())
376       Вызывает PDI->DrawLine(LaneStartPoint, LaneStartPoint + LaneStartSide * Lane.Width * 0.1f, FMath::Lerp(FLinearColor(Color), FLinearColor::Green, 0.3f), SDPG_World, LineThickness, DepthBias, true)
378     Объявляет — FZoneGraphLinkedLane RightLinkedLane;
379     Если (UE::ZoneGraph::Query::GetFirstLinkedLane(ZoneStorage, LaneIdx, EZoneLaneLinkType::Adjacent, EZoneLaneLinkFlags::Right, EZoneLaneLinkFlags::None, RightLinkedLane) && RightLinkedLane.IsValid())
381       Вызывает PDI->DrawLine(LaneStartPoint, LaneStartPoint - LaneStartSide * Lane.Width * 0.1f, FMath::Lerp(FLinearColor(Color), FLinearColor::Red, 0.3f), SDPG_World, LineThickness, DepthBias, true)
```

<a id="sym-796539"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 387 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors(TConstArrayView<FZoneShapeConnector> Connectors,TConstArrayView<FZoneShapeConnection> Connections,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float DepthBias)
```

AST · строки 387–395

```
389 Цикл — for (int32 i = 0; i < Connectors.Num(); i++)
391   Объявляет — const FZoneShapeConnector& Connector = Connectors[i];
392   Объявляет — const FZoneShapeConnection* Connection = i < Connections.Num() ? &Connections[i] : nullptr;
393   Вызывает DrawZoneShapeConnector(Connector, Connection, PDI, LocalToWorld, DepthBias)
```

<a id="sym-796540"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnector

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 397 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnector(const FZoneShapeConnector & Connector,const FZoneShapeConnection * Connection,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float DepthBias)
```

AST · строки 397–461

```
399 Объявляет — const FColor ConnectedColor(255,255,255);
400 Объявляет — const FColor UnconnectedColor(128,128,128);
401 Объявляет — const float LineThickness = 2.0f;
402 Объявляет — const float ChevronSize = 20.0f;
403 Объявляет — const float SmallChevronSize = 12.0f;
405 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
406 Вызывает check(ZoneGraphSettings)
407 Объявляет — const FZoneGraphTagMask VisTagMask = ZoneGraphSettings->GetVisualizedTags();
408 Объявляет — const TConstArrayView<FZoneGraphTagInfo> TagInfo = ZoneGraphSettings->GetTagInfos();
410 Объявляет — const bool bIsConnected = Connection != nullptr && Connection->ShapeComponent != nullptr;
412 Объявляет — const FColor Color = bIsConnected ? ConnectedColor : UnconnectedColor;
414 Объявляет — const FVector WorldPosition = LocalToWorld.TransformPosition(Connector.Position);
415 Объявляет — const FVector WorldNormal = LocalToWorld.TransformVector(Connector.Normal);
416 Объявляет — const FVector WorldUp = LocalToWorld.TransformVector(Connector.Up);
417 Объявляет — const FVector WorldSide = FVector::CrossProduct(WorldNormal, WorldUp);
420 Вызывает PDI->DrawLine(WorldPosition - WorldNormal * ChevronSize, WorldPosition - WorldSide * ChevronSize, Color, SDPG_World, LineThickness, DepthBias, true)
421 Вызывает PDI->DrawLine(WorldPosition - WorldNormal * ChevronSize, WorldPosition + WorldSide * ChevronSize, Color, SDPG_World, LineThickness, DepthBias, true)
424 Если (const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(Connector.LaneProfile))
426   Объявляет — const float TotalWidth = LaneProfile->GetLanesTotalWidth();
427   Объявляет — const float HalfWidth = TotalWidth * 0.5f;
428   Объявляет — float CurWidth = 0.0f;
429   Объявляет — const float ReverseScale = Connector.bReverseLaneProfile ? -1.0f : 1.0f;
430   Перебор — for (const FZoneLaneDesc& LaneDesc : LaneProfile->Lanes)
433     Если (LaneDesc.Direction == EZoneLaneDirection::None)
435       Обновляет CurWidth операцией += с LaneDesc.Width
436       Переходит к следующей итерации — continue;
438     Объявляет — const float LanePos = -HalfWidth + CurWidth + LaneDesc.Width * 0.5f;
439     Объявляет — FVector LaneStartPosition = WorldPosition - WorldSide * LanePos * ReverseScale;
440     Объявляет — const FColor LaneColor = GetTagMaskColor(LaneDesc.Tags & VisTagMask, TagInfo);
442     Объявляет — bool bForward = LaneDesc.Direction == EZoneLaneDirection::Forward;
443     Если (Connector.bReverseLaneProfile)
445       Записывает в bForward значение !bForward
447     Если (bForward)
449       Вызывает PDI->DrawLine(LaneStartPosition - WorldNormal * SmallChevronSize, LaneStartPosition - WorldSide * SmallChevronSize*0.5f, LaneColor, SDPG_World, 1.0, DepthBias, true)
450       Вызывает PDI->DrawLine(LaneStartPosition - WorldNormal * SmallChevronSize, LaneStartPosition + WorldSide * SmallChevronSize * 0.5f, LaneColor, SDPG_World, 1.0, DepthBias, true)
452     Иначе
454       Вызывает PDI->DrawLine(LaneStartPosition, LaneStartPosition - WorldSide * SmallChevronSize * 0.5f - WorldNormal * SmallChevronSize, LaneColor, SDPG_World, 1.0, DepthBias, true)
455       Вызывает PDI->DrawLine(LaneStartPosition, LaneStartPosition + WorldSide * SmallChevronSize * 0.5f - WorldNormal * SmallChevronSize, LaneColor, SDPG_World, 1.0, DepthBias, true)
458     Обновляет CurWidth операцией += с LaneDesc.Width
```

<a id="sym-796541"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLaneDirections

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 463 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLaneDirections(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle LaneHandle,const FColor Color)
```

AST · строки 463–479

```
465 Если (!ensure(LaneHandle.IsValid()))
467   Завершает вызов без значения
470 Объявляет — const float VectorLength = 150.0f;
471 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
472 Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneHandle.Index];
473 Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd; i++)
475   Объявляет — const FVector Point = ZoneStorage.LanePoints[i];
476   Объявляет — const FVector Forward = ZoneStorage.LaneTangentVectors[i];
477   Вызывает PDI->DrawLine(Point + OffsetZ, Point + Forward * VectorLength + OffsetZ, Color, SDPG_World, 2.0f)
```

<a id="sym-796542"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 481 · function

```
void UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle LaneHandle,const FColor Color)
```

AST · строки 481–519

```
483 Если (!ensure(LaneHandle.IsValid()))
485   Завершает вызов без значения
488 Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneHandle.Index];
490 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
491 Объявляет — const FVector TickOffsetZ(0.f, 0.f, 0.5f);
492 Объявляет — const float TickSpacing = Lane.Width * 0.5f;
495 Объявляет — FVector PrevPoint = ZoneStorage.LanePoints[Lane.PointsBegin];
496 Цикл — for (int32 i = Lane.PointsBegin; i < Lane.PointsEnd - 1; i++)
498   Объявляет — const FVector StartPoint = ZoneStorage.LanePoints[i];
499   Объявляет — const FVector StartForward = ZoneStorage.LaneTangentVectors[i];
500   Объявляет — const FVector EndPoint = ZoneStorage.LanePoints[i + 1];
501   Объявляет — const FVector EndForward = ZoneStorage.LaneTangentVectors[i + 1];
502   Объявляет — const float TangentDistance = FVector::Dist(StartPoint, EndPoint) / 3.0f;
503   Объявляет — const FVector StartControlPoint = StartPoint + StartForward * TangentDistance;
504   Объявляет — const FVector EndControlPoint = EndPoint - EndForward * TangentDistance;
506   Объявляет — const float ApproxArcLength = FVector::Dist(StartPoint, StartControlPoint) + FVector::Dist(StartControlPoint, EndControlPoint) + FVector::Dist(EndControlPoint, EndPoint);
507   Объявляет — const int32 NumTicks = FMath::Max(1, FMath::CeilToInt(ApproxArcLength / TickSpacing));
509   Объявляет — const float DeltaT = 1.0f / NumTicks;
510   Цикл — for (int32 j = 0; j < NumTicks; j++)
512     Объявляет — const float T = (j + 1) * DeltaT;
513     Объявляет — const FVector Point = UE::CubicBezier::Eval(StartPoint, StartControlPoint, EndControlPoint, EndPoint, T);
514     Вызывает PDI->DrawLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, SDPG_World, 4.0f)
515     Вызывает PDI->DrawPoint(Point + TickOffsetZ, FLinearColor(Color) * 0.5f, 8.0f, SDPG_World)
516     Записывает в PrevPoint значение Point
```

<a id="sym-796543"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 521 · function

```
void UE::ZoneGraph::RenderingUtilities::AppendLane(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneHandle & LaneHandle,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 521–538

```
524 Если (!ensure(LaneHandle.IsValid()))
526   Завершает вызов без значения
529 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
530 Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneHandle.Index];
531 Объявляет — FVector PrevPoint = ZoneStorage.LanePoints[Lane.PointsBegin] + Offset;
532 Цикл — for (int32 i = Lane.PointsBegin + 1; i < Lane.PointsEnd; i++)
534   Объявляет — const FVector Point = ZoneStorage.LanePoints[i] + Offset;
535   Вызывает DebugProxy->Lines.Emplace(PrevPoint + OffsetZ, Point + OffsetZ, Color, LineThickness)
536   Записывает в PrevPoint значение Point
```

<a id="sym-796544"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 540 · function

```
void UE::ZoneGraph::RenderingUtilities::AppendLane(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneLocation & InStartLocation,const FZoneGraphLaneLocation & InEndLocation,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 540–581

```
544 Объявляет — FZoneGraphLaneLocation StartLocation = InStartLocation;
545 Объявляет — FZoneGraphLaneLocation EndLocation = InEndLocation;
548 Вызывает ensure(StartLocation.LaneHandle.IsValid() || EndLocation.LaneHandle.IsValid())
549 Объявляет — const FZoneLaneData& Lane = StartLocation.IsValid() ? ZoneStorage.Lanes[StartLocation.LaneHandle.Index] : ZoneStorage.Lanes[EndLocation.LaneHandle.Index];
552 Если (StartLocation.LaneHandle.IsValid() && EndLocation.LaneHandle.IsValid())
554   Вызывает ensure(StartLocation.LaneHandle.Index == EndLocation.LaneHandle.Index)
556   Если (InStartLocation.DistanceAlongLane > InEndLocation.DistanceAlongLane)
559     Записывает в StartLocation значение InEndLocation
560     Записывает в EndLocation значение InStartLocation
564 Объявляет — const FVector OffsetZ = Offset + FVector(0.f, 0.f, 0.1f);
565 Объявляет — const int32 PointsBegin = StartLocation.LaneHandle.IsValid() ? StartLocation.LaneSegment : Lane.PointsBegin;
566 Объявляет — const int32 PointsEnd = EndLocation.LaneHandle.IsValid() ? EndLocation.LaneSegment + 1 : Lane.PointsEnd;
568 Объявляет — FVector PrevPoint = StartLocation.LaneHandle.IsValid() ? StartLocation.Position : ZoneStorage.LanePoints[Lane.PointsBegin];
569 Цикл — for (int32 i = PointsBegin + 1; i < PointsEnd; i++)
571   Объявляет — const FVector Point = ZoneStorage.LanePoints[i];
572   Вызывает DebugProxy->Lines.Emplace(PrevPoint + OffsetZ, Point + OffsetZ, Color, LineThickness)
573   Записывает в PrevPoint значение Point
576 Если (EndLocation.LaneHandle.IsValid())
579   Вызывает DebugProxy->Lines.Emplace(PrevPoint + OffsetZ, EndLocation.Position + OffsetZ, Color, LineThickness)
```

<a id="sym-796545"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLaneSection

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphRenderingUtilities.cpp, строка 583 · function

```
void UE::ZoneGraph::RenderingUtilities::AppendLaneSection(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneSection & Section,const FColor Color,const float LineThickness,const FVector & Offset)
```

AST · строки 583–593

```
586 Объявляет — FZoneGraphLaneLocation Start;
587 Объявляет — FZoneGraphLaneLocation End;
588 Если (UE::ZoneGraph::Query::CalculateLocationAlongLane(ZoneStorage, Section.LaneHandle, Section.StartDistanceAlongLane, Start) && UE::ZoneGraph::Query::CalculateLocationAlongLane(ZoneStorage, Section.LaneHandle, Section.EndDistanceAlongLane, End))
591   Вызывает AppendLane(DebugProxy, ZoneStorage, Start, End, Color, LineThickness, Offset)
```

<a id="sym-796546"></a>

## UE::ZoneGraph::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 47 · function

```
FColor UE::ZoneGraph::GetColor(int32 Index)
```

AST · строки 47–52

```
49 Объявляет — constexpr int32 MaxColors = sizeof(Colors) / sizeof(Colors[0]);
50 Объявляет — const int32 PaletteIndex = FMath::Abs(Index) % MaxColors;
51 Возвращает Colors[PaletteIndex]
```

<a id="sym-796547"></a>

## UE::ZoneGraph::Helpers::GetTagName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 56 · function

```
FName UE::ZoneGraph::Helpers::GetTagName(const FZoneGraphTag Tag)
```

AST · строки 56–70

```
58 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
59 Вызывает check(ZoneGraphSettings)
60 Объявляет — const TConstArrayView<FZoneGraphTagInfo> Tags = ZoneGraphSettings->GetTagInfos();
61 Цикл — for (int32 i = 0; i < static_cast<int32>(EZoneGraphTags::MaxTags); i++)
63   Объявляет — const FZoneGraphTagInfo& Info = Tags[i];
64   Если (Info.IsValid() && Info.Tag == Tag)
66     Возвращает Info.Name
69 Возвращает FName(TEXT("Invalid tag"))
```

<a id="sym-796548"></a>

## UE::ZoneGraph::Helpers::GetTagMaskString

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 72 · function

```
FString UE::ZoneGraph::Helpers::GetTagMaskString(const FZoneGraphTagMask TagMask,const TCHAR * Separator)
```

AST · строки 72–93

```
74 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
75 Вызывает check(ZoneGraphSettings)
77 Объявляет — FString Result;
78 Объявляет — const TConstArrayView<FZoneGraphTagInfo> Tags = ZoneGraphSettings->GetTagInfos();
79 Цикл — for (int32 i = 0; i < static_cast<int32>(EZoneGraphTags::MaxTags); i++)
81   Объявляет — const FZoneGraphTagInfo& Info = Tags[i];
82   Если (TagMask.Contains(Info.Tag))
84     Если (!Result.IsEmpty())
86       Обновляет Result операцией += с Separator
88     Обновляет Result операцией += с Info.Name.ToString()
92 Возвращает Result
```

<a id="sym-796549"></a>

## UZoneGraphSettings::UZoneGraphSettings

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 97 · function

```
UZoneGraphSettings::UZoneGraphSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 97–108

```
98 Инициализирует — : Super(ObjectInitializer)
101 Цикл — for (int32 i = 0; i < static_cast<int32>(EZoneGraphTags::MaxTags); i++)
103   Объявляет — FZoneGraphTagInfo& Info = Tags[i];
104   Записывает в Info.Tag значение FZoneGraphTag(static_cast<uint8>(i))
105   Записывает в Info.Color значение UE::ZoneGraph::GetColor(i)
107 Записывает в Tags[0].Name значение FName(TEXT("Default"))
```

<a id="sym-796550"></a>

## UZoneGraphSettings::GetLaneProfileByRef

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 113 · function

```
const FZoneLaneProfile * UZoneGraphSettings::GetLaneProfileByRef(const FZoneLaneProfileRef & LaneProfileRef) const
```

AST · строки 113–116

```
115 Возвращает LaneProfiles.FindByPredicate([&LaneProfileRef](const FZoneLaneProfile& LaneProfile) -> bool { return LaneProfile.ID == LaneProfileRef.ID; })
```

<a id="sym-796551"></a>

## UZoneGraphSettings::GetLaneProfileByRef::__anonc65e1add0102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 115 · function

```
bool UZoneGraphSettings::GetLaneProfileByRef::__anonc65e1add0102(const FZoneLaneProfile& LaneProfile)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&LaneProfileRef]
115 Возвращает LaneProfile.ID == LaneProfileRef.ID
```

<a id="sym-796552"></a>

## UZoneGraphSettings::GetLaneProfileByID

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 118 · function

```
const FZoneLaneProfile * UZoneGraphSettings::GetLaneProfileByID(const FGuid & ID) const
```

AST · строки 118–121

```
120 Возвращает LaneProfiles.FindByPredicate([&ID](const FZoneLaneProfile& LaneProfile) -> bool { return LaneProfile.ID == ID; })
```

<a id="sym-796553"></a>

## UZoneGraphSettings::GetLaneProfileByID::__anonc65e1add0202

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 120 · function

```
bool UZoneGraphSettings::GetLaneProfileByID::__anonc65e1add0202(const FZoneLaneProfile& LaneProfile)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [&ID]
120 Возвращает LaneProfile.ID == ID
```

<a id="sym-796554"></a>

## UZoneGraphSettings::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 124 · function

```
void UZoneGraphSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 124–168

```
126 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
128 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
129 Объявляет — FProperty* MemberProperty = nullptr;
130 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
132   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
135 Если (MemberProperty && Property)
137   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UZoneGraphSettings, LaneProfiles))
139     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(MemberProperty->GetFName().ToString());
142     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
144       Если (LaneProfiles.IsValidIndex(ArrayIndex))
146         Записывает в LaneProfiles[ArrayIndex].ID значение FGuid::NewGuid()
147         Записывает в LaneProfiles[ArrayIndex].Name значение FName(LaneProfiles[ArrayIndex].Name.ToString() + TEXT(" Duplicate"))
151     Объявляет — FZoneLaneProfileRef ChangedLaneProfileRef;
152     Если (LaneProfiles.IsValidIndex(ArrayIndex))
154       Записывает в ChangedLaneProfileRef значение LaneProfiles[ArrayIndex]
157     Вызывает UE::ZoneGraphDelegates::OnZoneGraphLaneProfileChanged.Broadcast(ChangedLaneProfileRef)
159   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UZoneGraphSettings, Tags))
161     Вызывает UE::ZoneGraphDelegates::OnZoneGraphTagsChanged.Broadcast()
163   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UZoneGraphSettings, BuildSettings))
165     Вызывает UE::ZoneGraphDelegates::OnZoneGraphBuildSettingsChanged.Broadcast()
```

<a id="sym-796555"></a>

## UZoneGraphSettings::GetDefaultLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 170 · function

```
const FZoneLaneProfile * UZoneGraphSettings::GetDefaultLaneProfile() const
```

AST · строки 170–173

```
172 Возвращает LaneProfiles.Num() > 0 ? &LaneProfiles[0] : nullptr
```

<a id="sym-796556"></a>

## UZoneGraphSettings::GetTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 177 · function

```
TConstArrayView<FZoneGraphTagInfo> UZoneGraphSettings::GetTagInfos() const
```

AST · строки 177–180

```
179 Возвращает TConstArrayView<FZoneGraphTagInfo>(Tags, static_cast<int32>(EZoneGraphTags::MaxTags))
```

<a id="sym-796557"></a>

## UZoneGraphSettings::GetValidTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 182 · function

```
void UZoneGraphSettings::GetValidTagInfos(TArray<FZoneGraphTagInfo> & OutInfos) const
```

AST · строки 182–192

```
184 Цикл — for (int32 i = 0; i < static_cast<int32>(EZoneGraphTags::MaxTags); i++)
186   Объявляет — const FZoneGraphTagInfo& Info = Tags[i];
187   Если (Info.IsValid())
189     Вызывает OutInfos.Add(Info)
```

<a id="sym-796558"></a>

## UZoneGraphSettings::GetBuildHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSettings.cpp, строка 195 · function

```
uint32 UZoneGraphSettings::GetBuildHash() const
```

AST · строки 195–199

```
197 Объявляет — FZoneGraphObjectCRC32 Archive;
198 Возвращает Archive.Crc32(const_cast<UObject*>((const UObject*)this), 0)
```

<a id="sym-796559"></a>

## UZoneGraphSubsystem::UZoneGraphSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 21 · function

```
UZoneGraphSubsystem::UZoneGraphSubsystem()
```

AST · строки 21–24

```
22 Инициализирует — : bInitialized(false)
23 Пустое тело функции.
```

<a id="sym-796560"></a>

## UZoneGraphSubsystem::Initialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 26 · function

```
void UZoneGraphSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 26–40

```
28 Вызывает Super::Initialize(Collection)
30 Ветка препроцессора — #if WITH_EDITOR
31   Записывает в OnActorMovedHandle значение GEngine->OnActorMoved().AddUObject(this, &UZoneGraphSubsystem::OnActorMoved)
32   Записывает в OnRequestRebuildHandle значение UE::ZoneGraphDelegates::OnZoneGraphRequestRebuild.AddUObject(this, &UZoneGraphSubsystem::OnRequestRebuild)
37 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UZoneGraphSubsystem>())
39 Записывает в bInitialized значение true
```

<a id="sym-796561"></a>

## UZoneGraphSubsystem::PostInitialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 42 · function

```
void UZoneGraphSubsystem::PostInitialize()
```

AST · строки 42–48

```
44 Вызывает Super::PostInitialize()
47 Вызывает RegisterZoneGraphDataInstances()
```

<a id="sym-796562"></a>

## UZoneGraphSubsystem::Deinitialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 50 · function

```
void UZoneGraphSubsystem::Deinitialize()
```

AST · строки 50–62

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает GEngine->OnActorMoved().Remove(OnActorMovedHandle)
54   Вызывает OnActorMovedHandle.Reset()
55   Вызывает UE::ZoneGraphDelegates::OnZoneGraphRequestRebuild.Remove(OnRequestRebuildHandle)
56   Вызывает OnRequestRebuildHandle.Reset()
59 Записывает в bInitialized значение false
61 Вызывает Super::Deinitialize()
```

<a id="sym-796563"></a>

## UZoneGraphSubsystem::Tick

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 64 · function

```
void UZoneGraphSubsystem::Tick(float DeltaTime)
```

AST · строки 64–86

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Объявляет — const UWorld* World = GetWorld();
68   Если (!World->IsGameWorld())
70     Если (Builder.NeedsRebuild())
72       Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
73       Вызывает check(ZoneGraphSettings)
74       Если (ZoneGraphSettings->ShouldBuildZoneGraphWhileEditing())
76         Вызывает RebuildGraph()
80   Иначе
83     Вызывает ensureMsgf(!Builder.NeedsRebuild(), TEXT("Builder should not need update during game."))
```

<a id="sym-796564"></a>

## UZoneGraphSubsystem::GetStatId

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 88 · function

```
TStatId UZoneGraphSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UZoneGraphSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UZoneGraphSubsystem, STATGROUP_Tickables)
```

<a id="sym-796565"></a>

## UZoneGraphSubsystem::RegisterZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 93 · function

```
FZoneGraphDataHandle UZoneGraphSubsystem::RegisterZoneGraphData(AZoneGraphData & InZoneGraphData)
```

AST · строки 93–127

```
95 Если (!IsValid(&InZoneGraphData))
97   Возвращает FZoneGraphDataHandle()
100 Если (InZoneGraphData.IsRegistered())
102   Вызывает UE_LOGF(LogZoneGraph, Error, "Trying to register already registered ZoneGraphData \'%ls\'", *InZoneGraphData.GetName())
103   Возвращает FZoneGraphDataHandle()
106 Объявляет — FScopeLock Lock(&DataRegistrationSection);
108 Если (RegisteredZoneGraphData.FindByPredicate([&InZoneGraphData](const FRegisteredZoneGraphData& Item) { return Item.bInUse && Item.ZoneGraphData == &InZoneGraphData; }) != nullptr)
110   Вызывает UE_LOGF(LogZoneGraph, Error, "ZoneGraphData \'%ls\' already exists in RegisteredZoneGraphData.", *InZoneGraphData.GetName())
111   Возвращает FZoneGraphDataHandle()
114 Объявляет — const int32 Index = (ZoneGraphDataFreeList.Num() > 0) ? ZoneGraphDataFreeList.Pop(EAllowShrinking::No) : RegisteredZoneGraphData.AddDefaulted();
115 Объявляет — FRegisteredZoneGraphData& RegisteredData = RegisteredZoneGraphData[Index];
116 Вызывает RegisteredData.Reset(RegisteredData.Generation)
117 Записывает в RegisteredData.ZoneGraphData значение &InZoneGraphData
118 Записывает в RegisteredData.bInUse значение true
119 Вызывает check(Index < int32(MAX_uint16))
120 Объявляет — const FZoneGraphDataHandle ResultHandle = FZoneGraphDataHandle(uint16(Index), uint16(RegisteredData.Generation));
122 Вызывает InZoneGraphData.OnRegistered(ResultHandle)
124 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Broadcast(RegisteredData.ZoneGraphData)
126 Возвращает ResultHandle
```

<a id="sym-796566"></a>

## UZoneGraphSubsystem::RegisterZoneGraphData::__anonee3bd31b0102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 108 · function

```
UZoneGraphSubsystem::RegisterZoneGraphData::__anonee3bd31b0102(const FRegisteredZoneGraphData& Item)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&InZoneGraphData]
108 Возвращает Item.bInUse && Item.ZoneGraphData == &InZoneGraphData
```

<a id="sym-796567"></a>

## UZoneGraphSubsystem::UnregisterZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 129 · function

```
void UZoneGraphSubsystem::UnregisterZoneGraphData(AZoneGraphData & InZoneGraphData)
```

AST · строки 129–143

```
131 Объявляет — FScopeLock Lock(&DataRegistrationSection);
133 Объявляет — const int32 Index = RegisteredZoneGraphData.IndexOfByPredicate([&InZoneGraphData](const FRegisteredZoneGraphData& Item) { return Item.bInUse && Item.ZoneGraphData == &InZoneGraphData; });
134 Если (Index == INDEX_NONE)
136   Вызывает UE_LOGF(LogZoneGraph, Error, "Trying to remove ZoneGraphData \'%ls\' that does not exists in RegisteredZoneGraphData.", *InZoneGraphData.GetName())
137   Завершает вызов без значения
140 Вызывает RemoveRegisteredDataItem(Index)
142 Вызывает InZoneGraphData.OnUnregistered()
```

<a id="sym-796568"></a>

## UZoneGraphSubsystem::UnregisterZoneGraphData::__anonee3bd31b0202

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 133 · function

```
UZoneGraphSubsystem::UnregisterZoneGraphData::__anonee3bd31b0202(const FRegisteredZoneGraphData& Item)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [&InZoneGraphData]
133 Возвращает Item.bInUse && Item.ZoneGraphData == &InZoneGraphData
```

<a id="sym-796569"></a>

## UZoneGraphSubsystem::RemoveRegisteredDataItem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 145 · function

```
void UZoneGraphSubsystem::RemoveRegisteredDataItem(const int32 Index)
```

AST · строки 145–156

```
147 Объявляет — FRegisteredZoneGraphData& RegisteredData = RegisteredZoneGraphData[Index];
148 Вызывает check(int32(RegisteredData.Generation + 1) < int32(MAX_uint16))
150 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Broadcast(RegisteredData.ZoneGraphData)
152 Вызывает RegisteredData.Reset(RegisteredData.Generation + 1)
155 Вызывает ZoneGraphDataFreeList.Add(Index)
```

<a id="sym-796570"></a>

## UZoneGraphSubsystem::UnregisterStaleZoneGraphDataInstances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 158 · function

```
void UZoneGraphSubsystem::UnregisterStaleZoneGraphDataInstances()
```

AST · строки 158–180

```
161 Цикл — for (int32 Index = 0; Index < RegisteredZoneGraphData.Num(); Index++)
163   Если (RegisteredZoneGraphData[Index].bInUse)
165     Объявляет — const AZoneGraphData* ZoneGraphData = RegisteredZoneGraphData[Index].ZoneGraphData;
166     Если (!IsValid(ZoneGraphData))
168       Вызывает UE_LOGF(LogZoneGraph, Error, "Removing stale ZoneGraphData \'%ls\' that does not exists in RegisteredZoneGraphData.", *GetNameSafe(ZoneGraphData))
169       Вызывает RemoveRegisteredDataItem(Index)
170       Операция — Index--
172     Иначе
172       Если (!ZoneGraphData->IsRegistered())
174         Вызывает UE_LOGF(LogZoneGraph, Error, "Removing unregistered ZoneGraphData \'%ls\' that does not exists in RegisteredZoneGraphData.", *GetNameSafe(ZoneGraphData))
175         Вызывает RemoveRegisteredDataItem(Index)
176         Операция — Index--
```

<a id="sym-796571"></a>

## UZoneGraphSubsystem::RegisterZoneGraphDataInstances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 182 · function

```
void UZoneGraphSubsystem::RegisterZoneGraphDataInstances()
```

AST · строки 182–195

```
184 Объявляет — UWorld* World = GetWorld();
187 Цикл — for (TActorIterator<AZoneGraphData> It(World); It; ++It)
189   Объявляет — AZoneGraphData* ZoneGraphData = (*It);
190   Если (ZoneGraphData != nullptr && IsValidChecked(ZoneGraphData) == true && ZoneGraphData->IsRegistered() == false)
192     Вызывает RegisterZoneGraphData(*ZoneGraphData)
```

<a id="sym-796572"></a>

## UZoneGraphSubsystem::OnActorMoved

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 198 · function

```
void UZoneGraphSubsystem::OnActorMoved(AActor * Actor)
```

AST · строки 198–207

```
200 Если (Actor != nullptr)
202   Если (UZoneShapeComponent* ShapeComp = Actor->FindComponentByClass<UZoneShapeComponent>())
204     Вызывает Builder.OnZoneShapeComponentChanged(*ShapeComp)
```

<a id="sym-796573"></a>

## UZoneGraphSubsystem::OnRequestRebuild

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 209 · function

```
void UZoneGraphSubsystem::OnRequestRebuild()
```

AST · строки 209–218

```
211 Вызывает RebuildGraph(true /*bForceRebuild*/)
214 Если (GCurrentLevelEditingViewportClient)
216   Вызывает GCurrentLevelEditingViewportClient->Invalidate()
```

<a id="sym-796574"></a>

## UZoneGraphSubsystem::SpawnMissingZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 220 · function

```
void UZoneGraphSubsystem::SpawnMissingZoneGraphData()
```

AST · строки 220–258

```
225 Объявляет — TSet<ULevel*> SupportedLevels;
226 Перебор — for (const FZoneGraphBuilderRegisteredComponent& Registered : Builder.GetRegisteredZoneShapeComponents())
228   Если (Registered.Component)
230     Если (ULevel* OwningLevel = Registered.Component->GetComponentLevel())
232       Вызывает SupportedLevels.Add(OwningLevel)
238 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
240   Если (RegisteredData.ZoneGraphData)
242     Если (const ULevel* Level = RegisteredData.ZoneGraphData->GetLevel())
244       Вызывает SupportedLevels.Remove(Level)
249 Объявляет — UWorld* World = GetWorld();
252 Перебор — for (ULevel* Level : SupportedLevels)
254   Объявляет — FActorSpawnParameters SpawnInfo;
255   Записывает в SpawnInfo.OverrideLevel значение Level
256   Вызывает World->SpawnActor<AZoneGraphData>(AZoneGraphData::StaticClass(), SpawnInfo)
```

<a id="sym-796575"></a>

## UZoneGraphSubsystem::RebuildGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 260 · function

```
void UZoneGraphSubsystem::RebuildGraph(const bool bForceRebuild)
```

AST · строки 260–281

```
262 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UZoneGraphSubsystem::RebuildGraph)
265 Вызывает UnregisterStaleZoneGraphDataInstances()
266 Вызывает RegisterZoneGraphDataInstances()
267 Вызывает SpawnMissingZoneGraphData()
269 Объявляет — TArray<AZoneGraphData*> AllZoneGraphData;
270 Вызывает AllZoneGraphData.Reserve(RegisteredZoneGraphData.Num())
272 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
274   Если (RegisteredData.ZoneGraphData)
276     Вызывает AllZoneGraphData.Add(RegisteredData.ZoneGraphData)
280 Вызывает Builder.BuildAll(AllZoneGraphData, bForceRebuild)
```

<a id="sym-796576"></a>

## UZoneGraphSubsystem::GetZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 286 · function

```
const AZoneGraphData * UZoneGraphSubsystem::GetZoneGraphData(const FZoneGraphDataHandle DataHandle) const
```

AST · строки 286–293

```
288 Если (int32(DataHandle.Index) < RegisteredZoneGraphData.Num() && int32(DataHandle.Generation) == RegisteredZoneGraphData[DataHandle.Index].Generation)
290   Возвращает RegisteredZoneGraphData[DataHandle.Index].ZoneGraphData
292 Возвращает nullptr
```

<a id="sym-796577"></a>

## UZoneGraphSubsystem::FindNearestLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 295 · function

```
bool UZoneGraphSubsystem::FindNearestLane(const FBox & QueryBounds,const FZoneGraphTagFilter TagFilter,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

AST · строки 295–326

```
297 Объявляет — bool bResult = false;
298 Объявляет — float MinDistanceSqr = QueryBounds.GetExtent().SizeSquared();
300 Вызывает OutLaneLocation.Reset()
302 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
304   Если (RegisteredData.ZoneGraphData)
306     Объявляет — const FZoneGraphStorage& Storage = RegisteredData.ZoneGraphData->GetStorage();
307     Если (QueryBounds.Intersect(Storage.Bounds))
309       Объявляет — float DistanceSqr = 0.0f;
310       Объявляет — FZoneGraphLaneLocation LaneLocation;
311       Если (UE::ZoneGraph::Query::FindNearestLane(Storage, QueryBounds, TagFilter, LaneLocation, DistanceSqr))
313         Если (DistanceSqr < MinDistanceSqr)
315           Записывает в MinDistanceSqr значение DistanceSqr
316           Записывает в OutDistanceSqr значение DistanceSqr
317           Записывает в OutLaneLocation значение LaneLocation
318           Записывает в bResult значение true
325 Возвращает bResult
```

<a id="sym-796578"></a>

## UZoneGraphSubsystem::FindOverlappingLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 328 · function

```
bool UZoneGraphSubsystem::FindOverlappingLanes(const FBox & QueryBounds,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneHandle> & OutLanes) const
```

AST · строки 328–351

```
330 Объявляет — bool bResult = false;
332 Вызывает OutLanes.Reset()
334 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
336   Если (RegisteredData.ZoneGraphData)
338     Объявляет — const FZoneGraphStorage& Storage = RegisteredData.ZoneGraphData->GetStorage();
339     Если (QueryBounds.Intersect(Storage.Bounds))
341       Если (UE::ZoneGraph::Query::FindOverlappingLanes(Storage, QueryBounds, TagFilter, OutLanes))
343         Записывает в bResult значение true
349 Возвращает bResult
```

<a id="sym-796579"></a>

## UZoneGraphSubsystem::FindLaneOverlaps

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 353 · function

```
bool UZoneGraphSubsystem::FindLaneOverlaps(const FVector & Center,const float Radius,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneSection> & OutLaneSections) const
```

AST · строки 353–377

```
355 Объявляет — bool bResult = false;
357 Вызывает OutLaneSections.Reset()
359 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
361   Если (RegisteredData.ZoneGraphData)
363     Объявляет — const FZoneGraphStorage& Storage = RegisteredData.ZoneGraphData->GetStorage();
364     Объявляет — FBox Bounds(Center, Center);
365     Записывает в Bounds значение Bounds.ExpandBy(Radius)
366     Если (Bounds.Intersect(Storage.Bounds))
368       Если (UE::ZoneGraph::Query::FindLaneOverlaps(Storage, Center, Radius, TagFilter, OutLaneSections))
370         Записывает в bResult значение true
376 Возвращает bResult
```

<a id="sym-796580"></a>

## UZoneGraphSubsystem::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 379 · function

```
bool UZoneGraphSubsystem::AdvanceLaneLocation(const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,FZoneGraphLaneLocation & OutLaneLocation) const
```

AST · строки 379–383

```
381 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(InLaneLocation.LaneHandle.DataHandle);
382 Возвращает Data && UE::ZoneGraph::Query::AdvanceLaneLocation(Data->GetStorage(), InLaneLocation, AdvanceDistance, OutLaneLocation)
```

<a id="sym-796581"></a>

## UZoneGraphSubsystem::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 385 · function

```
bool UZoneGraphSubsystem::CalculateLocationAlongLane(const FZoneGraphLaneHandle LaneHandle,const float Distance,FZoneGraphLaneLocation & OutLaneLocation) const
```

AST · строки 385–389

```
387 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
388 Возвращает Data && UE::ZoneGraph::Query::CalculateLocationAlongLane(Data->GetStorage(), LaneHandle, Distance, OutLaneLocation)
```

<a id="sym-796582"></a>

## UZoneGraphSubsystem::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 391 · function

```
bool UZoneGraphSubsystem::FindNearestLocationOnLane(const FZoneGraphLaneHandle LaneHandle,const FBox & Bounds,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

AST · строки 391–395

```
393 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
394 Возвращает Data && UE::ZoneGraph::Query::FindNearestLocationOnLane(Data->GetStorage(), LaneHandle, Bounds, OutLaneLocation, OutDistanceSqr)
```

<a id="sym-796583"></a>

## UZoneGraphSubsystem::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 397 · function

```
bool UZoneGraphSubsystem::FindNearestLocationOnLane(const FZoneGraphLaneHandle LaneHandle,const FVector & Center,const float Range,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

AST · строки 397–401

```
399 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
400 Возвращает Data && UE::ZoneGraph::Query::FindNearestLocationOnLane(Data->GetStorage(), LaneHandle, Center, Range, OutLaneLocation, OutDistanceSqr)
```

<a id="sym-796584"></a>

## UZoneGraphSubsystem::IsLaneValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 403 · function

```
bool UZoneGraphSubsystem::IsLaneValid(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 403–407

```
405 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
406 Возвращает Data && LaneHandle.Index < Data->GetStorage().Lanes.Num()
```

<a id="sym-796585"></a>

## UZoneGraphSubsystem::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 409 · function

```
bool UZoneGraphSubsystem::GetLaneLength(const FZoneGraphLaneHandle LaneHandle,float & OutLength) const
```

AST · строки 409–413

```
411 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
412 Возвращает Data && UE::ZoneGraph::Query::GetLaneLength(Data->GetStorage(), LaneHandle, OutLength)
```

<a id="sym-796586"></a>

## UZoneGraphSubsystem::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 415 · function

```
bool UZoneGraphSubsystem::GetLaneWidth(const FZoneGraphLaneHandle LaneHandle,float & OutWidth) const
```

AST · строки 415–419

```
417 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
418 Возвращает Data && UE::ZoneGraph::Query::GetLaneWidth(Data->GetStorage(), LaneHandle, OutWidth)
```

<a id="sym-796587"></a>

## UZoneGraphSubsystem::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 421 · function

```
bool UZoneGraphSubsystem::GetLaneTags(const FZoneGraphLaneHandle LaneHandle,FZoneGraphTagMask & OutTags) const
```

AST · строки 421–425

```
423 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
424 Возвращает Data && UE::ZoneGraph::Query::GetLaneTags(Data->GetStorage(), LaneHandle, OutTags)
```

<a id="sym-796588"></a>

## UZoneGraphSubsystem::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 427 · function

```
bool UZoneGraphSubsystem::GetLinkedLanes(const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes) const
```

AST · строки 427–431

```
429 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
430 Возвращает Data && UE::ZoneGraph::Query::GetLinkedLanes(Data->GetStorage(), LaneHandle, Types, IncludeFlags, ExcludeFlags, OutLinkedLanes)
```

<a id="sym-796589"></a>

## UZoneGraphSubsystem::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 433 · function

```
bool UZoneGraphSubsystem::GetFirstLinkedLane(const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane) const
```

AST · строки 433–437

```
435 Объявляет — const AZoneGraphData* Data = GetZoneGraphData(LaneHandle.DataHandle);
436 Возвращает Data && UE::ZoneGraph::Query::GetFirstLinkedLane(Data->GetStorage(), LaneHandle, Types, IncludeFlags, ExcludeFlags, OutLinkedLane)
```

<a id="sym-796590"></a>

## UZoneGraphSubsystem::GetTagByName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 439 · function

```
FZoneGraphTag UZoneGraphSubsystem::GetTagByName(FName TagName) const
```

AST · строки 439–453

```
441 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
443   Объявляет — const TConstArrayView<FZoneGraphTagInfo> Infos = ZoneGraphSettings->GetTagInfos();
444   Перебор — for (const FZoneGraphTagInfo& Info : Infos)
446     Если (Info.Name == TagName)
448       Возвращает Info.Tag
452 Возвращает FZoneGraphTag::None
```

<a id="sym-796591"></a>

## UZoneGraphSubsystem::GetCombinedBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 455 · function

```
FBox UZoneGraphSubsystem::GetCombinedBounds() const
```

AST · строки 455–469

```
457 Объявляет — FBox CombinedBounds(ForceInit);
459 Перебор — for (const FRegisteredZoneGraphData& RegisteredData : RegisteredZoneGraphData)
461   Если (RegisteredData.ZoneGraphData)
463     Объявляет — const FZoneGraphStorage& Storage = RegisteredData.ZoneGraphData->GetStorage();
464     Обновляет CombinedBounds операцией += с Storage.Bounds
468 Возвращает CombinedBounds
```

<a id="sym-796592"></a>

## UZoneGraphSubsystem::GetTagName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 471 · function

```
FName UZoneGraphSubsystem::GetTagName(FZoneGraphTag Tag) const
```

AST · строки 471–482

```
473 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
475   Объявляет — const TConstArrayView<FZoneGraphTagInfo> Infos = ZoneGraphSettings->GetTagInfos();
476   Если (int32(Tag.Get()) < Infos.Num())
478     Возвращает Infos[Tag.Get()].Name
481 Возвращает FName()
```

<a id="sym-796593"></a>

## UZoneGraphSubsystem::GetTagInfo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 484 · function

```
const FZoneGraphTagInfo * UZoneGraphSubsystem::GetTagInfo(FZoneGraphTag Tag) const
```

AST · строки 484–495

```
486 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
488   Объявляет — const TConstArrayView<FZoneGraphTagInfo> Infos = ZoneGraphSettings->GetTagInfos();
489   Если (int32(Tag.Get()) < Infos.Num())
491     Возвращает &Infos[Tag.Get()]
494 Возвращает nullptr
```

<a id="sym-796594"></a>

## UZoneGraphSubsystem::GetTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphSubsystem.cpp, строка 497 · function

```
TConstArrayView<FZoneGraphTagInfo> UZoneGraphSubsystem::GetTagInfos() const
```

AST · строки 497–504

```
499 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
501   Возвращает ZoneGraphSettings->GetTagInfos()
503 Возвращает TConstArrayView<FZoneGraphTagInfo>()
```

<a id="sym-796595"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogZoneGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-796596"></a>

## FZoneLaneDesc::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 18 · function

```
bool FZoneLaneDesc::operator ==(const FZoneLaneDesc & Other) const
```

AST · строки 18–21

```
20 Возвращает Width == Other.Width && Direction == Other.Direction && Tags == Other.Tags
```

<a id="sym-796597"></a>

## FZoneShapePoint::GetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 23 · function

```
FVector FZoneShapePoint::GetInControlPoint() const
```

AST · строки 23–26

```
25 Возвращает Position + Rotation.RotateVector(FVector::BackwardVector) * TangentLength
```

<a id="sym-796598"></a>

## FZoneShapePoint::GetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 29 · function

```
FVector FZoneShapePoint::GetOutControlPoint() const
```

AST · строки 29–32

```
31 Возвращает Position + Rotation.RotateVector(FVector::ForwardVector) * TangentLength
```

<a id="sym-796599"></a>

## FZoneShapePoint::SetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 34 · function

```
void FZoneShapePoint::SetInControlPoint(const FVector & InPoint)
```

AST · строки 34–41

```
36 Объявляет — const FVector Tangent = Position - InPoint;
37 Объявляет — const FRotator NewRotation = Tangent.Rotation();
38 Записывает в Rotation.Pitch значение NewRotation.Pitch
39 Записывает в Rotation.Yaw значение NewRotation.Yaw
40 Записывает в TangentLength значение Tangent.Size()
```

<a id="sym-796600"></a>

## FZoneShapePoint::SetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 43 · function

```
void FZoneShapePoint::SetOutControlPoint(const FVector & InPoint)
```

AST · строки 43–50

```
45 Объявляет — const FVector Tangent = InPoint - Position;
46 Объявляет — const FRotator NewRotation = Tangent.Rotation();
47 Записывает в Rotation.Pitch значение NewRotation.Pitch
48 Записывает в Rotation.Yaw значение NewRotation.Yaw
49 Записывает в TangentLength значение Tangent.Size()
```

<a id="sym-796601"></a>

## FZoneShapePoint::GetLaneProfileLeft

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 52 · function

```
FVector FZoneShapePoint::GetLaneProfileLeft() const
```

AST · строки 52–55

```
54 Возвращает Position + Rotation.RotateVector(FVector::LeftVector) * TangentLength
```

<a id="sym-796602"></a>

## FZoneShapePoint::GetLaneProfileRight

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 57 · function

```
FVector FZoneShapePoint::GetLaneProfileRight() const
```

AST · строки 57–60

```
59 Возвращает Position + Rotation.RotateVector(FVector::RightVector) * TangentLength
```

<a id="sym-796603"></a>

## FZoneShapePoint::SetLaneProfileLeft

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 62 · function

```
void FZoneShapePoint::SetLaneProfileLeft(const FVector & InPoint)
```

AST · строки 62–69

```
64 Объявляет — const FVector Tangent = Position - InPoint;
65 Объявляет — const FRotator NewRotation = Tangent.Rotation();
66 Записывает в Rotation.Pitch значение NewRotation.Pitch
67 Записывает в Rotation.Yaw значение NewRotation.Yaw + 90.0f
68 Записывает в TangentLength значение Tangent.Size()
```

<a id="sym-796604"></a>

## FZoneShapePoint::SetLaneProfileRight

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 71 · function

```
void FZoneShapePoint::SetLaneProfileRight(const FVector & InPoint)
```

AST · строки 71–78

```
73 Объявляет — const FVector Tangent = InPoint - Position;
74 Объявляет — const FRotator NewRotation = Tangent.Rotation();
75 Записывает в Rotation.Pitch значение NewRotation.Pitch
76 Записывает в Rotation.Yaw значение NewRotation.Yaw + 90.0f
77 Записывает в TangentLength значение Tangent.Size()
```

<a id="sym-796605"></a>

## FZoneShapePoint::SetRotationFromForwardAndUp

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 80 · function

```
void FZoneShapePoint::SetRotationFromForwardAndUp(const FVector & Forward,const FVector & Up)
```

AST · строки 80–88

```
83 Записывает в Rotation значение Forward.Rotation()
86 Объявляет — const FVector LocalUp = Rotation.Quaternion().UnrotateVector(Up);
87 Записывает в Rotation.Roll значение FMath::RadiansToDegrees(FMath::Atan2(LocalUp.Y, LocalUp.Z))
```

<a id="sym-796606"></a>

## FZoneGraphStorage::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 91 · function

```
void FZoneGraphStorage::Reset()
```

AST · строки 91–102

```
93 Вызывает Zones.Reset()
94 Вызывает Lanes.Reset()
95 Вызывает BoundaryPoints.Reset()
96 Вызывает LanePoints.Reset()
97 Вызывает LaneUpVectors.Reset()
98 Вызывает LaneTangentVectors.Reset()
99 Вызывает LanePointProgressions.Reset()
100 Вызывает LaneLinks.Reset()
101 Вызывает Bounds.Init()
```

<a id="sym-796607"></a>

## FZoneLaneProfile::IsSymmetrical

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 104 · function

```
bool FZoneLaneProfile::IsSymmetrical() const
```

AST · строки 104–129

```
106 Объявляет — const int32 NumLanes = Lanes.Num();
107 Объявляет — int32 First = 0;
108 Объявляет — int32 Last = NumLanes - 1;
109 Объявляет — bool bIsSymmetrical = true;
110 Цикл с условием — while (First < Last)
112   Объявляет — const FZoneLaneDesc& FirstLane = Lanes[First];
113   Объявляет — const FZoneLaneDesc& LastLane = Lanes[Last];
116   Объявляет — const bool bAreReverseCompatible = FMath::IsNearlyEqual(FirstLane.Width, LastLane.Width) && FirstLane.Tags == LastLane.Tags && FirstLane.Direction != LastLane.Direction;
120   Если (!bAreReverseCompatible)
122     Записывает в bIsSymmetrical значение false
123     Выходит из ближайшего цикла или switch — break;
125   Операция — First++
126   Операция — Last--
128 Возвращает bIsSymmetrical
```

<a id="sym-796608"></a>

## FZoneLaneProfile::ReverseLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 131 · function

```
void FZoneLaneProfile::ReverseLanes()
```

AST · строки 131–138

```
133 Вызывает Algo::Reverse(Lanes)
134 Перебор — for (FZoneLaneDesc& Lane : Lanes)
136   Записывает в Lane.Direction значение Lane.Direction == EZoneLaneDirection::Forward ? EZoneLaneDirection::Backward : EZoneLaneDirection::Forward
```

<a id="sym-796609"></a>

## FZoneGraphBuildSettings::GetLaneTessellationTolerance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 140 · function

```
float FZoneGraphBuildSettings::GetLaneTessellationTolerance(const FZoneGraphTagMask LaneTags) const
```

AST · строки 140–153

```
142 Объявляет — float Tolerance = CommonTessellationTolerance;
144 Перебор — for (const FZoneGraphTessellationSettings& Settings : SpecificTessellationTolerances)
146   Если (Settings.LaneFilter.Pass(LaneTags))
148     Записывает в Tolerance значение Settings.TessellationTolerance
149     Выходит из ближайшего цикла или switch — break;
152 Возвращает Tolerance
```

<a id="sym-796610"></a>

## FZoneGraphBuildSettings::GetConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 155 · function

```
EZoneShapeLaneConnectionRestrictions FZoneGraphBuildSettings::GetConnectionRestrictions(const FZoneGraphTagMask ZoneTags,const FZoneLaneProfileRef & SourceLaneProfile,const int32 SourceOutgoingConnection,const FZoneLaneProfileRef & DestinationLaneProfile,const int32 DestinationIncomingConnection) const
```

AST · строки 155–191

```
159 Объявляет — EZoneShapeLaneConnectionRestrictions Result = EZoneShapeLaneConnectionRestrictions::None;
161 Объявляет — auto DoesEntryCountMatch = [](const EZoneGraphLaneRoutingCountRule Rule, const int32 Count) -> bool { switch (Rule) { case EZoneGraphLaneRoutingCountRule::Any: return true; case EZoneGraphLaneRoutingCountRule::One: return Count == 1; case EZoneGraphLaneRoutingCountRule::Many: return Count > 1; default: checkf(false, TEXT("Unhandled case %s"), *StaticEnum<EZoneGraphLaneRoutingCountRule>()->GetNameStringByValue(int64(Rule))); } return false; };
177 Перебор — for (const FZoneGraphLaneRoutingRule& Rule : PolygonRoutingRules)
179   Если (Rule.bEnabled && Rule.ZoneTagFilter.Pass(ZoneTags) && Rule.SourceLaneProfile == SourceLaneProfile && Rule.DestinationLaneProfile == DestinationLaneProfile && DoesEntryCountMatch(Rule.SourceOutgoingConnections, SourceOutgoingConnection) && DoesEntryCountMatch(Rule.DestinationIncomingConnections, DestinationIncomingConnection))
186     Обновляет Result операцией |= с EZoneShapeLaneConnectionRestrictions(Rule.ConnectionRestrictions)
190 Возвращает Result
```

<a id="sym-796611"></a>

## FZoneGraphBuildSettings::GetConnectionRestrictions::__anon46c4cee10102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneGraphTypes.cpp, строка 162 · function

```
bool FZoneGraphBuildSettings::GetConnectionRestrictions::__anon46c4cee10102(const EZoneGraphLaneRoutingCountRule Rule, const int32 Count)
```

Лямбда AST · строки 162–175

```
161 Захват лямбды — []
163 Выбор ветви — switch (Rule)
165   Ветка EZoneGraphLaneRoutingCountRule::Any
166     Возвращает true
167   Ветка EZoneGraphLaneRoutingCountRule::One
168     Возвращает Count == 1
169   Ветка EZoneGraphLaneRoutingCountRule::Many
170     Возвращает Count > 1
171   Ветка default
172     Вызывает checkf(false, TEXT("Unhandled case %s"), *StaticEnum<EZoneGraphLaneRoutingCountRule>()->GetNameStringByValue(int64(Rule)))
174 Возвращает false
```

<a id="sym-796612"></a>

## AZoneShape::AZoneShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeActor.cpp, строка 9 · function

```
AZoneShape::AZoneShape(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–22

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ShapeComponent значение CreateDefaultSubobject<UZoneShapeComponent>(TEXT("ShapeComp"))
14 Записывает в RootComponent значение ShapeComponent
16 Вызывает SetHidden(true)
17 Вызывает SetCanBeDamaged(false)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-796613"></a>

## UZoneShapeComponent::UZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 24 · function

```
UZoneShapeComponent::UZoneShapeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–48

```
25 Инициализирует — : UPrimitiveComponent(ObjectInitializer) , ShapeType(FZoneShapeType::Spline)
28 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Записывает в HitProxyPriority значение HPP_Wireframe
35 Вызывает Points.Emplace(FVector(-400, 0, 0))
36 Вызывает Points.Emplace(FVector(400, 0, 0))
38 Ветка препроцессора — #if WITH_EDITOR
39   Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
40   Если (ZoneGraphSettings)
42     Если (const FZoneLaneProfile* NewLaneProfile = ZoneGraphSettings->GetDefaultLaneProfile())
44       Записывает в LaneProfile значение *NewLaneProfile
```

<a id="sym-796614"></a>

## UZoneShapeComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 50 · function

```
void UZoneShapeComponent::OnRegister()
```

AST · строки 50–72

```
52 Вызывает Super::OnRegister()
54 Ветка препроцессора — #if WITH_EDITOR
56   Объявляет — const UWorld* World = GetWorld();
57   Если (!World->IsGameWorld() && HasAnyFlags(RF_ClassDefaultObject) == false)
59     Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
61       Вызывает ZoneGraph->GetBuilder().RegisterZoneShapeComponent(*this)
65   Записывает в OnLaneProfileChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphLaneProfileChanged.AddUObject(this, &UZoneShapeComponent::OnLaneProfileChanged)
69   Вызывает UpdateMatingConnectedShapes()
```

<a id="sym-796615"></a>

## UZoneShapeComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 74 · function

```
void UZoneShapeComponent::OnUnregister()
```

AST · строки 74–91

```
76 Вызывает Super::OnUnregister()
78 Ветка препроцессора — #if WITH_EDITOR
80   Объявляет — const UWorld* World = GetWorld();
81   Если (!World->IsGameWorld() && HasAnyFlags(RF_ClassDefaultObject) == false)
83     Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
85       Вызывает ZoneGraph->GetBuilder().UnregisterZoneShapeComponent(*this)
89   Вызывает UE::ZoneGraphDelegates::OnZoneGraphLaneProfileChanged.Remove(OnLaneProfileChangedHandle)
```

<a id="sym-796616"></a>

## UZoneShapeComponent::Serialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 93 · function

```
void UZoneShapeComponent::Serialize(FArchive & Ar)
```

AST · строки 93–98

```
95 Вызывает Super::Serialize(Ar)
97 Вызывает Ar.UsingCustomVersion(FZoneShapeCustomVersion::GUID)
```

<a id="sym-796617"></a>

## UZoneShapeComponent::PostLoad

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 100 · function

```
void UZoneShapeComponent::PostLoad()
```

AST · строки 100–170

```
102 Вызывает Super::PostLoad()
104 Объявляет — const int32 CurrentVersion = GetLinkerCustomVersion(FZoneShapeCustomVersion::GUID);
106 Если (CurrentVersion < FZoneShapeCustomVersion::AddedRoll)
109   Объявляет — const int32 NumPoints = Points.Num();
110   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
112     Объявляет — FZoneShapePoint& Point = Points[PointIndex];
113     Если (Point.Type == FZoneShapePointType::Sharp)
115       Объявляет — int32 PrevPointIndex = 0, NextPointIndex = 0;
116       Если (IsShapeClosed())
118         Записывает в PrevPointIndex значение (PointIndex + NumPoints - 1) % NumPoints
119         Записывает в NextPointIndex значение (PointIndex + 1) % NumPoints
121       Иначе
123         Записывает в PrevPointIndex значение PointIndex - 1
124         Записывает в NextPointIndex значение PointIndex + 1
126       Объявляет — const FVector PrevPosition = PrevPointIndex >= 0 ? Points[PrevPointIndex].OutControlPoint_DEPRECATED : Point.Position;
127       Объявляет — const FVector NextPosition = NextPointIndex < NumPoints ? Points[NextPointIndex].InControlPoint_DEPRECATED : Point.Position;
128       Объявляет — const FVector Tangent = NextPosition - PrevPosition;
129       Записывает в Point.Rotation значение Tangent.Rotation()
131     Иначе
131       Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::AutoBezier)
133         Вызывает Point.SetInControlPoint(Point.InControlPoint_DEPRECATED)
135       Иначе
135         Если (Point.Type == FZoneShapePointType::LaneProfile)
137           Вызывает Point.SetLaneProfileLeft(Point.InControlPoint_DEPRECATED)
143 Если (ShapeType == FZoneShapeType::Polygon)
145   Объявляет — bool bNeedsUpdate = false;
146   Объявляет — TArray<FZoneLaneProfile> LaneProfiles;
147   Вызывает GetPolygonLaneProfiles(LaneProfiles)
149   Объявляет — const int32 NumPoints = GetNumPoints();
150   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
152     Объявляет — const FZoneShapePoint& Point = Points[PointIndex];
153     Если (Point.Type == FZoneShapePointType::LaneProfile)
155       Объявляет — const float ExpectedWidth = LaneProfiles[PointIndex].GetLanesTotalWidth() * 0.5f;
156       Если (!FMath::IsNearlyEqual(Point.TangentLength, ExpectedWidth))
158         Записывает в bNeedsUpdate значение true
159         Выходит из ближайшего цикла или switch — break;
163   Если (bNeedsUpdate)
165     Вызывает UpdateShape()
169 Вызывает UpdateShapeConnectors()
```

<a id="sym-796618"></a>

## UZoneShapeComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 172 · function

```
FBoxSphereBounds UZoneShapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 172–224

```
174 Объявляет — FBox BoundingBox(EForceInit::ForceInit);
176 Объявляет — const int32 NumPoints = GetNumPoints();
177 Если (NumPoints > 1)
179   Объявляет — int StartIdx = IsShapeClosed() ? (NumPoints - 1) : 0;
180   Объявляет — int Idx = IsShapeClosed() ? 0 : 1;
182   Объявляет — FVector StartPoint = LocalToWorld.TransformPosition(Points[StartIdx].Position);
184   Цикл с условием — while (Idx < NumPoints)
186     Объявляет — const FVector StartControlPoint = LocalToWorld.TransformPosition(Points[StartIdx].GetOutControlPoint());
187     Объявляет — const FVector EndControlPoint = LocalToWorld.TransformPosition(Points[Idx].GetInControlPoint());
188     Объявляет — const FVector EndPoint = LocalToWorld.TransformPosition(Points[Idx].Position);
190     Объявляет — const FBox SegmentBounds = UE::CubicBezier::CalcBounds(StartPoint, StartControlPoint, EndControlPoint, EndPoint);
191     Обновляет BoundingBox операцией += с SegmentBounds
193     Записывает в StartPoint значение EndPoint
194     Записывает в StartIdx значение Idx
195     Операция — Idx++
199   Объявляет — float ConservativeRadius = 0.0f;
200   Если (ShapeType == FZoneShapeType::Spline)
202     Объявляет — FZoneLaneProfile SplineLaneProfile;
203     Вызывает GetSplineLaneProfile(SplineLaneProfile)
204     Записывает в ConservativeRadius значение SplineLaneProfile.GetLanesTotalWidth() * 0.5f
206   Иначе
206     Если (ShapeType == FZoneShapeType::Polygon)
208       Объявляет — TArray<FZoneLaneProfile> PolyLaneProfiles;
209       Вызывает GetPolygonLaneProfiles(PolyLaneProfiles)
211       Перебор — for (const FZoneLaneProfile& Profile : PolyLaneProfiles)
213         Записывает в ConservativeRadius значение FMath::Max(ConservativeRadius, Profile.GetLanesTotalWidth() * 0.5f)
216     Иначе
218       Вызывает ensureMsgf(false, TEXT("Missing calc bounds for shape type %d"), (int32)(ShapeType))
220   Записывает в BoundingBox значение BoundingBox.ExpandBy(ConservativeRadius)
223 Возвращает BoundingBox
```

<a id="sym-796619"></a>

## UZoneShapeComponent::UpdateShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 226 · function

```
void UZoneShapeComponent::UpdateShape()
```

AST · строки 226–282

```
228 Объявляет — const int32 NumPoints = Points.Num();
230 Объявляет — bool bUpdatePerPointLaneProfiles = false;
232 Если (ShapeType == FZoneShapeType::Polygon)
235   Объявляет — TArray<FZoneLaneProfile> LaneProfiles;
236   Вызывает GetPolygonLaneProfiles(LaneProfiles)
238   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
240     Объявляет — FZoneShapePoint& Point = Points[PointIndex];
241     Если (Point.Type == FZoneShapePointType::LaneProfile)
243       Записывает в Point.TangentLength значение LaneProfiles[PointIndex].GetLanesTotalWidth() * 0.5f
245     Иначе
248       Если (Points[PointIndex].LaneProfile != FZoneShapePoint::InheritLaneProfile)
250         Записывает в Points[PointIndex].LaneProfile значение FZoneShapePoint::InheritLaneProfile
251         Записывает в bUpdatePerPointLaneProfiles значение true
257 Если (bUpdatePerPointLaneProfiles)
259   Вызывает CompactPerPointLaneProfiles()
263 Цикл — for (int32 i = 0; i < NumPoints; i++)
265   Если (Points[i].Type == FZoneShapePointType::AutoBezier)
267     Вызывает UpdatePointRotationAndTangent(i)
271 Цикл — for (int32 i = 0; i < NumPoints; i++)
273   Если (Points[i].Type == FZoneShapePointType::Sharp)
275     Вызывает UpdatePointRotationAndTangent(i)
280 Вызывает UpdateMatingConnectedShapes()
281 Вызывает MarkRenderStateDirty()
```

<a id="sym-796620"></a>

## UZoneShapeComponent::UpdateMatingConnectedShapes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 284 · function

```
void UZoneShapeComponent::UpdateMatingConnectedShapes()
```

AST · строки 284–312

```
287 Объявляет — TSet<UZoneShapeComponent*> AffectedComponents;
288 Перебор — for (const FZoneShapeConnection& Conn : ConnectedShapes)
290   Вызывает AffectedComponents.Add(Conn.ShapeComponent.Get())
294 Вызывает UpdateShapeConnectors()
295 Вызывает UpdateConnectedShapes()
298 Перебор — for (const FZoneShapeConnection& Conn : ConnectedShapes)
300   Вызывает AffectedComponents.Add(Conn.ShapeComponent.Get())
304 Перебор — for (UZoneShapeComponent* AffectedComponent : AffectedComponents)
306   Если (AffectedComponent)
308     Вызывает AffectedComponent->UpdateConnectedShapes()
309     Вызывает AffectedComponent->MarkRenderStateDirty()
```

<a id="sym-796621"></a>

## UZoneShapeComponent::UpdateShapeConnectors

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 314 · function

```
void UZoneShapeComponent::UpdateShapeConnectors()
```

AST · строки 314–377

```
316 Объявляет — const int32 NumPoints = Points.Num();
318 Вызывает ShapeConnectors.Reset()
320 Если (ShapeType == FZoneShapeType::Spline)
323   Объявляет — FZoneLaneProfile SplineLaneProfile;
324   Вызывает GetSplineLaneProfile(SplineLaneProfile)
326   Если (NumPoints > 1)
328     Объявляет — FZoneShapeConnector& StartConnector = ShapeConnectors.AddDefaulted_GetRef();
329     Записывает в StartConnector.Position значение Points[0].Position
330     Записывает в StartConnector.Normal значение Points[0].Rotation.RotateVector(FVector::BackwardVector)
331     Записывает в StartConnector.Up значение Points[0].Rotation.RotateVector(FVector::UpVector)
332     Записывает в StartConnector.PointIndex значение 0
333     Записывает в StartConnector.ShapeType значение ShapeType
334     Записывает в StartConnector.LaneProfile значение SplineLaneProfile
335     Записывает в StartConnector.bReverseLaneProfile значение bReverseLaneProfile
337     Объявляет — FZoneShapeConnector& EndConnector = ShapeConnectors.AddDefaulted_GetRef();
338     Записывает в EndConnector.Position значение Points[NumPoints - 1].Position
339     Записывает в EndConnector.Normal значение Points[NumPoints - 1].Rotation.RotateVector(FVector::ForwardVector)
340     Записывает в EndConnector.Up значение Points[NumPoints - 1].Rotation.RotateVector(FVector::UpVector)
341     Записывает в EndConnector.PointIndex значение NumPoints - 1
342     Записывает в EndConnector.ShapeType значение ShapeType
343     Записывает в EndConnector.LaneProfile значение SplineLaneProfile
344     Записывает в EndConnector.bReverseLaneProfile значение !bReverseLaneProfile
347 Иначе
347   Если (ShapeType == FZoneShapeType::Polygon)
350     Объявляет — TArray<FZoneLaneProfile> PolyLaneProfiles;
351     Вызывает GetPolygonLaneProfiles(PolyLaneProfiles)
353     Цикл — for (int32 i = 0; i < NumPoints; i++)
355       Объявляет — const FZoneShapePoint& Point = Points[i];
356       Если (Point.Type == FZoneShapePointType::LaneProfile)
358         Объявляет — FZoneShapeConnector& Connector = ShapeConnectors.AddDefaulted_GetRef();
359         Записывает в Connector.Position значение Point.Position
360         Записывает в Connector.Normal значение Point.Rotation.RotateVector(FVector::BackwardVector)
361         Записывает в Connector.Up значение Point.Rotation.RotateVector(FVector::UpVector)
362         Записывает в Connector.PointIndex значение i
363         Записывает в Connector.ShapeType значение ShapeType
364         Записывает в Connector.LaneProfile значение PolyLaneProfiles[i]
365         Записывает в Connector.bReverseLaneProfile значение Point.bReverseLaneProfile
366         Если (Point.LaneProfile == FZoneShapePoint::InheritLaneProfile)
368           Записывает в Connector.bReverseLaneProfile значение bReverseLaneProfile ? !Connector.bReverseLaneProfile : Connector.bReverseLaneProfile
373   Иначе
375     Вызывает ensureMsgf(false, TEXT("Missing connector update for shape type %d"), (int32)(ShapeType))
```

<a id="sym-796622"></a>

## UZoneShapeComponent::UpdateConnectedShapes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 379 · function

```
void UZoneShapeComponent::UpdateConnectedShapes()
```

AST · строки 379–390

```
382 Вызывает ConnectedShapes.Reset()
384 Ветка препроцессора — #if WITH_EDITOR
385   Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
387     Вызывает ZoneGraph->GetBuilder().FindShapeConnections(*this, ConnectedShapes)
```

<a id="sym-796623"></a>

## UZoneShapeComponent::UpdatePointRotationAndTangent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 392 · function

```
void UZoneShapeComponent::UpdatePointRotationAndTangent(int32 PointIndex)
```

AST · строки 392–474

```
394 Объявляет — const int NumPoints = Points.Num();
395 Если (PointIndex < 0 || PointIndex >= NumPoints )
397   Завершает вызов без значения
400 Если (NumPoints < 2)
402   Объявляет — FZoneShapePoint& Point = Points[PointIndex];
403   Записывает в Point.Rotation значение FRotator::ZeroRotator
404   Записывает в Point.TangentLength значение 0.0f
405   Завершает вызов без значения
408 Объявляет — int32 PrevPointIndex = 0, NextPointIndex = 0;
409 Если (IsShapeClosed())
411   Записывает в PrevPointIndex значение (PointIndex + NumPoints - 1) % NumPoints
412   Записывает в NextPointIndex значение (PointIndex + 1) % NumPoints
414 Иначе
416   Записывает в PrevPointIndex значение PointIndex - 1
417   Записывает в NextPointIndex значение PointIndex + 1
420 Объявляет — FZoneShapePoint& Point = Points[PointIndex];
421 Объявляет — const bool bAllowAutoBezier = Point.Type == FZoneShapePointType::Sharp;
423 Объявляет — FVector PrevPosition = Point.Position;
424 Если (PrevPointIndex >= 0)
426   Объявляет — const FZoneShapePoint& PrevPoint = Points[PrevPointIndex];
427   Если (PrevPoint.Type == FZoneShapePointType::Bezier || (bAllowAutoBezier && PrevPoint.Type == FZoneShapePointType::AutoBezier))
429     Записывает в PrevPosition значение PrevPoint.GetOutControlPoint()
431   Иначе
431     Если (PrevPoint.Type == FZoneShapePointType::LaneProfile)
433       Записывает в PrevPosition значение PrevPoint.GetLaneProfileRight()
435     Иначе
437       Записывает в PrevPosition значение PrevPoint.Position
441 Объявляет — FVector NextPosition = Point.Position;
442 Если (NextPointIndex < NumPoints)
444   Объявляет — const FZoneShapePoint& NextPoint = Points[NextPointIndex];
445   Если (NextPoint.Type == FZoneShapePointType::Bezier || (bAllowAutoBezier && NextPoint.Type == FZoneShapePointType::AutoBezier))
447     Записывает в NextPosition значение NextPoint.GetInControlPoint()
449   Иначе
449     Если (NextPoint.Type == FZoneShapePointType::LaneProfile)
451       Записывает в NextPosition значение NextPoint.GetLaneProfileLeft()
453     Иначе
455       Записывает в NextPosition значение NextPoint.Position
459 Объявляет — const FVector Tangent = (NextPosition - PrevPosition) * 0.5f / 3.0f;
462 Объявляет — const FRotator NewRotation = Tangent.Rotation();
463 Записывает в Point.Rotation.Pitch значение NewRotation.Pitch
464 Записывает в Point.Rotation.Yaw значение NewRotation.Yaw
466 Если (Point.Type == FZoneShapePointType::AutoBezier || Point.Type == FZoneShapePointType::Bezier)
468   Записывает в Point.TangentLength значение Tangent.Size()
470 Иначе
472   Записывает в Point.TangentLength значение 0.0f
```

<a id="sym-796624"></a>

## UZoneShapeComponent::IsShapeClosed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 476 · function

```
bool UZoneShapeComponent::IsShapeClosed() const
```

AST · строки 476–485

```
478 Если (ShapeType == FZoneShapeType::Spline)
480   Возвращает false
484 Возвращает true
```

<a id="sym-796625"></a>

## UZoneShapeComponent::AddUniquePerPointLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 487 · function

```
int32 UZoneShapeComponent::AddUniquePerPointLaneProfile(const FZoneLaneProfileRef & NewLaneProfileRef)
```

AST · строки 487–503

```
489 Объявляет — int32 TemplateIndex = PerPointLaneProfiles.IndexOfByPredicate([NewLaneProfileRef](const FZoneLaneProfileRef& LaneProfileRef) -> bool { return NewLaneProfileRef.ID == LaneProfileRef.ID; });
490 Если (TemplateIndex == INDEX_NONE)
492   Если (ensure(PerPointLaneProfiles.Num() < (int32)FZoneShapePoint::InheritLaneProfile))
494     Записывает в TemplateIndex значение PerPointLaneProfiles.Add(NewLaneProfileRef)
496   Иначе
498     Возвращает INDEX_NONE
502 Возвращает TemplateIndex
```

<a id="sym-796626"></a>

## UZoneShapeComponent::AddUniquePerPointLaneProfile::__anona4e7313e0102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 489 · function

```
bool UZoneShapeComponent::AddUniquePerPointLaneProfile::__anona4e7313e0102(const FZoneLaneProfileRef& LaneProfileRef)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [NewLaneProfileRef]
489 Возвращает NewLaneProfileRef.ID == LaneProfileRef.ID
```

<a id="sym-796627"></a>

## UZoneShapeComponent::CompactPerPointLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 505 · function

```
void UZoneShapeComponent::CompactPerPointLaneProfiles()
```

AST · строки 505–560

```
507 Если (ensure(ShapeType == FZoneShapeType::Polygon))
510   Объявляет — TArray<uint8> UsedTemplates;
511   Перебор — for (FZoneShapePoint& Point : Points)
513     Если (Point.Type == FZoneShapePointType::LaneProfile)
515       Если (Point.LaneProfile != FZoneShapePoint::InheritLaneProfile)
517         Вызывает UsedTemplates.AddUnique(Point.LaneProfile)
522   Если (UsedTemplates.Num() != PerPointLaneProfiles.Num())
524     Если (UsedTemplates.Num() == 0)
527       Вызывает PerPointLaneProfiles.Reset()
529     Иначе
532       Объявляет — TArray<FZoneLaneProfileRef> OldPerPointLaneProfiles = PerPointLaneProfiles;
533       Вызывает PerPointLaneProfiles.Reset()
535       Объявляет — TArray<uint8> Remap;
536       Вызывает Remap.SetNumZeroed(OldPerPointLaneProfiles.Num())
539       Цикл — for (int32 i = 0; i < UsedTemplates.Num(); i++)
541         Записывает в Remap[UsedTemplates[i]] значение (uint8)i
542         Вызывает PerPointLaneProfiles.Add(OldPerPointLaneProfiles[UsedTemplates[i]])
546       Перебор — for (FZoneShapePoint& Point : Points)
548         Если (Point.Type == FZoneShapePointType::LaneProfile)
550           Если (Point.LaneProfile != FZoneShapePoint::InheritLaneProfile)
552             Записывает в Point.LaneProfile значение Remap[Point.LaneProfile]
```

<a id="sym-796628"></a>

## UZoneShapeComponent::ClearPerPointLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 562 · function

```
void UZoneShapeComponent::ClearPerPointLaneProfiles()
```

AST · строки 562–574

```
564 Вызывает PerPointLaneProfiles.Reset()
567 Перебор — for (FZoneShapePoint& Point : Points)
569   Если (Point.Type == FZoneShapePointType::LaneProfile)
571     Записывает в Point.LaneProfile значение FZoneShapePoint::InheritLaneProfile
```

<a id="sym-796629"></a>

## UZoneShapeComponent::GetShapeConnectorByPointIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 576 · function

```
const FZoneShapeConnector * UZoneShapeComponent::GetShapeConnectorByPointIndex(int32 PointIndex) const
```

AST · строки 576–586

```
578 Перебор — for (const FZoneShapeConnector& ShapeConnector : ShapeConnectors)
580   Если (ShapeConnector.PointIndex == PointIndex)
582     Возвращает &ShapeConnector
585 Возвращает nullptr
```

<a id="sym-796630"></a>

## UZoneShapeComponent::GetShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 589 · function

```
uint32 UZoneShapeComponent::GetShapeHash() const
```

AST · строки 589–598

```
591 Объявляет — FZoneGraphObjectCRC32 Archive;
592 Объявляет — const uint32 ShapeHash = Archive.Crc32(const_cast<UObject*>((const UObject*)this), 0);
594 Объявляет — const FTransform Transform = GetComponentTransform();
595 Объявляет — const uint32 TransformHash = GetTypeHash(Transform);
597 Возвращает HashCombine(ShapeHash, TransformHash)
```

<a id="sym-796631"></a>

## UZoneShapeComponent::GetSplineLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 601 · function

```
void UZoneShapeComponent::GetSplineLaneProfile(FZoneLaneProfile & OutLaneProfile) const
```

AST · строки 601–616

```
603 Если (ensure(ShapeType == FZoneShapeType::Spline))
605   Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
607     Если (const FZoneLaneProfile* CurrentLaneProfile = ZoneGraphSettings->GetLaneProfileByRef(LaneProfile))
609       Записывает в OutLaneProfile значение *CurrentLaneProfile
610       Завершает вызов без значения
615 Записывает в OutLaneProfile значение FZoneLaneProfile()
```

<a id="sym-796632"></a>

## UZoneShapeComponent::GetPolygonLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 618 · function

```
void UZoneShapeComponent::GetPolygonLaneProfiles(TArray<FZoneLaneProfile> & OutLaneProfiles) const
```

AST · строки 618–659

```
620 Если (ensure(ShapeType == FZoneShapeType::Polygon))
622   Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
624     Перебор — for (const FZoneShapePoint& Point : Points)
626       Объявляет — FZoneLaneProfileRef TemplateRef;
628       Если (Point.Type == FZoneShapePointType::LaneProfile)
630         Если (Point.LaneProfile == FZoneShapePoint::InheritLaneProfile)
632           Записывает в TemplateRef значение LaneProfile
634         Иначе
636           Если (ensure(Point.LaneProfile < PerPointLaneProfiles.Num()))
638             Записывает в TemplateRef значение PerPointLaneProfiles[Point.LaneProfile]
642       Иначе
644         Записывает в TemplateRef значение LaneProfile
647       Если (const FZoneLaneProfile* CurrentLaneProfile = ZoneGraphSettings->GetLaneProfileByRef(TemplateRef))
649         Вызывает OutLaneProfiles.Add(*CurrentLaneProfile)
651       Иначе
653         Вызывает OutLaneProfiles.AddDefaulted()
```

<a id="sym-796633"></a>

## UZoneShapeComponent::PostEditImport

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 662 · function

```
void UZoneShapeComponent::PostEditImport()
```

AST · строки 662–674

```
664 Вызывает Super::PostEditImport()
666 Вызывает UpdateShape()
668 Вызывает ShapeDataChangedEvent.Broadcast()
670 Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
672   Вызывает ZoneGraph->GetBuilder().OnZoneShapeComponentChanged(*this)
```

<a id="sym-796634"></a>

## UZoneShapeComponent::PostEditUndo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 676 · function

```
void UZoneShapeComponent::PostEditUndo()
```

AST · строки 676–686

```
678 Вызывает Super::PostEditUndo()
680 Вызывает ShapeDataChangedEvent.Broadcast()
682 Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
684   Вызывает ZoneGraph->GetBuilder().OnZoneShapeComponentChanged(*this)
```

<a id="sym-796635"></a>

## UZoneShapeComponent::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 688 · function

```
void UZoneShapeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 688–720

```
690 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
692 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.Property)
694   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UZoneShapeComponent, ShapeType))
696     Если (ShapeType == FZoneShapeType::Spline)
699       Перебор — for (FZoneShapePoint& Point : Points)
701         Если (Point.Type == FZoneShapePointType::LaneProfile)
703           Записывает в Point.Type значение FZoneShapePointType::Sharp
704           Записывает в Point.LaneProfile значение FZoneShapePoint::InheritLaneProfile
707       Вызывает PerPointLaneProfiles.Reset()
712 Вызывает UpdateShape()
714 Вызывает ShapeDataChangedEvent.Broadcast()
716 Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
718   Вызывает ZoneGraph->GetBuilder().OnZoneShapeComponentChanged(*this)
```

<a id="sym-796636"></a>

## UZoneShapeComponent::OnLaneProfileChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 722 · function

```
void UZoneShapeComponent::OnLaneProfileChanged(const FZoneLaneProfileRef & ChangedLaneProfileRef)
```

AST · строки 722–761

```
724 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
725 Если (!ZoneGraphSettings)
727   Завершает вызов без значения
731 Объявляет — bool bNeedsUpdate = false;
733 Если (LaneProfile == ChangedLaneProfileRef)
735   Записывает в bNeedsUpdate значение true
738 Если (!bNeedsUpdate)
740   Перебор — for (const FZoneLaneProfileRef& PointLaneProfile : PerPointLaneProfiles)
742     Если (PointLaneProfile == ChangedLaneProfileRef)
744       Записывает в bNeedsUpdate значение true
745       Выходит из ближайшего цикла или switch — break;
750 Если (bNeedsUpdate)
752   Вызывает Modify()
754   Вызывает UpdateShape()
756   Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
758     Вызывает ZoneGraph->GetBuilder().OnZoneShapeComponentChanged(*this)
```

<a id="sym-796637"></a>

## UZoneShapeComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 767 · function

```
FPrimitiveSceneProxy * UZoneShapeComponent::CreateSceneProxy()
```

AST · строки 767–881

```
769 Операция — class FZoneShapeSceneProxy final : public FPrimitiveSceneProxy { public: virtual SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FZoneShapeSceneProxy(const UZoneShapeComponent& InComponent) : FPrimitiveSceneProxy(&InComponent) { ViewFlagIndex = uint32(FEngineShowFlags::FindIndexByName(TEXT("ZoneGraph"))); #if WITH_EDITOR if (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(InComponent.GetWorld())) { ZoneGraph->GetBuilder().BuildSingleShape(InComponent, FMatrix::Identity, ZoneStorage); ZoneStorage.DataHandle = FZoneGraphDataHandle(0xffff, 0xffff); // Give a valid handle so that the drawing happens correctly. } #endif Connectors = InComponent.GetShapeConnectors(); Connections = InComponent.GetConnectedShapes(); } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER(STAT_ZoneShapeSceneProxy_GetDynamicMeshElements); if (IsSelected()) { return; } static constexpr float DepthBias = 0.0001f; // Little bias helps to make the lines visible when directly on top of geometry. static constexpr float LaneLineThickness = 2.0f; static constexpr float BoundaryLineThickness = 0.0f; float ShapeMaxDrawDistance = MAX_flt; if (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>()) { ShapeMaxDrawDistance = ZoneGraphSettings->GetShapeMaxDrawDistance(); } const float CombinedMaxDrawDistance = FMath::Min(ShapeMaxDrawDistance, GetMaxDrawDistance()); const float MinDrawDistanceSqr = FMath::Square(GetMinDrawDistance()); const float MaxDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance); const float FadeDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance * 0.9f); const float DetailDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance * 0.5f); const FMatrix& LocalToWorld = GetLocalToWorld(); const FVector ZoneCenter = GetBounds().Origin; for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); // Taking into account the min and maximum drawing distance const float DistanceSqr = FVector::DistSquared(ZoneCenter, View->ViewMatrices.GetViewOrigin()); if (DistanceSqr < MinDrawDistanceSqr || DistanceSqr > MaxDrawDistanceSqr) { continue; } // Only draw details close to camera const bool bDrawDetails = DistanceSqr < DetailDrawDistanceSqr; // Fade visualization before culling. const float Alpha = 1.0f - FMath::Clamp((DistanceSqr - FadeDrawDistanceSqr) / (MaxDrawDistanceSqr - FadeDrawDistanceSqr), 0.0f, 1.0f); // We have only one zone in the storage, created in constructor. constexpr int32 ZoneIndex = 0; // Draw boundary UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(ZoneStorage, ZoneIndex, PDI, LocalToWorld, BoundaryLineThickness, DepthBias, Alpha); // Draw Lanes UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(ZoneStorage, ZoneIndex, PDI, LocalToWorld, LaneLineThickness, DepthBias, Alpha, bDrawDetails); if (bDrawDetails) { // Draw connectors UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors(Connectors, Connections, PDI, LocalToWorld, DepthBias); } } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; Result.bDrawRelevance = !IsSelected() && IsShown(View) && View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex); Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); Result.bSeparateTranslucency = Result.bNormalTranslucency = true; return Result; } virtual uint32 GetMemoryFootprint(void) const override { return sizeof * this + GetAllocatedSize(); } uint32 GetAllocatedSize(void) const { return (uint32)FPrimitiveSceneProxy::GetAllocatedSize(); } private: TArray<FZoneShapeConnector> Connectors; TArray<FZoneShapeConnection> Connections; FZoneGraphStorage ZoneStorage; uint32 ViewFlagIndex = 0; }
880 Возвращает new FZoneShapeSceneProxy(*this)
```

<a id="sym-796638"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 772 · function

```
SIZE_T UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetTypeHash() const
```

AST · строки 772–776

```
774 Объявляет — static size_t UniquePointer;
775 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-796639"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::FZoneShapeSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 778 · function

```
UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::FZoneShapeSceneProxy(const UZoneShapeComponent & InComponent)
```

AST · строки 778–792

```
779 Инициализирует — : FPrimitiveSceneProxy(&InComponent)
781 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(TEXT("ZoneGraph")))
783 Ветка препроцессора — #if WITH_EDITOR
784   Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(InComponent.GetWorld()))
786     Вызывает ZoneGraph->GetBuilder().BuildSingleShape(InComponent, FMatrix::Identity, ZoneStorage)
787     Записывает в ZoneStorage.DataHandle значение FZoneGraphDataHandle(0xffff, 0xffff)
790 Записывает в Connectors значение InComponent.GetShapeConnectors()
791 Записывает в Connections значение InComponent.GetConnectedShapes()
```

<a id="sym-796640"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetDynamicMeshElements

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 794 · function

```
void UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 794–857

```
796 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ZoneShapeSceneProxy_GetDynamicMeshElements)
798 Если (IsSelected())
800   Завершает вызов без значения
803 Объявляет — static constexpr float DepthBias = 0.0001f;
804 Объявляет — static constexpr float LaneLineThickness = 2.0f;
805 Объявляет — static constexpr float BoundaryLineThickness = 0.0f;
807 Объявляет — float ShapeMaxDrawDistance = MAX_flt;
808 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
810   Записывает в ShapeMaxDrawDistance значение ZoneGraphSettings->GetShapeMaxDrawDistance()
813 Объявляет — const float CombinedMaxDrawDistance = FMath::Min(ShapeMaxDrawDistance, GetMaxDrawDistance());
814 Объявляет — const float MinDrawDistanceSqr = FMath::Square(GetMinDrawDistance());
815 Объявляет — const float MaxDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance);
816 Объявляет — const float FadeDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance * 0.9f);
817 Объявляет — const float DetailDrawDistanceSqr = FMath::Square(CombinedMaxDrawDistance * 0.5f);
819 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
820 Объявляет — const FVector ZoneCenter = GetBounds().Origin;
822 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
824   Если (VisibilityMap & (1 << ViewIndex))
826     Объявляет — const FSceneView* View = Views[ViewIndex];
827     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
830     Объявляет — const float DistanceSqr = FVector::DistSquared(ZoneCenter, View->ViewMatrices.GetViewOrigin());
831     Если (DistanceSqr < MinDrawDistanceSqr || DistanceSqr > MaxDrawDistanceSqr)
833       Переходит к следующей итерации — continue;
837     Объявляет — const bool bDrawDetails = DistanceSqr < DetailDrawDistanceSqr;
839     Объявляет — const float Alpha = 1.0f - FMath::Clamp((DistanceSqr - FadeDrawDistanceSqr) / (MaxDrawDistanceSqr - FadeDrawDistanceSqr), 0.0f, 1.0f);
841     Объявляет — constexpr int32 ZoneIndex = 0;
844     Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(ZoneStorage, ZoneIndex, PDI, LocalToWorld, BoundaryLineThickness, DepthBias, Alpha)
847     Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(ZoneStorage, ZoneIndex, PDI, LocalToWorld, LaneLineThickness, DepthBias, Alpha, bDrawDetails)
849     Если (bDrawDetails)
852       Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors(Connectors, Connections, PDI, LocalToWorld, DepthBias)
```

<a id="sym-796641"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 859 · function

```
FPrimitiveViewRelevance UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 859–868

```
861 Объявляет — FPrimitiveViewRelevance Result;
862 Записывает в Result.bDrawRelevance значение !IsSelected() && IsShown(View) && View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex)
863 Записывает в Result.bDynamicRelevance значение true
864 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
865 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
866 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
867 Возвращает Result
```

<a id="sym-796642"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetMemoryFootprint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 870 · function

```
uint32 UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 870–870

```
870 Возвращает sizeof * this + GetAllocatedSize()
```

<a id="sym-796643"></a>

## UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetAllocatedSize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeComponent.cpp, строка 871 · function

```
uint32 UZoneShapeComponent::CreateSceneProxy::FZoneShapeSceneProxy::GetAllocatedSize(void) const
```

AST · строки 871–871

```
871 Возвращает (uint32)FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-796644"></a>

## UE::ZoneShape::Utilities::WrapAngle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 28 · function

```
float UE::ZoneShape::Utilities::WrapAngle(const float Angle)
```

AST · строки 28–43

```
30 Объявляет — float WrappedAngle = FMath::Fmod(Angle, PI*2.0f);
32 Если (WrappedAngle > PI)
34   Обновляет WrappedAngle операцией -= с PI*2.0f
37 Если (WrappedAngle < -PI)
39   Обновляет WrappedAngle операцией += с PI*2.0f
42 Возвращает WrappedAngle
```

<a id="sym-796645"></a>

## UE::ZoneShape::Utilities::TurnAngle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 48 · function

```
float UE::ZoneShape::Utilities::TurnAngle(const float AngleStart,const float AngleEnd,const bool bCCW,const float DeltaAngleDeadZone=FMath::DegreesToRadians (0.1f))
```

AST · строки 48–68

```
50 Объявляет — float DeltaAngle = WrapAngle(AngleEnd - AngleStart);
52 Если (FMath::Abs(DeltaAngle) < DeltaAngleDeadZone)
54   Записывает в DeltaAngle значение 0.0f
57 Если (bCCW && DeltaAngle > 0.0f)
59   Обновляет DeltaAngle операцией -= с PI*2
62 Если (!bCCW && DeltaAngle < 0.0f)
64   Обновляет DeltaAngle операцией += с PI*2
67 Возвращает DeltaAngle
```

<a id="sym-796646"></a>

## UE::ZoneShape::Utilities::Rotate90CCW

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 71 · function

```
FVector2D UE::ZoneShape::Utilities::Rotate90CCW(const FVector2D Vec)
```

Возвращает результат FVector2D с аргументами Vec.Y, -Vec.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FVector2D(Vec.Y, -Vec.X)
```

<a id="sym-796647"></a>

## UE::ZoneShape::Utilities::IntersectRayRay2D

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 78 · function

```
bool UE::ZoneShape::Utilities::IntersectRayRay2D(const FVector2D PosA,const FVector2D DirA,const FVector2D PosB,const FVector2D DirB,float & OutDistanceA,float & OutDistanceB)
```

AST · строки 78–105

```
80 Объявляет — const FVector2D RelPos = PosA - PosB;
81 Объявляет — const float Denom = FVector2D::CrossProduct(DirA, DirB);
82 Объявляет — const float NumerA = FVector2D::CrossProduct(DirB, RelPos);
83 Объявляет — const float NumerB = FVector2D::CrossProduct(DirA, RelPos);
86 Если (FMath::IsNearlyZero(NumerA, KINDA_SMALL_NUMBER) && FMath::IsNearlyZero(NumerB, KINDA_SMALL_NUMBER) && FMath::IsNearlyZero(Denom, KINDA_SMALL_NUMBER))
88   Записывает в OutDistanceA значение 0.0f
89   Записывает в OutDistanceB значение 0.0f
90   Возвращает true
94 Если (FMath::IsNearlyZero(Denom))
96   Записывает в OutDistanceA значение 0.0f
97   Записывает в OutDistanceB значение 0.0f
98   Возвращает false
101 Записывает в OutDistanceA значение NumerA / Denom
102 Записывает в OutDistanceB значение NumerB / Denom
104 Возвращает true
```

<a id="sym-796648"></a>

## UE::ZoneShape::Utilities::FArc::ArcLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 111 · function

```
float UE::ZoneShape::Utilities::FArc::ArcLength() const
```

AST · строки 111–115

```
113 Объявляет — const float ArcFraction = FMath::Abs(DeltaAngle / (PI * 2.f));
114 Возвращает 2.0f * PI * Radius * ArcFraction
```

<a id="sym-796649"></a>

## UE::ZoneShape::Utilities::FArc::Eval

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 118 · function

```
FVector2D UE::ZoneShape::Utilities::FArc::Eval(const float T) const
```

AST · строки 118–123

```
120 Объявляет — const float Angle = StartAngle + DeltaAngle * T;
121 Объявляет — const FVector2D Dir(FMath::Cos(Angle), FMath::Sin(Angle));
122 Возвращает Center + Dir * Radius
```

<a id="sym-796650"></a>

## UE::ZoneShape::Utilities::FArc::EvalDir

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 126 · function

```
FVector2D UE::ZoneShape::Utilities::FArc::EvalDir(const float T) const
```

AST · строки 126–131

```
128 Объявляет — const float Angle = StartAngle + DeltaAngle * T;
129 Объявляет — const float DirAngle = DeltaAngle < 0.0f ? (Angle - PI/2.0f) : (Angle + PI/2.0f);
130 Возвращает FVector2D(FMath::Cos(DirAngle), FMath::Sin(DirAngle))
```

<a id="sym-796651"></a>

## UE::ZoneShape::Utilities::FDubinsPath::PathLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 144 · function

```
float UE::ZoneShape::Utilities::FDubinsPath::PathLength() const
```

AST · строки 144–156

```
146 Объявляет — const FVector2D StartArcStart = StartArc.Eval(0.0f);
147 Объявляет — const FVector2D StartArcEnd = StartArc.Eval(1.0f);
148 Объявляет — const FVector2D EndArcStart = EndArc.Eval(0.0f);
149 Объявляет — const FVector2D EndArcEnd = EndArc.Eval(1.0f);
151 Возвращает FVector2D::Distance(StartPos, StartArcStart) + StartArc.ArcLength() + FVector2D::Distance(StartArcEnd, EndArcStart) + EndArc.ArcLength() + FVector2D::Distance(EndArcEnd, EndPos)
```

<a id="sym-796652"></a>

## UE::ZoneShape::Utilities::CalculateArcDivs

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 167 · function

```
int32 UE::ZoneShape::Utilities::CalculateArcDivs(float const Radius,const float DeltaAngle,const float Tolerance)
```

AST · строки 167–177

```
169 Объявляет — static const int32 MinPoints = 2;
170 Если (Radius < KINDA_SMALL_NUMBER)
172   Возвращает MinPoints
174 Объявляет — const float Dist = FMath::Acos(1.0f - Tolerance / Radius);
175 Объявляет — const float ArcFraction = FMath::Abs(DeltaAngle / (PI * 2.f));
176 Возвращает FMath::Max(MinPoints, FMath::CeilToInt((PI * 2.f / Dist) * ArcFraction))
```

<a id="sym-796653"></a>

## UE::ZoneShape::Utilities::CalculatePathCircleSegCircle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 180 · function

```
void UE::ZoneShape::Utilities::CalculatePathCircleSegCircle(const FVector2D StartPos,const FVector2D StartDir,float StartRadius,const bool bStartTurnCCW,const FVector2D EndPos,const FVector2D EndDir,float EndRadius,const bool bEndTurnCCW,FDubinsPath & OutPath)
```

AST · строки 180–325

```
188 Объявляет — static const float TurnDeadZoneAngle = FMath::DegreesToRadians(2.0f);
190 Объявляет — const FVector2D StartNorm = bStartTurnCCW ? Rotate90CCW(StartDir) : -Rotate90CCW(StartDir);
191 Объявляет — const FVector2D EndNorm = bEndTurnCCW ? Rotate90CCW(EndDir) : -Rotate90CCW(EndDir);
192 Объявляет — const float StartAngle = FMath::Atan2(-StartNorm.Y, -StartNorm.X);
193 Объявляет — const float EndAngle = FMath::Atan2(-EndNorm.Y, -EndNorm.X);
194 Объявляет — const float MinRadius = FMath::Min(StartRadius, EndRadius);
195 Объявляет — const float MaxRadius = FMath::Max(StartRadius, EndRadius);
199 Объявляет — bool bIsConstrained = false;
200 Если (bStartTurnCCW == bEndTurnCCW)
203   Объявляет — const FVector2D InitialStartCenter = StartPos + StartNorm * StartRadius;
204   Объявляет — const FVector2D InitialEndCenter = EndPos + EndNorm * EndRadius;
205   Объявляет — const float InitialCentersDist = FVector2D::Distance(InitialStartCenter, InitialEndCenter);
207   Если (InitialCentersDist <= (MaxRadius - MinRadius))
209     Объявляет — float Scale = 0.5f;
210     Объявляет — float Fraction = 0.25f;
211     Цикл — for (int32 Iter = 0; Iter < 8; Iter++)
213       Объявляет — const FVector2D StartCenter = StartPos + StartNorm * StartRadius * Scale;
214       Объявляет — const FVector2D EndCenter = EndPos + EndNorm * EndRadius * Scale;
215       Объявляет — const float MinRadiusScaled = MinRadius * Scale;
216       Объявляет — const float MaxRadiusScaled = MaxRadius * Scale;
217       Объявляет — const float CentersDist = FVector2D::Distance(StartCenter, EndCenter);
218       Если (CentersDist <= (MaxRadiusScaled - MinRadiusScaled))
220         Обновляет Scale операцией -= с Fraction
222       Иначе
224         Обновляет Scale операцией += с Fraction
226       Обновляет Fraction операцией *= с 0.5f
228     Обновляет StartRadius операцией *= с Scale
229     Обновляет EndRadius операцией *= с Scale
230     Записывает в bIsConstrained значение true
233 Иначе
236   Объявляет — const FVector2D InitialStartCenter = StartPos + StartNorm * StartRadius;
237   Объявляет — const FVector2D InitialEndCenter = EndPos + EndNorm * EndRadius;
238   Объявляет — const float InitialCentersDist = FVector2D::Distance(InitialStartCenter, InitialEndCenter);
240   Если (InitialCentersDist <= (MaxRadius + MinRadius))
242     Объявляет — float Scale = 0.5f;
243     Объявляет — float Fraction = 0.25f;
244     Цикл — for (int32 Iter = 0; Iter < 8; Iter++)
246       Объявляет — const FVector2D StartCenter = StartPos + StartNorm * StartRadius * Scale;
247       Объявляет — const FVector2D EndCenter = EndPos + EndNorm * EndRadius * Scale;
248       Объявляет — const float MinRadiusScaled = MinRadius * Scale;
249       Объявляет — const float MaxRadiusScaled = MaxRadius * Scale;
250       Объявляет — const float CentersDist = FVector2D::Distance(StartCenter, EndCenter);
251       Если (CentersDist <= (MaxRadiusScaled + MinRadiusScaled))
253         Обновляет Scale операцией -= с Fraction
255       Иначе
257         Обновляет Scale операцией += с Fraction
259       Обновляет Fraction операцией *= с 0.5f
261     Обновляет StartRadius операцией *= с Scale
262     Обновляет EndRadius операцией *= с Scale
263     Записывает в bIsConstrained значение true
267 Объявляет — const FVector2D StartCenter = StartPos + StartNorm * StartRadius;
268 Объявляет — const FVector2D EndCenter = EndPos + EndNorm * EndRadius;
269 Объявляет — const FVector2D CentersDir = (EndCenter - StartCenter).GetSafeNormal();
270 Объявляет — const float CentersDist = FVector2D::Distance(StartCenter, EndCenter);
271 Объявляет — const float CentersAngle = FMath::Atan2(CentersDir.Y, CentersDir.X);
273 Записывает в OutPath.StartPos значение StartPos
274 Записывает в OutPath.StartDir значение StartDir
275 Записывает в OutPath.StartArc.Center значение StartCenter
276 Записывает в OutPath.StartArc.Radius значение StartRadius
277 Записывает в OutPath.EndArc.Center значение EndCenter
278 Записывает в OutPath.EndArc.Radius значение EndRadius
279 Записывает в OutPath.EndPos значение EndPos
280 Записывает в OutPath.EndDir значение EndDir
282 Если (bStartTurnCCW == bEndTurnCCW)
285   Объявляет — float TangentAngle = 0.0f;
286   Объявляет — const float DeltaRadius = StartRadius - EndRadius;
287   Если (FMath::IsNearlyEqual(CentersDist, FMath::Abs(DeltaRadius), 0.1f) || bIsConstrained)
290     Записывает в TangentAngle значение DeltaRadius < 0 ? CentersAngle : WrapAngle(CentersAngle + PI * 2.0f)
292   Иначе
294     Объявляет — const float Base = FMath::Sqrt(FMath::Max(0.0f, FMath::Square(CentersDist) - FMath::Square(DeltaRadius)));
295     Объявляет — const float TangentDeltaAngle = FMath::Atan2(Base, DeltaRadius);
296     Записывает в TangentAngle значение bStartTurnCCW ? (CentersAngle + TangentDeltaAngle) : (CentersAngle - TangentDeltaAngle)
298   Записывает в OutPath.StartArc.StartAngle значение StartAngle
299   Записывает в OutPath.StartArc.DeltaAngle значение TurnAngle(StartAngle, TangentAngle, bStartTurnCCW, TurnDeadZoneAngle)
300   Записывает в OutPath.EndArc.StartAngle значение TangentAngle
301   Записывает в OutPath.EndArc.DeltaAngle значение TurnAngle(TangentAngle, EndAngle, bEndTurnCCW, TurnDeadZoneAngle)
303 Иначе
306   Объявляет — float TangentAngle = 0.0f;
307   Объявляет — const float DeltaRadius = StartRadius + EndRadius;
308   Если (FMath::IsNearlyEqual(CentersDist, DeltaRadius, 0.1f) || bIsConstrained)
311     Записывает в TangentAngle значение CentersAngle
313   Иначе
315     Объявляет — const float Base = FMath::Sqrt(FMath::Max(0.0f, FMath::Square(CentersDist) - FMath::Square(DeltaRadius)));
316     Объявляет — const float TangentDeltaAngle = FMath::Atan2(Base, DeltaRadius);
317     Записывает в TangentAngle значение bStartTurnCCW ? (CentersAngle + TangentDeltaAngle) : (CentersAngle - TangentDeltaAngle)
320   Записывает в OutPath.StartArc.StartAngle значение StartAngle
321   Записывает в OutPath.StartArc.DeltaAngle значение TurnAngle(StartAngle, TangentAngle, bStartTurnCCW, TurnDeadZoneAngle)
322   Записывает в OutPath.EndArc.StartAngle значение WrapAngle(TangentAngle + PI)
323   Записывает в OutPath.EndArc.DeltaAngle значение TurnAngle(OutPath.EndArc.StartAngle, EndAngle, bEndTurnCCW, TurnDeadZoneAngle)
```

<a id="sym-796654"></a>

## UE::ZoneShape::Utilities::CalculateDubinsPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 328 · function

```
void UE::ZoneShape::Utilities::CalculateDubinsPath(const FVector2D StartPos,const FVector2D StartDir,const float StartRadius,const FVector2D EndPos,const FVector2D EndDir,const float EndRadius,FDubinsPath & OutPath)
```

AST · строки 328–353

```
332 Объявляет — FDubinsPath Path;
333 Объявляет — float ShortestPathLength = MAX_flt;
336 Цикл — for (int32 StartIdx = 0; StartIdx < 2; StartIdx++)
338   Цикл — for (int32 EndIdx = 0; EndIdx < 2; EndIdx++)
340     Объявляет — const bool bStartTurnCCW = StartIdx == 0;
341     Объявляет — const bool bEndTurnCCW = EndIdx == 0;
342     Объявляет — FDubinsPath TempPath;
343     Вызывает CalculatePathCircleSegCircle(StartPos, StartDir, StartRadius, bStartTurnCCW, EndPos, EndDir, EndRadius, bEndTurnCCW, TempPath)
345     Объявляет — const float TempPathLength = TempPath.PathLength();
346     Если (TempPathLength < ShortestPathLength)
348       Записывает в ShortestPathLength значение TempPathLength
349       Записывает в OutPath значение TempPath
```

<a id="sym-796655"></a>

## UE::ZoneShape::Utilities::CalculateIntersectingPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 355 · function

```
bool UE::ZoneShape::Utilities::CalculateIntersectingPath(const FVector2D StartPos,const FVector2D StartDir,const float StartRadius,const FVector2D EndPos,const FVector2D EndDir,const float EndRadius,const float MinTurnRadius,FDubinsPath & OutPath)
```

AST · строки 355–462

```
360 Объявляет — static const float MinAngleCos = FMath::Cos(FMath::DegreesToRadians(5.0f));
361 Если (FVector2D::DotProduct(StartDir, EndDir) > MinAngleCos)
363   Возвращает false
367 Объявляет — float StartDistance = MAX_flt, EndDistance = MAX_flt;
368 Если (!IntersectRayRay2D(StartPos, StartDir, EndPos, -EndDir, StartDistance, EndDistance) && StartDistance > 0.0f && EndDistance > 0.0f)
370   Возвращает false
374 Объявляет — const FVector2D Corner = StartPos + StartDir * StartDistance;
375 Объявляет — const FVector2D StartCornerDir = -StartDir;
376 Объявляет — const FVector2D EndCornerDir = EndDir;
377 Объявляет — const FVector2D Bisector = (StartCornerDir + EndCornerDir).GetSafeNormal();
378 Объявляет — const float CosAngle = FVector2D::DotProduct(StartCornerDir, EndCornerDir);
379 Объявляет — const float HalfAngle = FMath::Acos(FMath::Clamp(CosAngle, -1.0f, 1.0f)) / 2.0f;
380 Объявляет — const float EdgeSlope = 1.0f / FMath::Tan(HalfAngle);
383 Объявляет — const float StartEdgeOffset = StartRadius * EdgeSlope;
384 Объявляет — const float EndEdgeOffset = EndRadius * EdgeSlope;
385 Объявляет — const float StartEdgeDist = StartDistance - StartEdgeOffset;
386 Объявляет — const float EndEdgeDist = EndDistance - EndEdgeOffset;
387 Объявляет — float Radius = 0.0f;
388 Если (StartEdgeDist > 0.0f || EndEdgeDist > 0.0f)
391   Объявляет — const float Weight = FMath::Max(0.0f, StartEdgeDist) / (FMath::Max(0.0f, StartEdgeDist) + FMath::Max(0.0f, EndEdgeDist));
392   Записывает в Radius значение FMath::Lerp(StartRadius, EndRadius, Weight)
394 Иначе
396   Записывает в Radius значение StartDistance < EndDistance ? StartRadius : EndRadius
400 Объявляет — float EdgeOffset = Radius * EdgeSlope;
404 Если (StartDistance < EdgeOffset)
406   Записывает в Radius значение StartDistance / EdgeSlope
407   Записывает в EdgeOffset значение StartDistance
410 Если (EndDistance < EdgeOffset)
412   Записывает в Radius значение EndDistance / EdgeSlope
413   Записывает в EdgeOffset значение EndDistance
417 Если (Radius < MinTurnRadius)
419   Возвращает false
422 Обновляет StartDistance операцией -= с EdgeOffset
423 Обновляет EndDistance операцией -= с EdgeOffset
426 Объявляет — const float MaxRoundingDistance = FVector2D::Distance(StartPos, EndPos);
427 Если (StartDistance > MaxRoundingDistance || EndDistance > MaxRoundingDistance)
429   Возвращает false
433 Объявляет — const FVector2D StartNorm = Rotate90CCW(StartDir);
434 Объявляет — const bool bTurnCCW = FVector2D::DotProduct(StartNorm, EndPos - StartPos) > 0.0f;
436 Объявляет — const float BisectorOffset = Radius / FMath::Sin(HalfAngle);
437 Объявляет — const FVector2D Center = Corner + Bisector * BisectorOffset;
438 Объявляет — const FVector2D StartEdgePos = StartPos + StartDir * StartDistance;
439 Объявляет — const FVector2D EndEdgePos = EndPos + -EndDir * EndDistance;
440 Объявляет — const FVector2D DirToStartEdgePos = StartEdgePos - Center;
441 Объявляет — const FVector2D DirToEndEdgePos = EndEdgePos - Center;
442 Объявляет — const float StartAngle = FMath::Atan2(DirToStartEdgePos.Y, DirToStartEdgePos.X);
443 Объявляет — const float EndAngle = FMath::Atan2(DirToEndEdgePos.Y, DirToEndEdgePos.X);
444 Объявляет — const float DeltaAngle = TurnAngle(StartAngle, EndAngle, bTurnCCW);
446 Записывает в OutPath.StartArc.Center значение Center
447 Записывает в OutPath.StartArc.Radius значение Radius
448 Записывает в OutPath.StartArc.StartAngle значение StartAngle
449 Записывает в OutPath.StartArc.DeltaAngle значение DeltaAngle * 0.5f
451 Записывает в OutPath.EndArc.Center значение Center
452 Записывает в OutPath.EndArc.Radius значение Radius
453 Записывает в OutPath.EndArc.StartAngle значение StartAngle + DeltaAngle * 0.5f
454 Записывает в OutPath.EndArc.DeltaAngle значение DeltaAngle * 0.5f
456 Записывает в OutPath.StartPos значение StartPos
457 Записывает в OutPath.StartDir значение StartDir
458 Записывает в OutPath.EndPos значение EndPos
459 Записывает в OutPath.EndDir значение EndDir
461 Возвращает true
```

<a id="sym-796656"></a>

## UE::ZoneShape::Utilities::CalculateIntersectingOrDubinsPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 469 · function

```
void UE::ZoneShape::Utilities::CalculateIntersectingOrDubinsPath(const FVector2D StartPos,const FVector2D StartDir,const float StartRadiusCCW,const float StartRadiusCW,const FVector2D EndPos,const FVector2D EndDir,const float EndRadiusCCW,const float EndRadiusCW,const float MinTurnRadius,FDubinsPath & OutPath)
```

AST · строки 469–486

```
473 Объявляет — const FVector2D StartNorm = Rotate90CCW(StartDir);
474 Объявляет — const FVector2D EndNorm = Rotate90CCW(EndDir);
476 Объявляет — const bool bStartCCW = FVector2D::DotProduct(StartNorm, EndPos - StartPos) < 0.0f;
477 Объявляет — const bool bEndCCW = FVector2D::DotProduct(EndNorm, StartPos - EndPos) < 0.0f;
479 Объявляет — const float StartRadius = bStartCCW ? StartRadiusCCW : StartRadiusCW;
480 Объявляет — const float EndRadius = bEndCCW ? EndRadiusCCW : EndRadiusCW;
482 Если (!CalculateIntersectingPath(StartPos, StartDir, StartRadius, EndPos, EndDir, EndRadius, MinTurnRadius, OutPath))
484   Вызывает CalculateDubinsPath(StartPos, StartDir, StartRadius, EndPos, EndDir, EndRadius, OutPath)
```

<a id="sym-796657"></a>

## UE::ZoneShape::Utilities::SimplifyShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 488 · function

```
void UE::ZoneShape::Utilities::SimplifyShape(TArray<FVector> & InOutPoints,const int32 StartIdx,const float Tolerance)
```

AST · строки 488–508

```
490 Объявляет — const float ToleranceSqr = FMath::Square(Tolerance);
491 Объявляет — int32 Index = StartIdx;
492 Цикл с условием — while ((Index + 2) < InOutPoints.Num())
495   Объявляет — const int32 Start = Index;
496   Объявляет — const int32 Mid = Index + 1;
497   Объявляет — const int32 End = Index + 2;
498   Если (FMath::PointDistToSegmentSquared(InOutPoints[Mid], InOutPoints[Start], InOutPoints[End]) < ToleranceSqr)
501     Вызывает InOutPoints.RemoveAt(Mid)
503   Иначе
505     Операция — Index++
```

<a id="sym-796658"></a>

## UE::ZoneShape::Utilities::TessellateDubinsPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 510 · function

```
void UE::ZoneShape::Utilities::TessellateDubinsPath(const FDubinsPath & Path,TArray<FVector> & OutPoints,const float TessTolerance)
```

AST · строки 510–536

```
512 Объявляет — const int32 PointsBegin = OutPoints.Num();
514 Вызывает OutPoints.Add(FVector(Path.StartPos, 0.0f))
516 Объявляет — const int32 StartDivs = CalculateArcDivs(Path.StartArc.Radius, Path.StartArc.DeltaAngle, TessTolerance);
517 Цикл — for (int32 Index = 0; Index < StartDivs; Index++)
519   Объявляет — const float Alpha = (float)(Index) / (float)(StartDivs-1);
520   Вызывает OutPoints.Add(FVector(Path.StartArc.Eval(Alpha), 0.0f))
523 Объявляет — const int32 EndDivs = CalculateArcDivs(Path.EndArc.Radius, Path.EndArc.DeltaAngle, TessTolerance);
524 Цикл — for (int32 Index = 0; Index < EndDivs; Index++)
526   Объявляет — const float Alpha = (float)(Index) / (float)(EndDivs-1);
527   Вызывает OutPoints.Add(FVector(Path.EndArc.Eval(Alpha), 0.0f))
530 Вызывает OutPoints.Add(FVector(Path.EndPos, 0.0f))
535 Вызывает SimplifyShape(OutPoints, PointsBegin, FMath::Max(KINDA_SMALL_NUMBER, TessTolerance * 0.1f))
```

<a id="sym-796659"></a>

## UE::ZoneShape::Utilities::FShapePoint::FShapePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 541 · prototype

```
UE::ZoneShape::Utilities::FShapePoint::FShapePoint()
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796660"></a>

## UE::ZoneShape::Utilities::FShapePoint::FShapePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 542 · function

```
UE::ZoneShape::Utilities::FShapePoint::FShapePoint(const FVector & InPosition,const FVector & InUp)
```

AST · строки 542–542

```
542 Инициализирует — : Position(InPosition), Up(InUp)
542 Пустое тело функции.
```

<a id="sym-796661"></a>

## UE::ZoneShape::Utilities::RemoveDegenerateSegments

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 549 · function

```
void UE::ZoneShape::Utilities::RemoveDegenerateSegments(TArray<FShapePoint> & Points,const bool bClosed)
```

AST · строки 549–572

```
551 Цикл — for (int32 i = 0; i < Points.Num() - 1; i++)
553   Если (Points.Num() <= 2)
555     Выходит из ближайшего цикла или switch — break;
558   Если (FVector::DistSquared(Points[i].Position, Points[i + 1].Position) < SMALL_NUMBER)
560     Вызывает Points.RemoveAt(i + 1)
561     Операция — i--
565 Если (bClosed)
567   Если (Points.Num() > 2 && FVector::DistSquared(Points[0].Position, Points.Last().Position) < SMALL_NUMBER)
569     Вызывает Points.Pop()
```

<a id="sym-796662"></a>

## UE::ZoneShape::Utilities::SimplifyShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 574 · function

```
void UE::ZoneShape::Utilities::SimplifyShape(TArray<FShapePoint> & Points,const float Tolerance)
```

AST · строки 574–594

```
576 Объявляет — const float ToleranceSqr = FMath::Square(Tolerance);
577 Объявляет — int32 Index = 0;
578 Цикл с условием — while ((Index + 2) < Points.Num())
581   Объявляет — const int32 Start = Index;
582   Объявляет — const int32 Mid = Index + 1;
583   Объявляет — const int32 End = Index + 2;
584   Если (FMath::PointDistToSegmentSquared(Points[Mid].Position, Points[Start].Position, Points[End].Position) < ToleranceSqr)
587     Вызывает Points.RemoveAt(Mid)
589   Иначе
591     Операция — Index++
```

<a id="sym-796663"></a>

## UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 596 · function

```
void UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(const FZoneShapePoint & StartShapePoint,const FZoneShapePoint & EndShapePoint,const FMatrix & LocalToWorld,FVector & OutStartPoint,FVector & OutStartControlPoint,FVector & OutEndControlPoint,FVector & OutEndPoint)
```

AST · строки 596–622

```
599 Если (StartShapePoint.Type == FZoneShapePointType::LaneProfile)
602   Записывает в OutStartPoint значение LocalToWorld.TransformPosition(StartShapePoint.GetLaneProfileLeft())
603   Записывает в OutStartControlPoint значение OutStartPoint
605 Иначе
607   Записывает в OutStartPoint значение LocalToWorld.TransformPosition(StartShapePoint.Position)
608   Записывает в OutStartControlPoint значение LocalToWorld.TransformPosition(StartShapePoint.GetOutControlPoint())
611 Если (EndShapePoint.Type == FZoneShapePointType::LaneProfile)
613   Записывает в OutEndPoint значение LocalToWorld.TransformPosition(EndShapePoint.GetLaneProfileRight())
614   Записывает в OutEndControlPoint значение OutEndPoint
616 Иначе
619   Записывает в OutEndControlPoint значение LocalToWorld.TransformPosition(EndShapePoint.GetInControlPoint())
620   Записывает в OutEndPoint значение LocalToWorld.TransformPosition(EndShapePoint.Position)
```

<a id="sym-796664"></a>

## UE::ZoneShape::Utilities::FlattenSplineSegments

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 624 · function

```
void UE::ZoneShape::Utilities::FlattenSplineSegments(TConstArrayView<FZoneShapePoint> Points,bool bClosed,const FMatrix & LocalToWorld,const float Tolerance,TArray<FShapePoint> & OutPoints)
```

AST · строки 624–687

```
627 Объявляет — const int32 NumPoints = Points.Num();
628 Объявляет — int StartIdx = bClosed ? (NumPoints - 1) : 0;
629 Объявляет — int Idx = bClosed ? 0 : 1;
632 Если (!bClosed)
634   Объявляет — const FZoneShapePoint& StartShapePoint = Points[StartIdx];
635   Если (StartShapePoint.Type != FZoneShapePointType::LaneProfile)
637     Объявляет — const FVector WorldPosition = LocalToWorld.TransformPosition(StartShapePoint.Position);
638     Объявляет — const FVector WorldUp = LocalToWorld.TransformVector(StartShapePoint.Rotation.RotateVector(FVector::UpVector)).GetSafeNormal();
639     Вызывает OutPoints.Add(FShapePoint(WorldPosition, WorldUp))
643 Объявляет — TArray<FVector> TempPoints;
644 Объявляет — TArray<float> TempProgression;
646 Цикл с условием — while (Idx < NumPoints)
648   Объявляет — FVector StartPosition(ForceInitToZero), StartControlPoint(ForceInitToZero), EndControlPoint(ForceInitToZero), EndPosition(ForceInitToZero);
649   Вызывает GetCubicBezierPointsFromShapeSegment(Points[StartIdx], Points[Idx], LocalToWorld, StartPosition, StartControlPoint, EndControlPoint, EndPosition)
654   Вызывает TempPoints.Reset()
655   Если (Points[StartIdx].Type == FZoneShapePointType::LaneProfile)
657     Вызывает TempPoints.Add(StartPosition)
659   Вызывает UE::CubicBezier::Tessellate(TempPoints, StartPosition, StartControlPoint, EndControlPoint, EndPosition, Tolerance)
661   Вызывает TempProgression.SetNum(TempPoints.Num())
664   Объявляет — float TotalDist = FVector::Dist(StartPosition, TempPoints[0]);
665   Цикл — for (int32 i = 0; i < TempPoints.Num() - 1; i++)
667     Записывает в TempProgression[i] значение TotalDist
668     Обновляет TotalDist операцией += с FVector::Dist(TempPoints[i], TempPoints[i + 1])
670   Записывает в TempProgression[TempProgression.Num() - 1] значение TotalDist
673   Объявляет — const FQuat StartRotation = Points[StartIdx].Rotation.Quaternion();
674   Объявляет — const FQuat EndRotation = Points[Idx].Rotation.Quaternion();
675   Цикл — for (int32 i = 0; i < TempPoints.Num(); i++)
677     Объявляет — const float Alpha = TempProgression[i] / TotalDist;
678     Объявляет — FQuat Rotation = FMath::Lerp(StartRotation, EndRotation, Alpha);
679     Объявляет — const FVector WorldUp = LocalToWorld.TransformVector(Rotation.RotateVector(FVector::UpVector)).GetSafeNormal();
680     Вызывает OutPoints.Add(FShapePoint(TempPoints[i], WorldUp))
683   Записывает в StartPosition значение EndPosition
684   Записывает в StartIdx значение Idx
685   Операция — Idx++
```

<a id="sym-796665"></a>

## UE::ZoneShape::Utilities::CalculateLaneProgression

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 689 · function

```
void UE::ZoneShape::Utilities::CalculateLaneProgression(TConstArrayView<FVector> LanePoints,const int32 PointsBegin,const int32 PointsEnd,TArray<float> & OutLaneProgression)
```

AST · строки 689–698

```
691 Объявляет — float TotalDist = 0.0f;
692 Цикл — for (int32 i = PointsBegin; i < PointsEnd - 1; i++)
694   Записывает в OutLaneProgression[i] значение TotalDist
695   Обновляет TotalDist операцией += с FVector::Dist(LanePoints[i], LanePoints[i + 1])
697 Записывает в OutLaneProgression[PointsEnd - 1] значение TotalDist
```

<a id="sym-796666"></a>

## UE::ZoneShape::Utilities::CalculateStartAndEndNormals

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 700 · function

```
void UE::ZoneShape::Utilities::CalculateStartAndEndNormals(TConstArrayView<FZoneShapePoint> Points,const FMatrix & LocalToWorld,FVector & OutStartNormal,FVector & OutEndNormal)
```

AST · строки 700–712

```
702 Объявляет — const int NumPoints = Points.Num();
703 Если (NumPoints < 2)
705   Записывает в OutStartNormal значение FVector::RightVector
706   Записывает в OutEndNormal значение FVector::RightVector
707   Завершает вызов без значения
710 Записывает в OutStartNormal значение LocalToWorld.TransformVector(Points[0].Rotation.RotateVector(FVector::RightVector).GetSafeNormal())
711 Записывает в OutEndNormal значение LocalToWorld.TransformVector(Points.Last().Rotation.RotateVector(FVector::RightVector).GetSafeNormal())
```

<a id="sym-796667"></a>

## UE::ZoneShape::Utilities::CalculateEdgeNormals

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 714 · function

```
void UE::ZoneShape::Utilities::CalculateEdgeNormals(TArrayView<FShapePoint> Points,TArray<FVector> & OutNormals)
```

AST · строки 714–730

```
716 Вызывает check(Points.Num() > 1)
718 Объявляет — const int32 NumPoints = Points.Num();
720 Вызывает OutNormals.SetNum(NumPoints)
722 Цикл — for (int32 i = 0; i < NumPoints - 1; i++)
724   Объявляет — FShapePoint& Point = Points[i];
725   Объявляет — FShapePoint& NextPoint = Points[i + 1];
726   Объявляет — const FVector Forward = NextPoint.Position - Point.Position;
727   Записывает в OutNormals[i] значение FVector::CrossProduct(Point.Up, Forward).GetSafeNormal()
729 Записывает в OutNormals[NumPoints - 1] значение OutNormals[NumPoints - 2]
```

<a id="sym-796668"></a>

## UE::ZoneShape::Utilities::CalculateMiters

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 732 · function

```
void UE::ZoneShape::Utilities::CalculateMiters(TArrayView<FShapePoint> Points,TConstArrayView<FVector> EdgeNormals)
```

AST · строки 732–764

```
734 Вызывает check(Points.Num() == EdgeNormals.Num())
736 Объявляет — const int32 NumPoints = Points.Num();
738 Записывает в Points[0].Right значение EdgeNormals[0]
740 Цикл — for (int32 i = 1; i < NumPoints - 1; i++)
744   Объявляет — FVector AvgNormal = (EdgeNormals[i - 1] + EdgeNormals[i]) * 0.5f;
745   Объявляет — const float LenSqr = AvgNormal.SizeSquared();
746   Если (LenSqr > KINDA_SMALL_NUMBER)
748     Объявляет — static const float MaxMiter = 20.0f;
749     Объявляет — float Scale = FMath::Min(1.0f / LenSqr, MaxMiter);
750     Если (Scale < (1.0f - KINDA_SMALL_NUMBER))
752       Записывает в Scale значение 1.0f
754     Записывает в Points[i].Right значение AvgNormal * Scale
756   Иначе
759     Записывает в Points[i].Right значение EdgeNormals[i]
763 Записывает в Points[NumPoints - 1].Right значение EdgeNormals[NumPoints - 1]
```

<a id="sym-796669"></a>

## UE::ZoneShape::Utilities::GetMinLaneProfileTessellationTolerance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 766 · function

```
float UE::ZoneShape::Utilities::GetMinLaneProfileTessellationTolerance(const FZoneLaneProfile & LaneProfile,const FZoneGraphTagMask ZoneTags,const FZoneGraphBuildSettings & BuildSettings)
```

AST · строки 766–775

```
768 Объявляет — float TessTolerance = MAX_flt;
769 Перебор — for (const FZoneLaneDesc& Lane : LaneProfile.Lanes)
771   Объявляет — const float LaneTessTolerance = BuildSettings.GetLaneTessellationTolerance(Lane.Tags | ZoneTags);
772   Записывает в TessTolerance значение FMath::Min(TessTolerance, LaneTessTolerance)
774 Возвращает TessTolerance
```

<a id="sym-796670"></a>

## UE::ZoneShape::Utilities::AddAdjacentLaneLinks

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 777 · function

```
void UE::ZoneShape::Utilities::AddAdjacentLaneLinks(const int32 CurrentLaneIndex,const int32 LaneDescIndex,const TArray<FZoneLaneDesc> & LaneDescs,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

AST · строки 777–830

```
779 Объявляет — const int32 NumLanes = LaneDescs.Num();
780 Объявляет — const FZoneLaneDesc& LaneDesc = LaneDescs[LaneDescIndex];
783 Объявляет — EZoneLaneLinkFlags PrevLinkFlags = EZoneLaneLinkFlags::None;
784 Объявляет — EZoneLaneLinkFlags NextLinkFlags = EZoneLaneLinkFlags::None;
785 Если (LaneDesc.Direction == EZoneLaneDirection::Forward)
787   Записывает в NextLinkFlags значение EZoneLaneLinkFlags::Left
788   Записывает в PrevLinkFlags значение EZoneLaneLinkFlags::Right
790 Иначе
790   Если (LaneDesc.Direction == EZoneLaneDirection::Backward)
792     Записывает в NextLinkFlags значение EZoneLaneLinkFlags::Right
793     Записывает в PrevLinkFlags значение EZoneLaneLinkFlags::Left
795   Иначе
795     Если (LaneDesc.Direction == EZoneLaneDirection::None)
797       Вызывает ensureMsgf(false, TEXT("This function should not be called on spacer/none lanes."))
798       Завершает вызов без значения
800     Иначе
802       Вызывает ensureMsgf(false, TEXT("Lane direction %d not implemented."), int32(LaneDesc.Direction))
805 Если ((LaneDescIndex + 1) < NumLanes)
807   Объявляет — const FZoneLaneDesc& NextLaneDesc = LaneDescs[LaneDescIndex + 1];
808   Если (NextLaneDesc.Direction != EZoneLaneDirection::None)
810     Если (LaneDesc.Direction != NextLaneDesc.Direction)
812       Обновляет NextLinkFlags операцией |= с EZoneLaneLinkFlags::OppositeDirection
814     Вызывает OutInternalLinks.Emplace(CurrentLaneIndex, FZoneLaneLinkData(CurrentLaneIndex + 1, EZoneLaneLinkType::Adjacent, NextLinkFlags))
818 Если ((LaneDescIndex - 1) >= 0)
820   Объявляет — const FZoneLaneDesc& PrevLaneDesc = LaneDescs[LaneDescIndex - 1];
821   Если (PrevLaneDesc.Direction != EZoneLaneDirection::None)
823     Если (LaneDesc.Direction != PrevLaneDesc.Direction)
825       Обновляет PrevLinkFlags операцией |= с EZoneLaneLinkFlags::OppositeDirection
827     Вызывает OutInternalLinks.Emplace(CurrentLaneIndex, FZoneLaneLinkData(CurrentLaneIndex - 1, EZoneLaneLinkType::Adjacent, PrevLinkFlags))
```

<a id="sym-796671"></a>

## UE::ZoneShape::Utilities::TessellateSplineShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 832 · function

```
void UE::ZoneShape::Utilities::TessellateSplineShape(TConstArrayView<FZoneShapePoint> Points,const FZoneLaneProfile & LaneProfile,const FZoneGraphTagMask ZoneTags,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

AST · строки 832–1001

```
835 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
836 Вызывает check(ZoneGraphSettings)
837 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
839 Объявляет — const bool bClosedShape = false;
841 Объявляет — const int32 ZoneIndex = OutZoneStorage.Zones.Num();
842 Объявляет — FZoneData& Zone = OutZoneStorage.Zones.AddDefaulted_GetRef();
843 Записывает в Zone.Tags значение ZoneTags
845 Объявляет — const float TessTolerance = GetMinLaneProfileTessellationTolerance(LaneProfile, ZoneTags, BuildSettings);
848 Объявляет — TArray<FShapePoint> CurvePoints;
849 Вызывает FlattenSplineSegments(Points, bClosedShape, LocalToWorld, TessTolerance, CurvePoints)
852 Вызывает RemoveDegenerateSegments(CurvePoints, bClosedShape)
855 Объявляет — TArray<FVector> EdgeNormals;
856 Вызывает CalculateEdgeNormals(CurvePoints, EdgeNormals)
858 Вызывает CalculateStartAndEndNormals(Points, LocalToWorld, EdgeNormals[0], EdgeNormals[EdgeNormals.Num() - 1])
861 Вызывает CalculateMiters(CurvePoints, EdgeNormals)
864 Записывает в Zone.BoundaryPointsBegin значение OutZoneStorage.BoundaryPoints.Num()
865 Объявляет — const float TotalWidth = LaneProfile.GetLanesTotalWidth();
866 Объявляет — const float HalfWidth = TotalWidth * 0.5f;
867 Цикл — for (int32 i = 0; i < CurvePoints.Num(); i++)
869   Объявляет — const FShapePoint& Point = CurvePoints[i];
870   Вызывает OutZoneStorage.BoundaryPoints.Add(Point.Position - Point.Right * HalfWidth)
872 Цикл — for (int32 i = CurvePoints.Num() - 1; i >= 0; i--)
874   Объявляет — const FShapePoint& Point = CurvePoints[i];
875   Вызывает OutZoneStorage.BoundaryPoints.Add(Point.Position + Point.Right * HalfWidth)
877 Записывает в Zone.BoundaryPointsEnd значение OutZoneStorage.BoundaryPoints.Num()
881 Объявляет — const FVector StartForward = LocalToWorld.TransformVector(Points[0].Rotation.RotateVector(FVector::ForwardVector).GetSafeNormal());
882 Объявляет — const FVector EndForward = LocalToWorld.TransformVector(Points.Last().Rotation.RotateVector(FVector::ForwardVector).GetSafeNormal());
884 Объявляет — TArray<FShapePoint> LanePoints;
885 Записывает в Zone.LanesBegin значение OutZoneStorage.Lanes.Num()
886 Объявляет — const int32 NumLanes = LaneProfile.Lanes.Num();
888 Объявляет — const uint16 FirstPointID = 0;
889 Объявляет — const uint16 LastPointID = uint16(Points.Num() - 1);
891 Объявляет — float CurWidth = 0.0f;
892 Цикл — for (int32 i = 0; i < NumLanes; i++)
894   Объявляет — const FZoneLaneDesc& LaneDesc = LaneProfile.Lanes[i];
897   Если (LaneDesc.Direction == EZoneLaneDirection::None)
899     Обновляет CurWidth операцией += с LaneDesc.Width
900     Переходит к следующей итерации — continue;
903   Объявляет — FZoneLaneData& Lane = OutZoneStorage.Lanes.AddDefaulted_GetRef();
904   Записывает в Lane.ZoneIndex значение ZoneIndex
905   Записывает в Lane.Width значение LaneDesc.Width
906   Записывает в Lane.Tags значение LaneDesc.Tags | ZoneTags
908   Записывает в Lane.StartEntryId значение FirstPointID
909   Записывает в Lane.EndEntryId значение LastPointID
910   Объявляет — const int32 CurrentLaneIndex = OutZoneStorage.Lanes.Num() - 1;
913   Вызывает AddAdjacentLaneLinks(CurrentLaneIndex, i, LaneProfile.Lanes, OutInternalLinks)
915   Объявляет — const float LanePos = HalfWidth - (CurWidth + LaneDesc.Width * 0.5f);
918   Вызывает LanePoints.Reset()
919   Если (LaneDesc.Direction == EZoneLaneDirection::Forward)
921     Цикл — for (int32 j = 0; j < CurvePoints.Num(); j++)
923       Объявляет — const FShapePoint& Point = CurvePoints[j];
924       Объявляет — FShapePoint& NewPoint = LanePoints.Add_GetRef(Point);
925       Обновляет NewPoint.Position операцией += с Point.Right * LanePos
928   Иначе
928     Если (LaneDesc.Direction == EZoneLaneDirection::Backward)
930       Вызывает Swap(Lane.StartEntryId, Lane.EndEntryId)
932       Цикл — for (int32 j = CurvePoints.Num() - 1; j >= 0; j--)
934         Объявляет — const FShapePoint& Point = CurvePoints[j];
935         Объявляет — FShapePoint& NewPoint = LanePoints.Add_GetRef(Point);
936         Обновляет NewPoint.Position операцией += с Point.Right * LanePos
939     Иначе
941       Вызывает ensure(false)
945   Объявляет — const float LaneTessTolerance = BuildSettings.GetLaneTessellationTolerance(Lane.Tags);
946   Вызывает SimplifyShape(LanePoints, LaneTessTolerance)
948   Записывает в Lane.PointsBegin значение OutZoneStorage.LanePoints.Num()
949   Перебор — for (const FShapePoint& Point : LanePoints)
951     Вызывает OutZoneStorage.LanePoints.Add(Point.Position)
952     Вызывает OutZoneStorage.LaneUpVectors.Add(Point.Up)
954   Записывает в Lane.PointsEnd значение OutZoneStorage.LanePoints.Num()
957   Если (LaneDesc.Direction == EZoneLaneDirection::Forward)
959     Вызывает OutZoneStorage.LaneTangentVectors.Add(StartForward)
961   Иначе
963     Вызывает OutZoneStorage.LaneTangentVectors.Add(-EndForward)
966   Цикл — for (int32 PointIndex = Lane.PointsBegin + 1; PointIndex < Lane.PointsEnd - 1; PointIndex++)
968     Объявляет — const FVector WorldTangent = (OutZoneStorage.LanePoints[PointIndex + 1] - OutZoneStorage.LanePoints[PointIndex - 1]).GetSafeNormal();
969     Вызывает OutZoneStorage.LaneTangentVectors.Add(WorldTangent)
972   Если (LaneDesc.Direction == EZoneLaneDirection::Forward)
974     Вызывает OutZoneStorage.LaneTangentVectors.Add(EndForward)
976   Иначе
978     Вызывает OutZoneStorage.LaneTangentVectors.Add(-StartForward)
982   Обновляет CurWidth операцией += с LaneDesc.Width
985 Записывает в Zone.LanesEnd значение OutZoneStorage.Lanes.Num()
988 Вызывает OutZoneStorage.LanePointProgressions.AddZeroed(OutZoneStorage.LanePoints.Num() - OutZoneStorage.LanePointProgressions.Num())
989 Цикл — for (int32 i = Zone.LanesBegin; i < Zone.LanesEnd; i++)
991   Объявляет — const FZoneLaneData& Lane = OutZoneStorage.Lanes[i];
992   Вызывает CalculateLaneProgression(OutZoneStorage.LanePoints, Lane.PointsBegin, Lane.PointsEnd, OutZoneStorage.LanePointProgressions)
996 Вызывает Zone.Bounds.Init()
997 Цикл — for (int32 i = Zone.BoundaryPointsBegin; i < Zone.BoundaryPointsEnd; i++)
999   Обновляет Zone.Bounds операцией += с OutZoneStorage.BoundaryPoints[i]
```

<a id="sym-796672"></a>

## UE::ZoneShape::Utilities::FLaneConnectionCandidate::FLaneConnectionCandidate

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1022 · prototype

```
UE::ZoneShape::Utilities::FLaneConnectionCandidate::FLaneConnectionCandidate()
```

Явное объявление · строки 1022–1022

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796673"></a>

## UE::ZoneShape::Utilities::FLaneConnectionCandidate::FLaneConnectionCandidate

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1023 · function

```
UE::ZoneShape::Utilities::FLaneConnectionCandidate::FLaneConnectionCandidate(const int32 InSourceSlot,const int32 InDestSlot,const FZoneGraphTagMask InTagMask)
```

AST · строки 1023–1023

```
1023 Инициализирует — : SourceSlot(InSourceSlot), DestSlot(InDestSlot), TagMask(InTagMask)
1023 Пустое тело функции.
```

<a id="sym-796674"></a>

## UE::ZoneShape::Utilities::CalcDestinationSide

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1029 · function

```
bool UE::ZoneShape::Utilities::CalcDestinationSide(TConstArrayView<FLaneConnectionSlot> SourceSlots,TConstArrayView<FLaneConnectionSlot> DestSlots)
```

AST · строки 1029–1037

```
1031 Объявляет — const FVector SourceCenter = (SourceSlots[0].Position + SourceSlots.Last().Position);
1032 Объявляет — const FVector DestCenter = (DestSlots[0].Position + DestSlots.Last().Position);
1033 Объявляет — const FVector Forward = (SourceSlots[0].Forward - DestSlots[0].Forward).GetSafeNormal();
1034 Объявляет — const FVector SourceSide = FVector::CrossProduct(Forward, SourceSlots[0].Up);
1035 Объявляет — const float ProjectedPos = FVector::DotProduct(SourceSide, DestCenter - SourceCenter);
1036 Возвращает ProjectedPos < 0.0f
```

<a id="sym-796675"></a>

## UE::ZoneShape::Utilities::FitRange

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1039 · function

```
int32 UE::ZoneShape::Utilities::FitRange(const int32 RangeFirst,const int32 RangeNum,const int32 Space)
```

AST · строки 1039–1047

```
1041 Объявляет — int32 First = FMath::Max(0, RangeFirst);
1042 Если ((First + RangeNum) > Space)
1044   Записывает в First значение Space - RangeNum
1046 Возвращает First
```

<a id="sym-796676"></a>

## UE::ZoneShape::Utilities::AddOrUpdateConnection

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1049 · function

```
void UE::ZoneShape::Utilities::AddOrUpdateConnection(TArray<FLaneConnectionCandidate> & Candidates,const int32 SourceSlot,const int32 DestSlot,const FZoneGraphTag Tag)
```

AST · строки 1049–1060

```
1051 Объявляет — FLaneConnectionCandidate* Cand = Candidates.FindByPredicate([SourceSlot, DestSlot](const FLaneConnectionCandidate& Cand) -> bool { return Cand.SourceSlot == SourceSlot&& Cand.DestSlot == DestSlot; });
1052 Если (Cand != nullptr)
1054   Записывает в Cand->TagMask значение Cand->TagMask | FZoneGraphTagMask(Tag)
1056 Иначе
1058   Вызывает Candidates.Add(FLaneConnectionCandidate(SourceSlot, DestSlot, FZoneGraphTagMask(Tag)))
```

<a id="sym-796677"></a>

## UE::ZoneShape::Utilities::AddOrUpdateConnection::__anonf63259c70102

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1051 · function

```
bool UE::ZoneShape::Utilities::AddOrUpdateConnection::__anonf63259c70102(const FLaneConnectionCandidate& Cand)
```

Лямбда AST · строки 1051–1051

```
1051 Захват лямбды — [SourceSlot, DestSlot]
1051 Возвращает Cand.SourceSlot == SourceSlot&& Cand.DestSlot == DestSlot
```

<a id="sym-796678"></a>

## UE::ZoneShape::Utilities::AppendLaneConnectionCandidates

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1062 · function

```
void UE::ZoneShape::Utilities::AppendLaneConnectionCandidates(TArray<FLaneConnectionCandidate> & Candidates,TConstArrayView<FLaneConnectionSlot> SourceSlots,TConstArrayView<FLaneConnectionSlot> DestSlots,const FZoneGraphTag Tag,const int32 MainDestPointIndex)
```

AST · строки 1062–1145

```
1065 Объявляет — const int32 SourceNum = SourceSlots.Num();
1066 Объявляет — const int32 DestNum = DestSlots.Num();
1068 Если (SourceNum == 0 || DestNum == 0)
1070   Завершает вызов без значения
1074 Объявляет — const int32 DestPointIndex = DestSlots[0].PointIndex;
1075 Объявляет — const EZoneShapeLaneConnectionRestrictions ConnectionRestrictions = DestSlots[0].Restrictions;
1078 Если (EnumHasAnyFlags(ConnectionRestrictions, EZoneShapeLaneConnectionRestrictions::OneLanePerDestination) && DestPointIndex != MainDestPointIndex)
1082   Объявляет — const int32 SourceIdx = CalcDestinationSide(DestSlots, SourceSlots) ? 0 : (SourceNum - 1);
1083   Объявляет — const int32 DestIdx = CalcDestinationSide(SourceSlots, DestSlots) ? (DestNum - 1) : 0;
1086   Вызывает AddOrUpdateConnection(Candidates, SourceSlots[SourceIdx].Index, DestSlots[DestIdx].Index, Tag)
1088   Завершает вызов без значения
1091 Если (EnumHasAnyFlags(ConnectionRestrictions, EZoneShapeLaneConnectionRestrictions::MergeLanesToOneDestinationLane))
1094   Объявляет — const int32 BestDestLaneIndex = CalcDestinationSide(SourceSlots, DestSlots) ? (DestNum - 1) : 0;
1096   Цикл — for (int32 i = 0; i < SourceNum; i++)
1098     Объявляет — const int32 SourceIdx = i;
1099     Объявляет — const int32 DestIdx = BestDestLaneIndex;
1101     Вызывает AddOrUpdateConnection(Candidates, SourceSlots[SourceIdx].Index, DestSlots[DestIdx].Index, Tag)
1104   Завершает вызов без значения
1107 Объявляет — const bool bOneLanePerDestination = EnumHasAnyFlags(ConnectionRestrictions, EZoneShapeLaneConnectionRestrictions::OneLanePerDestination);
1109 Если (SourceNum < DestNum)
1111   Объявляет — const int32 BestLaneIndex = CalcDestinationSide(SourceSlots, DestSlots) ? (DestNum - 1) : 0;
1114   Объявляет — const int32 FirstIndex = FitRange(BestLaneIndex - SourceNum/2, SourceNum, DestNum);
1116   Цикл — for (int32 i = 0; i < DestNum; i++)
1118     Объявляет — const int32 SourceIdxUnClamped = i - FirstIndex;
1119     Если (bOneLanePerDestination && (SourceIdxUnClamped < 0 || SourceIdxUnClamped >= SourceNum))
1121       Переходит к следующей итерации — continue;
1124     Объявляет — const int32 SourceIdx = FMath::Clamp(SourceIdxUnClamped, 0, SourceNum - 1);
1125     Объявляет — const int32 DestIdx = i;
1127     Вызывает AddOrUpdateConnection(Candidates, SourceSlots[SourceIdx].Index, DestSlots[DestIdx].Index, Tag)
1130 Иначе
1132   Объявляет — const int32 BestLaneIndex = CalcDestinationSide(SourceSlots, DestSlots) ? 0 : (SourceNum - 1);
1135   Объявляет — const int32 FirstIndex = FitRange(BestLaneIndex - DestNum/2, DestNum, SourceNum);
1137   Цикл — for (int32 i = 0; i < SourceNum; i++)
1139     Объявляет — const int32 SourceIdx = i;
1140     Объявляет — const int32 DestIdx = FMath::Clamp(i - FirstIndex, 0, DestNum - 1);
1142     Вызывает AddOrUpdateConnection(Candidates, SourceSlots[SourceIdx].Index, DestSlots[DestIdx].Index, Tag)
```

<a id="sym-796679"></a>

## UE::ZoneShape::Utilities::GetLaneCompatibilityScore

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1147 · function

```
float UE::ZoneShape::Utilities::GetLaneCompatibilityScore(const FZoneLaneProfile & ProfileA,const FZoneLaneProfile & ProfileB)
```

AST · строки 1147–1167

```
1150 Если (ProfileA.ID == ProfileB.ID)
1152   Возвращает 1.f
1155 Объявляет — const float MaxLaneNumScore = 0.75f;
1156 Объявляет — const int32 NumLanesA = ProfileA.Lanes.Num();
1157 Объявляет — const int32 NumLanesB = ProfileB.Lanes.Num();
1158 Если (NumLanesA == NumLanesB == 0)
1160   Возвращает MaxLaneNumScore
1163 Объявляет — const int32 MinLanes = FMath::Min(NumLanesA, NumLanesB);
1164 Объявляет — const int32 MaxLanes = FMath::Max(NumLanesA, NumLanesB);
1166 Возвращает MaxLaneNumScore * (MinLanes / (float)MaxLanes)
```

<a id="sym-796680"></a>

## UE::ZoneShape::Utilities::CanConnectProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1169 · function

```
bool UE::ZoneShape::Utilities::CanConnectProfiles(const FZoneLaneProfile & SourceProfile,const FZoneLaneProfile & DestProfile)
```

AST · строки 1169–1190

```
1171 Объявляет — int32 PotentialConnections = 0;
1173 Цикл — for (int32 i = 0; i < SourceProfile.Lanes.Num(); i++)
1175   Объявляет — const FZoneLaneDesc& SourceLaneDesc = SourceProfile.Lanes[i];
1176   Если (SourceLaneDesc.Direction == EZoneLaneDirection::Forward)
1178     Цикл — for (int32 j = 0; j < DestProfile.Lanes.Num(); j++)
1180       Объявляет — const FZoneLaneDesc& DestLaneDesc = DestProfile.Lanes[j];
1181       Если (DestLaneDesc.Direction == EZoneLaneDirection::Backward && SourceLaneDesc.Tags.ContainsAny(DestLaneDesc.Tags))
1183         Операция — PotentialConnections++
1189 Возвращает PotentialConnections > 0
```

<a id="sym-796681"></a>

## UE::ZoneShape::Utilities::FConnectionEntry::FConnectionEntry

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1194 · function

```
UE::ZoneShape::Utilities::FConnectionEntry::FConnectionEntry(const FZoneShapePoint & InPoint,const FZoneLaneProfile & InProfile,const uint16 InEntryID,const int32 InOutgoingConnections,const int32 InIncomingConnections)
```

AST · строки 1194–1196

```
1195 Инициализирует — : Point(InPoint), Profile(InProfile), EntryID(InEntryID), OutgoingConnections(InOutgoingConnections), IncomingConnections(InIncomingConnections)
1196 Пустое тело функции.
```

<a id="sym-796682"></a>

## UE::ZoneShape::Utilities::BuildLanesBetweenPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1205 · function

```
void UE::ZoneShape::Utilities::BuildLanesBetweenPoints(const FConnectionEntry & Source,TConstArrayView<FConnectionEntry> Destinations,const EZoneShapePolygonRoutingType RoutingType,const FZoneGraphTagMask ZoneTags,const FZoneGraphBuildSettings & BuildSettings,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

AST · строки 1205–1721

```
1209 Объявляет — const float LaneConnectionAngle = BuildSettings.LaneConnectionAngle;
1210 Объявляет — const float MaxConnectionAngleCos = FMath::Cos(FMath::DegreesToRadians(LaneConnectionAngle));
1211 Объявляет — const float TurnThresholdAngleCos = FMath::Cos(FMath::DegreesToRadians(BuildSettings.TurnThresholdAngle));
1213 Объявляет — const float SourceTotalWidth = Source.Profile.GetLanesTotalWidth();
1216 Объявляет — const FVector SourcePosition = LocalToWorld.TransformPosition(Source.Point.Position);
1217 Объявляет — const FVector SourceLaneLeft = LocalToWorld.TransformPosition(Source.Point.GetLaneProfileLeft());
1218 Объявляет — const FVector SourceLaneRight = LocalToWorld.TransformPosition(Source.Point.GetLaneProfileRight());
1219 Объявляет — const FVector SourceForward = LocalToWorld.TransformVector(Source.Point.Rotation.RotateVector(FVector::ForwardVector));
1220 Объявляет — const FVector SourceUp = LocalToWorld.TransformVector(Source.Point.Rotation.RotateVector(FVector::UpVector));
1222 Объявляет — FZoneGraphTagMask UsedTags = FZoneGraphTagMask::None;
1225 Объявляет — TArray<FLaneConnectionSlot> SourceSlots;
1227 Объявляет — float SourceWidth = 0.0f;
1228 Цикл — for (int32 i = 0; i < Source.Profile.Lanes.Num(); i++)
1230   Объявляет — const FZoneLaneDesc& SourceLaneDesc = Source.Profile.Lanes[i];
1233   Если (SourceLaneDesc.Direction == EZoneLaneDirection::Forward)
1236     Объявляет — const float SourcePositionFrac = (SourceWidth + SourceLaneDesc.Width * 0.5f) / SourceTotalWidth;
1237     Объявляет — const FVector SourceLanePosition = FMath::Lerp(SourceLaneRight, SourceLaneLeft, SourcePositionFrac);
1239     Объявляет — FLaneConnectionSlot& Slot = SourceSlots.AddDefaulted_GetRef();
1240     Записывает в Slot.Position значение SourceLanePosition
1241     Записывает в Slot.Forward значение SourceForward
1242     Записывает в Slot.Up значение SourceUp
1243     Записывает в Slot.LaneDesc значение SourceLaneDesc
1244     Записывает в Slot.Index значение SourceSlots.Num() - 1
1245     Записывает в Slot.EntryID значение Source.EntryID
1246     Записывает в Slot.Profile значение &Source.Profile
1247     Записывает в Slot.DistanceFromProfileEdge значение FMath::Lerp(0.0f, SourceTotalWidth, SourcePositionFrac)
1248     Записывает в Slot.DistanceFromFarProfileEdge значение SourceTotalWidth - Slot.DistanceFromProfileEdge
1249     Записывает в Slot.InnerTurningRadius значение Source.Point.InnerTurnRadius
1251     Записывает в UsedTags значение UsedTags | SourceLaneDesc.Tags
1253   Обновляет SourceWidth операцией += с SourceLaneDesc.Width
1258 Объявляет — TArray<FLaneConnectionSlot> DestSlots;
1259 Объявляет — TArray<int32> DestSlotRanges;
1261 Объявляет — int32 MainDestPointIndex = 0;
1262 Объявляет — float MainDestScore = 0;
1264 Цикл — for (int32 PointIndex = Destinations.Num() - 1; PointIndex >= 0; PointIndex--)
1266   Объявляет — const FConnectionEntry& Dest = Destinations[PointIndex];
1267   Объявляет — const FZoneShapePoint& DestPoint = Dest.Point;
1268   Объявляет — const FZoneLaneProfile& DestLaneProfile = Dest.Profile;
1270   Объявляет — const float DestTotalWidth = DestLaneProfile.GetLanesTotalWidth();
1272   Объявляет — const FVector DestLaneLeft = LocalToWorld.TransformPosition(DestPoint.GetLaneProfileLeft());
1273   Объявляет — const FVector DestLaneRight = LocalToWorld.TransformPosition(DestPoint.GetLaneProfileRight());
1274   Объявляет — const FVector DestForward = LocalToWorld.TransformVector(DestPoint.Rotation.RotateVector(FVector::ForwardVector));
1275   Объявляет — const FVector DestUp = LocalToWorld.TransformVector(DestPoint.Rotation.RotateVector(FVector::UpVector));
1278   Если (FVector::DotProduct(SourceForward, -DestForward) < MaxConnectionAngleCos)
1280     Переходит к следующей итерации — continue;
1283   Объявляет — const FVector ClosestDestPoint = FMath::ClosestPointOnSegment(SourcePosition, DestLaneLeft, DestLaneRight);
1284   Объявляет — const FVector DirToDest = (ClosestDestPoint - SourcePosition).GetSafeNormal();
1286   Объявляет — const bool bHasOneDestination = Destinations.Num() == 1;
1288   Объявляет — const EZoneShapeLaneConnectionRestrictions RestrictionsFromRules = BuildSettings.GetConnectionRestrictions(ZoneTags, Source.Profile, Source.OutgoingConnections, Dest.Profile, Dest.IncomingConnections);
1291   Объявляет — const EZoneShapeLaneConnectionRestrictions Restrictions = Source.Point.GetLaneConnectionRestrictions() | RestrictionsFromRules;
1294   Если (EnumHasAnyFlags(Restrictions, EZoneShapeLaneConnectionRestrictions::NoLeftTurn | EZoneShapeLaneConnectionRestrictions::NoRightTurn))
1296     Объявляет — const bool bRemoveLeft = EnumHasAnyFlags(Restrictions, EZoneShapeLaneConnectionRestrictions::NoLeftTurn);
1297     Объявляет — const bool bRemoveRight = EnumHasAnyFlags(Restrictions, EZoneShapeLaneConnectionRestrictions::NoRightTurn);
1300     Объявляет — const FVector SourceSide = FVector::CrossProduct(SourceForward, SourceUp);
1302     Объявляет — const bool bIsTurning = FVector::DotProduct(SourceForward, DirToDest) < TurnThresholdAngleCos;
1303     Объявляет — const bool bIsLeftTurn = FVector::DotProduct(SourceSide, DirToDest) > 0.0f;
1304     Если (bIsTurning)
1306       Объявляет — const bool bSkip = bIsLeftTurn ? bRemoveLeft : bRemoveRight;
1307       Если (bSkip)
1309         Переходит к следующей итерации — continue;
1315   Объявляет — float Score = GetLaneCompatibilityScore(Source.Profile, Dest.Profile);
1316   Если (FMath::IsNearlyEqual(Score, MainDestScore))
1318     Записывает в Score значение FVector::DotProduct(SourceForward, DirToDest)
1320   Если (Score > MainDestScore)
1322     Записывает в MainDestScore значение Score
1323     Записывает в MainDestPointIndex значение PointIndex
1326   Вызывает DestSlotRanges.Add(DestSlots.Num())
1328   Объявляет — float DestWidth = DestTotalWidth;
1329   Цикл — for (int32 i = DestLaneProfile.Lanes.Num() - 1; i >= 0; i--)
1331     Объявляет — const FZoneLaneDesc& DestLaneDesc = DestLaneProfile.Lanes[i];
1333     Обновляет DestWidth операцией -= с DestLaneDesc.Width
1335     Если (DestLaneDesc.Direction == EZoneLaneDirection::Backward)
1338       Объявляет — const float DestPositionFrac = (DestWidth + DestLaneDesc.Width * 0.5f) / DestTotalWidth;
1339       Объявляет — const FVector DestLanePosition = FMath::Lerp(DestLaneRight, DestLaneLeft, DestPositionFrac);
1341       Объявляет — FLaneConnectionSlot& Slot = DestSlots.AddDefaulted_GetRef();
1342       Записывает в Slot.Position значение DestLanePosition
1343       Записывает в Slot.Forward значение DestForward
1344       Записывает в Slot.Up значение DestUp
1345       Записывает в Slot.LaneDesc значение DestLaneDesc
1346       Записывает в Slot.Index значение DestSlots.Num() - 1
1347       Записывает в Slot.PointIndex значение PointIndex
1348       Записывает в Slot.EntryID значение Dest.EntryID
1349       Записывает в Slot.Profile значение &DestLaneProfile
1350       Записывает в Slot.Restrictions значение Restrictions
1351       Записывает в Slot.DistanceFromProfileEdge значение FMath::Lerp(0.0f, DestTotalWidth, DestPositionFrac)
1352       Записывает в Slot.DistanceFromFarProfileEdge значение DestTotalWidth - Slot.DistanceFromProfileEdge
1353       Записывает в Slot.InnerTurningRadius значение Dest.Point.InnerTurnRadius
1355       Записывает в UsedTags значение UsedTags | DestLaneDesc.Tags
1360 Вызывает DestSlotRanges.Add(DestSlots.Num())
1363 Записывает в UsedTags значение UsedTags & BuildSettings.LaneConnectionMask
1366 Объявляет — TArray<FLaneConnectionSlot> TagSourceSlots;
1367 Объявляет — TArray<FLaneConnectionSlot> TagDestSlots;
1368 Объявляет — TArray<EZoneShapeLaneConnectionRestrictions> ConnectionRestrictions;
1369 Объявляет — TArray<FLaneConnectionCandidate> Candidates;
1371 Цикл — for (int32 i = 0; i < DestSlotRanges.Num() - 1; i++)
1373   Объявляет — const int32 DestSlotsBegin = DestSlotRanges[i];
1374   Объявляет — const int32 DestSlotsEnd = DestSlotRanges[i + 1];
1375   Цикл — for (uint8 TagIndex = 0; TagIndex < uint8(EZoneGraphTags::MaxTags); TagIndex++)
1377     Объявляет — FZoneGraphTag Tag = FZoneGraphTag(TagIndex);
1378     Если (!UsedTags.Contains(Tag))
1380       Переходит к следующей итерации — continue;
1384     Вызывает TagSourceSlots.Reset()
1385     Перебор — for (const FLaneConnectionSlot& Slot : SourceSlots)
1387       Если (Slot.LaneDesc.Tags.Contains(Tag))
1389         Вызывает TagSourceSlots.Add(Slot)
1392     Вызывает TagDestSlots.Reset()
1393     Вызывает ConnectionRestrictions.Reset()
1394     Цикл — for (int32 j = DestSlotsBegin; j < DestSlotsEnd; j++)
1396       Объявляет — const FLaneConnectionSlot& Slot = DestSlots[j];
1397       Если (Slot.LaneDesc.Tags.Contains(Tag))
1399         Объявляет — const FConnectionEntry& Dest = Destinations[Slot.PointIndex];
1400         Вызывает TagDestSlots.Add(Slot)
1404     Если (TagSourceSlots.Num() > 0 && TagDestSlots.Num() > 0)
1406       Вызывает AppendLaneConnectionCandidates(Candidates, TagSourceSlots, TagDestSlots, Tag, MainDestPointIndex)
1414 Если (UE::ZoneGraph::Debug::bRemoveOverlap)
1416   Цикл — for (int32 Index = 0; Index < Candidates.Num() - 1; Index++)
1418     Объявляет — const FLaneConnectionCandidate& Cand = Candidates[Index];
1419     Цикл — for (int32 NextIndex = Index + 1; NextIndex < Candidates.Num(); NextIndex++)
1421       Объявляет — const FLaneConnectionCandidate& NextCand = Candidates[NextIndex];
1422       Если ((Cand.SourceSlot < NextCand.SourceSlot && Cand.DestSlot > NextCand.DestSlot) || (Cand.SourceSlot > NextCand.SourceSlot && Cand.DestSlot < NextCand.DestSlot))
1425         Объявляет — const FLaneConnectionSlot& SourceSlot = SourceSlots[Cand.SourceSlot];
1426         Объявляет — const FLaneConnectionSlot& DestSlot = DestSlots[Cand.DestSlot];
1427         Объявляет — const FLaneConnectionSlot& NextSourceSlot = SourceSlots[NextCand.SourceSlot];
1428         Объявляет — const FLaneConnectionSlot& NextDestSlot = DestSlots[NextCand.DestSlot];
1430         Объявляет — float Score = GetLaneCompatibilityScore(*SourceSlot.Profile, *DestSlot.Profile);
1431         Объявляет — float NextScore = GetLaneCompatibilityScore(*NextSourceSlot.Profile, *NextDestSlot.Profile);
1433         Если (FMath::IsNearlyEqual(Score, NextScore))
1435           Объявляет — const FVector Dir = (DestSlot.Position - SourceSlot.Position).GetSafeNormal();
1436           Объявляет — const FVector NextDir = (NextDestSlot.Position - NextSourceSlot.Position).GetSafeNormal();
1437           Записывает в Score значение FVector::DotProduct(SourceSlot.Forward, Dir)
1438           Записывает в NextScore значение FVector::DotProduct(NextSourceSlot.Forward, NextDir)
1442         Если (Score > NextScore)
1444           Вызывает Candidates.RemoveAt(NextIndex)
1446         Иначе
1448           Вызывает Candidates.RemoveAt(Index)
1451         Операция — Index--
1452         Выходит из ближайшего цикла или switch — break;
1460 Если (UE::ZoneGraph::Debug::bRemoveSameDestination)
1462   Объявляет — TArray<int32> SourceConnectionCount;
1463   Объявляет — TArray<int32> DestConnectionCount;
1464   Вызывает SourceConnectionCount.SetNumZeroed(SourceSlots.Num())
1465   Вызывает DestConnectionCount.SetNumZeroed(DestSlots.Num())
1466   Перебор — for (const FLaneConnectionCandidate& Cand : Candidates)
1468     Операция — SourceConnectionCount[Cand.SourceSlot]++
1469     Операция — DestConnectionCount[Cand.DestSlot]++
1472   Цикл — for (int32 Index = 0; Index < Candidates.Num() - 1; Index++)
1474     Объявляет — const FLaneConnectionCandidate& Cand = Candidates[Index];
1475     Цикл — for (int32 NextIndex = Index + 1; NextIndex < Candidates.Num(); NextIndex++)
1477       Объявляет — const FLaneConnectionCandidate& NextCand = Candidates[NextIndex];
1479       Если ((SourceConnectionCount[Cand.SourceSlot] == 1 && SourceConnectionCount[NextCand.SourceSlot] == 1) || (DestConnectionCount[Cand.DestSlot] == 1 && DestConnectionCount[NextCand.DestSlot] == 1))
1483         Переходит к следующей итерации — continue;
1487       Если (Cand.DestSlot == NextCand.DestSlot)
1489         Если (SourceConnectionCount[Cand.SourceSlot] == 1 && SourceConnectionCount[NextCand.SourceSlot] > 1)
1492           Операция — SourceConnectionCount[NextCand.SourceSlot]--
1493           Операция — DestConnectionCount[NextCand.DestSlot]--
1494           Вызывает Candidates.RemoveAt(NextIndex)
1496         Иначе
1496           Если (SourceConnectionCount[NextCand.SourceSlot] == 1 && SourceConnectionCount[Cand.SourceSlot] > 1)
1499             Операция — SourceConnectionCount[Cand.SourceSlot]--
1500             Операция — DestConnectionCount[Cand.DestSlot]--
1501             Вызывает Candidates.RemoveAt(Index)
1503           Иначе
1503             Если (DestConnectionCount[Cand.DestSlot] == 1 && DestConnectionCount[NextCand.DestSlot] > 1)
1506               Операция — SourceConnectionCount[NextCand.SourceSlot]--
1507               Операция — DestConnectionCount[NextCand.DestSlot]--
1508               Вызывает Candidates.RemoveAt(NextIndex)
1510             Иначе
1510               Если (DestConnectionCount[NextCand.DestSlot] == 1 && DestConnectionCount[Cand.DestSlot] > 1)
1513                 Операция — SourceConnectionCount[Cand.SourceSlot]--
1514                 Операция — DestConnectionCount[Cand.DestSlot]--
1515                 Вызывает Candidates.RemoveAt(Index)
1517               Иначе
1520                 Объявляет — const FLaneConnectionSlot& SourceSlot = SourceSlots[Cand.SourceSlot];
1521                 Объявляет — const FLaneConnectionSlot& DestSlot = DestSlots[Cand.DestSlot];
1522                 Объявляет — const FLaneConnectionSlot& NextSourceSlot = SourceSlots[NextCand.SourceSlot];
1523                 Объявляет — const FLaneConnectionSlot& NextDestSlot = DestSlots[NextCand.DestSlot];
1526                 Объявляет — float Score = GetLaneCompatibilityScore(*SourceSlot.Profile, *DestSlot.Profile);
1527                 Объявляет — float NextScore = GetLaneCompatibilityScore(*NextSourceSlot.Profile, *NextDestSlot.Profile);
1528                 Если (FMath::IsNearlyEqual(Score, NextScore))
1530                   Объявляет — const FVector Dir = (DestSlot.Position - SourceSlot.Position).GetSafeNormal();
1531                   Объявляет — const FVector NextDir = (NextDestSlot.Position - NextSourceSlot.Position).GetSafeNormal();
1532                   Записывает в Score значение FVector::DotProduct(SourceSlot.Forward, Dir)
1533                   Записывает в NextScore значение FVector::DotProduct(NextSourceSlot.Forward, NextDir)
1536                 Если (Score > NextScore)
1538                   Операция — SourceConnectionCount[NextCand.SourceSlot]--
1539                   Операция — DestConnectionCount[NextCand.DestSlot]--
1540                   Вызывает Candidates.RemoveAt(NextIndex)
1542                 Иначе
1544                   Операция — SourceConnectionCount[Cand.SourceSlot]--
1545                   Операция — DestConnectionCount[Cand.DestSlot]--
1546                   Вызывает Candidates.RemoveAt(Index)
1549         Операция — Index--
1550         Выходит из ближайшего цикла или switch — break;
1557 Если (UE::ZoneGraph::Debug::bFillEmptyDestination)
1562   Объявляет — TArray<int32> DestConnectionCount;
1563   Вызывает DestConnectionCount.SetNumZeroed(DestSlots.Num())
1564   Перебор — for (const FLaneConnectionCandidate& Cand : Candidates)
1566     Операция — DestConnectionCount[Cand.DestSlot]++
1569   Цикл — for (int32 DestSlotIdx = 0; DestSlotIdx < DestConnectionCount.Num(); DestSlotIdx++)
1572     Если (DestConnectionCount[DestSlotIdx] > 0)
1574       Переходит к следующей итерации — continue;
1577     Объявляет — const FLaneConnectionSlot& DestSlot = DestSlots[DestSlotIdx];
1579     Объявляет — const bool bMergeLanesToOneDestinationLane = EnumHasAnyFlags(DestSlot.Restrictions, EZoneShapeLaneConnectionRestrictions::MergeLanesToOneDestinationLane);
1580     Объявляет — const bool bOneLanePerEntry = EnumHasAnyFlags(DestSlot.Restrictions, EZoneShapeLaneConnectionRestrictions::OneLanePerDestination);
1581     Если (bMergeLanesToOneDestinationLane || bOneLanePerEntry)
1583       Переходит к следующей итерации — continue;
1587     Объявляет — const int32 DestPointIndex = DestSlot.PointIndex;
1588     Объявляет — const FZoneGraphTagMask DestTags = DestSlot.LaneDesc.Tags;
1589     Объявляет — int32 NearestOffset = MAX_int32;
1590     Объявляет — int32 NearestSourceSlot = INDEX_NONE;
1591     Объявляет — FZoneGraphTagMask NearestSlotTags = FZoneGraphTagMask::None;
1592     Перебор — for (const FLaneConnectionCandidate& Cand : Candidates)
1594       Если (DestSlots[Cand.DestSlot].PointIndex == DestPointIndex)
1596         Объявляет — const FZoneGraphTagMask SourceTags = SourceSlots[Cand.SourceSlot].LaneDesc.Tags;
1597         Если (SourceTags.ContainsAny(DestTags))
1599           Объявляет — const int32 Offset = FMath::Abs(Cand.DestSlot - DestSlotIdx);
1600           Если (Offset < NearestOffset)
1602             Записывает в NearestOffset значение Offset
1603             Записывает в NearestSourceSlot значение Cand.SourceSlot
1604             Записывает в NearestSlotTags значение SourceTags & DestTags
1609     Если (NearestSourceSlot != INDEX_NONE)
1611       Вызывает Candidates.Add(FLaneConnectionCandidate(NearestSourceSlot, DestSlotIdx, NearestSlotTags))
1618 Вызывает Candidates.Sort([](const FLaneConnectionCandidate& A, const FLaneConnectionCandidate& B) { return A.SourceSlot < B.SourceSlot || (A.SourceSlot == B.SourceSlot && A.DestSlot < B.DestSlot); })
1621 Объявляет — const int32 NumLanes = Candidates.Num();
1622 Цикл — for (int32 i = 0; i < NumLanes; i++)
1624   Объявляет — const FLaneConnectionCandidate& Cand = Candidates[i];
1625   Объявляет — const FLaneConnectionSlot& SourceSlot = SourceSlots[Cand.SourceSlot];
1626   Объявляет — const FLaneConnectionSlot& DestSlot = DestSlots[Cand.DestSlot];
1630   Объявляет — FZoneLaneData& Lane = OutZoneStorage.Lanes.AddDefaulted_GetRef();
1633   Записывает в Lane.StartEntryId значение SourceSlot.EntryID
1634   Записывает в Lane.EndEntryId значение DestSlot.EntryID
1637   Записывает в Lane.Width значение SourceSlot.LaneDesc.Width
1640   Объявляет — FZoneGraphTagMask LaneTags = SourceSlot.LaneDesc.Tags & ~BuildSettings.LaneConnectionMask;
1642   Записывает в Lane.Tags значение Cand.TagMask | LaneTags | ZoneTags
1644   Записывает в Lane.PointsBegin значение OutZoneStorage.LanePoints.Num()
1646   Если (RoutingType == EZoneShapePolygonRoutingType::Bezier)
1649     Объявляет — const float TangentLength = FVector::Distance(SourceSlot.Position, DestSlot.Position) / 3.0f;
1650     Объявляет — const FVector SourceControlPoint = SourceSlot.Position + SourceSlot.Forward * TangentLength;
1651     Объявляет — const FVector DestControlPoint = DestSlot.Position + DestSlot.Forward * TangentLength;
1653     Вызывает OutZoneStorage.LanePoints.Add(SourceSlot.Position)
1654     Объявляет — const float TessTolerance = BuildSettings.GetLaneTessellationTolerance(Lane.Tags);
1655     Вызывает UE::CubicBezier::Tessellate(OutZoneStorage.LanePoints, SourceSlot.Position, SourceControlPoint, DestControlPoint, DestSlot.Position, TessTolerance)
1657   Иначе
1660     Объявляет — const float SourceRadiusCCW = SourceSlot.InnerTurningRadius + SourceSlot.DistanceFromProfileEdge;
1661     Объявляет — const float SourceRadiusCW = SourceSlot.InnerTurningRadius + SourceSlot.DistanceFromFarProfileEdge;
1662     Объявляет — const float DestRadiusCCW = DestSlot.InnerTurningRadius + DestSlot.DistanceFromFarProfileEdge;
1663     Объявляет — const float DestRadiusCW = DestSlot.InnerTurningRadius + DestSlot.DistanceFromProfileEdge;
1664     Объявляет — const float MinTurnRadius = FMath::Min(SourceSlot.InnerTurningRadius, DestSlot.InnerTurningRadius);
1667     Объявляет — FDubinsPath Path;
1668     Вызывает CalculateIntersectingOrDubinsPath(FVector2D(SourceSlot.Position), FVector2D(SourceSlot.Forward), SourceRadiusCCW, SourceRadiusCW, FVector2D(DestSlot.Position), -FVector2D(DestSlot.Forward), DestRadiusCCW, DestRadiusCW, MinTurnRadius, Path)
1672     Объявляет — const float TessTolerance = BuildSettings.GetLaneTessellationTolerance(Lane.Tags);
1673     Вызывает TessellateDubinsPath(Path, OutZoneStorage.LanePoints, TessTolerance)
1677     Объявляет — const int32 NumPoints = OutZoneStorage.LanePoints.Num() - Lane.PointsBegin;
1678     Вызывает ensureMsgf(NumPoints > 1, TEXT("Arc lanes must have more than one point for height reconstruction."))
1679     Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
1681       Объявляет — const float Alpha = (float)PointIndex / (float)(NumPoints - 1);
1682       Записывает в OutZoneStorage.LanePoints[Lane.PointsBegin + PointIndex].Z значение FMath::Lerp(SourceSlot.Position.Z, DestSlot.Position.Z, Alpha)
1686   Записывает в Lane.PointsEnd значение OutZoneStorage.LanePoints.Num()
1690   Объявляет — const int32 NumNewPoints = Lane.PointsEnd - Lane.PointsBegin;
1691   Объявляет — TArrayView<FVector> NewPoints(&OutZoneStorage.LanePoints[Lane.PointsBegin], NumNewPoints);
1692   Объявляет — TArray<float> TempProgression;
1693   Вызывает TempProgression.SetNum(NumNewPoints)
1696   Объявляет — float TotalDist = 0;
1697   Цикл — for (int32 PointIndex = 0; PointIndex < NumNewPoints - 1; PointIndex++)
1699     Записывает в TempProgression[PointIndex] значение TotalDist
1700     Обновляет TotalDist операцией += с FVector::Dist(NewPoints[PointIndex], NewPoints[PointIndex + 1])
1702   Записывает в TempProgression[TempProgression.Num() - 1] значение TotalDist
1705   Цикл — for (int32 PointIndex = 0; PointIndex < NumNewPoints; PointIndex++)
1707     Объявляет — const float Alpha = TempProgression[PointIndex] / TotalDist;
1708     Объявляет — const FVector WorldUp = FMath::Lerp(SourceSlot.Up, DestSlot.Up, Alpha).GetSafeNormal();
1709     Вызывает OutZoneStorage.LaneUpVectors.Add(WorldUp)
1713   Вызывает OutZoneStorage.LaneTangentVectors.Add(SourceSlot.Forward)
1714   Цикл — for (int32 PointIndex = 1; PointIndex < NumNewPoints - 1; PointIndex++)
1716     Объявляет — const FVector WorldTangent = (NewPoints[PointIndex + 1] - NewPoints[PointIndex - 1]).GetSafeNormal();
1717     Вызывает OutZoneStorage.LaneTangentVectors.Add(WorldTangent)
1719   Вызывает OutZoneStorage.LaneTangentVectors.Add(-DestSlot.Forward)
```

<a id="sym-796683"></a>

## UE::ZoneShape::Utilities::BuildLanesBetweenPoints::__anonf63259c70202

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1618 · function

```
UE::ZoneShape::Utilities::BuildLanesBetweenPoints::__anonf63259c70202(const FLaneConnectionCandidate& A, const FLaneConnectionCandidate& B)
```

Лямбда AST · строки 1618–1618

```
1618 Захват лямбды — []
1618 Возвращает A.SourceSlot < B.SourceSlot || (A.SourceSlot == B.SourceSlot && A.DestSlot < B.DestSlot)
```

<a id="sym-796684"></a>

## UE::ZoneShape::Utilities::GetPolygonBoundaryTessellationTolerance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1723 · function

```
float UE::ZoneShape::Utilities::GetPolygonBoundaryTessellationTolerance(TConstArrayView<FZoneLaneProfile> LaneProfiles,const FZoneGraphTagMask ZoneTags,const FZoneGraphBuildSettings & BuildSettings)
```

AST · строки 1723–1732

```
1725 Объявляет — float TessTolerance = MAX_flt;
1726 Перебор — for (const FZoneLaneProfile& Profile : LaneProfiles)
1728   Объявляет — const float ProfileTessToleranceAvg = GetMinLaneProfileTessellationTolerance(Profile, ZoneTags, BuildSettings);
1729   Записывает в TessTolerance значение FMath::Min(TessTolerance, ProfileTessToleranceAvg)
1731 Возвращает TessTolerance
```

<a id="sym-796685"></a>

## UE::ZoneShape::Utilities::TessellatePolygonShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Private/ZoneShapeUtilities.cpp, строка 1734 · function

```
void UE::ZoneShape::Utilities::TessellatePolygonShape(TConstArrayView<FZoneShapePoint> Points,const EZoneShapePolygonRoutingType RoutingType,TConstArrayView<FZoneLaneProfile> LaneProfiles,const FZoneGraphTagMask ZoneTags,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

AST · строки 1734–1852

```
1737 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
1738 Вызывает check(ZoneGraphSettings)
1739 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
1741 Объявляет — const int32 ZoneIndex = OutZoneStorage.Zones.Num();
1742 Объявляет — FZoneData& Zone = OutZoneStorage.Zones.AddDefaulted_GetRef();
1743 Записывает в Zone.Tags значение ZoneTags
1745 Объявляет — const float BoundaryTessTolerance = GetPolygonBoundaryTessellationTolerance(LaneProfiles, ZoneTags, BuildSettings);
1747 Объявляет — const bool bClosedShape = true;
1750 Объявляет — TArray<FShapePoint> CurvePoints;
1751 Вызывает FlattenSplineSegments(Points, bClosedShape, LocalToWorld, BoundaryTessTolerance, CurvePoints)
1754 Вызывает RemoveDegenerateSegments(CurvePoints, bClosedShape)
1757 Записывает в Zone.BoundaryPointsBegin значение OutZoneStorage.BoundaryPoints.Num()
1758 Цикл — for (int32 i = 0; i < CurvePoints.Num(); i++)
1760   Вызывает OutZoneStorage.BoundaryPoints.Add(CurvePoints[i].Position)
1762 Записывает в Zone.BoundaryPointsEnd значение OutZoneStorage.BoundaryPoints.Num()
1768 Объявляет — TArray<int32> OutgoingConnections;
1769 Объявляет — TArray<int32> IncomingConnections;
1770 Вызывает OutgoingConnections.Init(0, Points.Num())
1771 Вызывает IncomingConnections.Init(0, Points.Num())
1773 Цикл — for (int32 SourceIdx = 0; SourceIdx < Points.Num(); SourceIdx++)
1775   Объявляет — const FZoneShapePoint& SourcePoint = Points[SourceIdx];
1776   Объявляет — const FZoneLaneProfile& SourceLaneProfile = LaneProfiles[SourceIdx];
1777   Если (SourcePoint.Type != FZoneShapePointType::LaneProfile)
1779     Переходит к следующей итерации — continue;
1781   Цикл — for (int32 j = 1; j < Points.Num(); j++)
1783     Объявляет — const int DestIdx = (SourceIdx + j) % Points.Num();
1784     Объявляет — const FZoneShapePoint& DestPoint = Points[DestIdx];
1785     Объявляет — const FZoneLaneProfile& DestLaneProfile = LaneProfiles[DestIdx];
1786     Если (DestPoint.Type != FZoneShapePointType::LaneProfile)
1788       Переходит к следующей итерации — continue;
1791     Если (CanConnectProfiles(SourceLaneProfile, DestLaneProfile))
1793       Операция — OutgoingConnections[SourceIdx]++
1794       Операция — IncomingConnections[DestIdx]++
1799 Записывает в Zone.LanesBegin значение OutZoneStorage.Lanes.Num()
1801 Объявляет — TArray<FConnectionEntry> Destinations;
1802 Вызывает check(Points.Num() <= (int32)MAX_uint16)
1803 Цикл — for (uint16 SourceIdx = 0; SourceIdx < Points.Num(); SourceIdx++)
1805   Объявляет — const FZoneShapePoint& SourcePoint = Points[SourceIdx];
1806   Объявляет — const FZoneLaneProfile& SourceLaneProfile = LaneProfiles[SourceIdx];
1807   Если (SourcePoint.Type != FZoneShapePointType::LaneProfile)
1809     Переходит к следующей итерации — continue;
1812   Вызывает Destinations.Reset()
1813   Цикл — for (uint16 j = 1; j < Points.Num(); j++)
1815     Объявляет — const int DestIdx = (SourceIdx + j) % Points.Num();
1816     Объявляет — const FZoneShapePoint& DestPoint = Points[DestIdx];
1817     Объявляет — const FZoneLaneProfile& DestLaneProfile = LaneProfiles[DestIdx];
1818     Если (DestPoint.Type != FZoneShapePointType::LaneProfile)
1820       Переходит к следующей итерации — continue;
1823     Вызывает Destinations.Emplace(DestPoint, DestLaneProfile, (uint16)DestIdx, OutgoingConnections[DestIdx], IncomingConnections[DestIdx])
1826   Вызывает BuildLanesBetweenPoints(FConnectionEntry(SourcePoint, SourceLaneProfile, SourceIdx, OutgoingConnections[SourceIdx], IncomingConnections[SourceIdx]), Destinations, RoutingType, ZoneTags, BuildSettings, LocalToWorld, OutZoneStorage, OutInternalLinks)
1830 Записывает в Zone.LanesEnd значение OutZoneStorage.Lanes.Num()
1833 Цикл — for (int32 i = Zone.LanesBegin; i < Zone.LanesEnd; i++)
1835   Записывает в OutZoneStorage.Lanes[i].ZoneIndex значение ZoneIndex
1839 Вызывает OutZoneStorage.LanePointProgressions.AddZeroed(OutZoneStorage.LanePoints.Num() - OutZoneStorage.LanePointProgressions.Num())
1840 Цикл — for (int32 i = Zone.LanesBegin; i < Zone.LanesEnd; i++)
1842   Объявляет — const FZoneLaneData& Lane = OutZoneStorage.Lanes[i];
1843   Вызывает CalculateLaneProgression(OutZoneStorage.LanePoints, Lane.PointsBegin, Lane.PointsEnd, OutZoneStorage.LanePointProgressions)
1847 Вызывает Zone.Bounds.Init()
1848 Цикл — for (int32 i = Zone.BoundaryPointsBegin; i < Zone.BoundaryPointsEnd; i++)
1850   Обновляет Zone.Bounds операцией += с OutZoneStorage.BoundaryPoints[i]
```

<a id="sym-796686"></a>

## IZoneGraphModule::Get

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/IZoneGraphModule.h, строка 25 · function

```
IZoneGraphModule & IZoneGraphModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IZoneGraphModule>( "ZoneGraph" )
```

<a id="sym-796687"></a>

## IZoneGraphModule::IsAvailable

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/IZoneGraphModule.h, строка 35 · function

```
bool IZoneGraphModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "ZoneGraph" )
```

<a id="sym-796688"></a>

## FZoneGraphAStarWrapper::FZoneGraphAStarWrapper

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 17 · function

```
FZoneGraphAStarWrapper::FZoneGraphAStarWrapper(const FZoneGraphStorage & InZoneGraph)
```

AST · строки 17–19

```
18 Инициализирует — : ZoneGraph(InZoneGraph)
19 Пустое тело функции.
```

<a id="sym-796689"></a>

## FZoneGraphAStarWrapper::IsValidRef

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 25 · function

```
bool FZoneGraphAStarWrapper::IsValidRef(const FNodeRef NodeRef) const
```

Результат определяет оператор != для левого операнда NodeRef и правого операнда INDEX_NONE.

AST · строки 25–28

```
27 Возвращает NodeRef != INDEX_NONE
```

<a id="sym-796690"></a>

## FZoneGraphAStarWrapper::GetNeighbourCountV2

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 30 · prototype

```
UE_API int32 FZoneGraphAStarWrapper::GetNeighbourCountV2(const FZoneGraphAStarNode & Node) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796436)

<a id="sym-796691"></a>

## FZoneGraphAStarWrapper::GetNeighbour

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 31 · prototype

```
UE_API FNodeRef FZoneGraphAStarWrapper::GetNeighbour(const FZoneGraphAStarNode & Node,const int32 NeighbourIndex) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796437)

<a id="sym-796692"></a>

## FZoneGraphAStarNode::FZoneGraphAStarNode

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 44 · function

```
FZoneGraphAStarNode::FZoneGraphAStarNode(const FNodeRef InNodeRef=INDEX_NONE,const FVector InPosition=FVector (TNumericLimits<FVector::FReal>::Max ()))
```

AST · строки 44–47

```
45 Инициализирует — : Super(InNodeRef) , Position(InPosition)
47 Пустое тело функции.
```

<a id="sym-796693"></a>

## FZoneGraphAStarNode::FZoneGraphAStarNode

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 49 · prototype

```
FZoneGraphAStarNode::FZoneGraphAStarNode(const FZoneGraphAStarNode & Other)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796694"></a>

## FZoneGraphAStarNode::operator =

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 50 · prototype

```
FGraphAStarDefaultNode & FZoneGraphAStarNode::operator =(const FGraphAStarDefaultNode & Other)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-796695"></a>

## FZoneGraphAStarNode::IsStartOrIsEnd

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 52 · function

```
bool FZoneGraphAStarNode::IsStartOrIsEnd() const
```

AST · строки 52–52

```
52 Возвращает Position != FVector(TNumericLimits<FVector::FReal>::Max())
```

<a id="sym-796696"></a>

## FZoneGraphPathFilter::FZoneGraphPathFilter

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 64 · function

```
FZoneGraphPathFilter::FZoneGraphPathFilter(const FZoneGraphStorage & InGraph,const FZoneGraphLaneLocation & InStartLocation,const FZoneGraphLaneLocation & InEndLocation,const FZoneGraphTagFilter InZoneTagFilter=FZoneGraphTagFilter ())
```

AST · строки 64–69

```
65 Инициализирует — : ZoneStorage(InGraph) , ZoneTagFilter(InZoneTagFilter) , StartLocation(InStartLocation) , EndLocation(InEndLocation)
69 Пустое тело функции.
```

<a id="sym-796697"></a>

## FZoneGraphPathFilter::IsStart

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 71 · function

```
bool FZoneGraphPathFilter::IsStart(const FZoneGraphAStarNode & Node) const
```

Результат определяет оператор == для левого операнда Node.NodeRef и правого операнда StartLocation.LaneHandle.Index.

AST · строки 71–71

```
71 Возвращает Node.NodeRef == StartLocation.LaneHandle.Index
```

<a id="sym-796698"></a>

## FZoneGraphPathFilter::IsEnd

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 72 · function

```
bool FZoneGraphPathFilter::IsEnd(const FZoneGraphAStarNode & Node) const
```

Результат определяет оператор == для левого операнда Node.NodeRef и правого операнда EndLocation.LaneHandle.Index.

AST · строки 72–72

```
72 Возвращает Node.NodeRef == EndLocation.LaneHandle.Index
```

<a id="sym-796699"></a>

## FZoneGraphPathFilter::GetHeuristicScale

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 74 · function

```
FVector::FReal FZoneGraphPathFilter::GetHeuristicScale() const
```

AST · строки 74–74

```
74 Возвращает 1.
```

<a id="sym-796700"></a>

## FZoneGraphPathFilter::GetHeuristicCost

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 76 · function

```
FVector::FReal FZoneGraphPathFilter::GetHeuristicCost(const FZoneGraphAStarNode & NeighbourNode,const FZoneGraphAStarNode & EndNode) const
```

AST · строки 76–96

```
78 Объявляет — static const FVector InvalidPosition(TNumericLimits<FVector::FReal>::Max());
81 Если (NeighbourNode.Position == InvalidPosition)
84   Объявляет — const uint32 LaneIndex = NeighbourNode.NodeRef;
85   Объявляет — const FZoneLaneData& LaneData = ZoneStorage.Lanes[LaneIndex];
86   Объявляет — const FVector LaneEndPoint = ZoneStorage.LanePoints[LaneData.PointsEnd - 1];
88   Вызывает ensure(EndNode.Position != InvalidPosition)
89   Возвращает FVector::Distance(LaneEndPoint, EndNode.Position)
91 Иначе
93   Вызывает ensure(NeighbourNode.Position != InvalidPosition && EndNode.Position != InvalidPosition)
94   Возвращает FVector::Distance(NeighbourNode.Position, EndNode.Position)
```

<a id="sym-796701"></a>

## FZoneGraphPathFilter::GetTraversalCost

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 98 · function

```
FVector::FReal FZoneGraphPathFilter::GetTraversalCost(const FZoneGraphAStarNode & CurNode,const FZoneGraphAStarNode & NeighbourNode) const
```

AST · строки 98–168

```
100 Объявляет — const FZoneLaneData& CurLane = ZoneStorage.Lanes[CurNode.NodeRef];
101 Объявляет — const FZoneLaneData& NeighbourLane = ZoneStorage.Lanes[NeighbourNode.NodeRef];
102 Объявляет — const bool bDifferentZones = (CurLane.ZoneIndex != NeighbourLane.ZoneIndex);
104 Если (bDifferentZones)
108   Объявляет — float TravelLength = 0.f;
109   Если (IsStart(CurNode))
111     Объявляет — float CurLaneLength = -1.f;
112     Вызывает UE::ZoneGraph::Query::GetLaneLength(ZoneStorage, StartLocation.LaneHandle.Index, CurLaneLength)
113     Обновляет TravelLength операцией += с (CurLaneLength - StartLocation.DistanceAlongLane)
116   Если (IsEnd(NeighbourNode))
118     Обновляет TravelLength операцией += с EndLocation.DistanceAlongLane
120   Иначе
124     Объявляет — float LaneLength = -1.f;
125     Вызывает UE::ZoneGraph::Query::GetLaneLength(ZoneStorage, NeighbourNode.NodeRef, LaneLength)
126     Обновляет TravelLength операцией += с LaneLength
128   Возвращает TravelLength
130 Иначе
134   Если (IsStart(CurNode))
137     Объявляет — const float SearchDistance = 5.f * CurLane.Width;
138     Объявляет — FZoneGraphLaneLocation LocationOnNeighbourNode;
139     Объявляет — float DistanceSqr = 0.f;
140     Объявляет — FBox Bounds(CurNode.Position, CurNode.Position);
141     Записывает в Bounds значение Bounds.ExpandBy(SearchDistance)
142     Вызывает UE::ZoneGraph::Query::FindNearestLocationOnLane( ZoneStorage, FZoneGraphLaneHandle(NeighbourNode.NodeRef, ZoneStorage.DataHandle), Bounds, LocationOnNeighbourNode, DistanceSqr )
150     Если (IsEnd(NeighbourNode))
152       Возвращает FMath::Abs(EndLocation.DistanceAlongLane - LocationOnNeighbourNode.DistanceAlongLane)
154     Иначе
157       Объявляет — float Length = -1.f;
158       Вызывает UE::ZoneGraph::Query::GetLaneLength(ZoneStorage, NeighbourNode.NodeRef, Length)
159       Возвращает Length - LocationOnNeighbourNode.DistanceAlongLane
162   Иначе
164     Вызывает UE_LOGF(LogAStar, Warning, "Not handled")
165     Возвращает TNumericLimits<FVector::FReal>::Max()
```

<a id="sym-796702"></a>

## FZoneGraphPathFilter::IsTraversalAllowed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 170 · function

```
bool FZoneGraphPathFilter::IsTraversalAllowed(const FNodeRef StartNodeRef,const FNodeRef & Neighbour) const
```

AST · строки 170–174

```
172 Объявляет — const FZoneGraphTagMask& LaneTagMask = ZoneStorage.Lanes[Neighbour].Tags;
173 Возвращает ZoneTagFilter.Pass(LaneTagMask)
```

<a id="sym-796703"></a>

## FZoneGraphPathFilter::WantsPartialSolution

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 176 · function

```
bool FZoneGraphPathFilter::WantsPartialSolution() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-796704"></a>

## FZoneGraphPathFilter::ShouldIncludeStartNodeInPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 177 · function

```
bool FZoneGraphPathFilter::ShouldIncludeStartNodeInPath() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-796705"></a>

## FZoneGraphAStar::FZoneGraphAStar

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphAStar.h, строка 191 · function

```
FZoneGraphAStar::FZoneGraphAStar(const FZoneGraphAStarWrapper & Graph)
```

AST · строки 191–193

```
192 Инициализирует — : Super(Graph)
193 Пустое тело функции.
```

<a id="sym-796706"></a>

## FZoneGraphBVNode::FZoneGraphBVNode

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 16 · prototype

```
FZoneGraphBVNode::FZoneGraphBVNode()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796707"></a>

## FZoneGraphBVNode::FZoneGraphBVNode

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 17 · function

```
FZoneGraphBVNode::FZoneGraphBVNode(const uint16 InMinX,const uint16 InMinY,const uint16 InMinZ,const uint16 InMaxX,const uint16 InMaxY,const uint16 InMaxZ)
```

AST · строки 17–25

```
18 Инициализирует — : MinX(InMinX) , MinY(InMinY) , MinZ(InMinZ) , MaxX(InMaxX) , MaxY(InMaxY) , MaxZ(InMaxZ)
24 Пустое тело функции.
```

<a id="sym-796708"></a>

## FZoneGraphBVNode::DoesOverlap

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 27 · function

```
bool FZoneGraphBVNode::DoesOverlap(const FZoneGraphBVNode & Other) const
```

AST · строки 27–32

```
29 Если (MinX > Other.MaxX || MinY > Other.MaxY || MinZ > Other.MaxZ)
29   Возвращает false
30 Если (MaxX < Other.MinX || MaxY < Other.MinY || MaxZ < Other.MinZ)
30   Возвращает false
31 Возвращает true
```

<a id="sym-796709"></a>

## FZoneGraphBVTree::Build

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 65 · prototype

```
void FZoneGraphBVTree::Build(TStridedView<const FBox> Boxes)
```

[Разбор связанной реализации](symbols-0797.md#sym-796443)

Комментарий исходника

```
Build BV-tree from boxes, the index of the box in the array will be the index of the query result.
```

<a id="sym-796710"></a>

## FZoneGraphBVTree::Query

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 69 · function

```
void FZoneGraphBVTree::Query(const FBox & Bounds,TFunc && Function) const
```

AST · строки 69–88

```
71 Объявляет — const FZoneGraphBVNode QueryBounds = CalcNodeBounds(Bounds);
72 Объявляет — const int32 LimitIndex = Nodes.Num();
73 Объявляет — int32 NodeIndex = 0;
75 Цикл с условием — while (NodeIndex < LimitIndex)
77   Объявляет — const FZoneGraphBVNode& Node = Nodes[NodeIndex];
78   Объявляет — const bool bOverlap = Node.DoesOverlap(QueryBounds);
79   Объявляет — const bool bLeafNode = (Node.Index >= 0);
81   Если (bLeafNode && bOverlap)
83     Вызывает Function(Node)
86   Обновляет NodeIndex операцией += с (bOverlap || bLeafNode) ? 1 : -Node.Index
```

<a id="sym-796711"></a>

## FZoneGraphBVTree::Query

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 91 · prototype

```
void FZoneGraphBVTree::Query(const FBox & Bounds,TArray<int32> & OutItems) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796444)

Комментарий исходника

```
Queries the BV-tree, return index of overlapping items.
```

<a id="sym-796712"></a>

## FZoneGraphBVTree::GetNumNodes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 94 · function

```
int32 FZoneGraphBVTree::GetNumNodes() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Nodes.Num()
```

<a id="sym-796713"></a>

## FZoneGraphBVTree::GetOrigin

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 97 · function

```
const FVector & FZoneGraphBVTree::GetOrigin() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Origin
```

<a id="sym-796714"></a>

## FZoneGraphBVTree::GetQuantizationScale

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 100 · function

```
float FZoneGraphBVTree::GetQuantizationScale() const
```

AST · строки 100–100

```
100 Возвращает QuantizationScale
```

<a id="sym-796715"></a>

## FZoneGraphBVTree::GetNodes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 103 · function

```
TConstArrayView<FZoneGraphBVNode> FZoneGraphBVTree::GetNodes() const
```

AST · строки 103–103

```
103 Возвращает Nodes
```

<a id="sym-796716"></a>

## FZoneGraphBVTree::CalcNodeBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 106 · function

```
FZoneGraphBVNode FZoneGraphBVTree::CalcNodeBounds(const FBox & Box) const
```

AST · строки 106–113

```
108 Объявляет — const FVector QuantizedBoxSize(MaxQuantizedCoord);
109 Объявляет — const FVector LocalMin = ClampVector((Box.Min - Origin) * QuantizationScale, FVector::ZeroVector, QuantizedBoxSize);
110 Объявляет — const FVector LocalMax = ClampVector((Box.Max - Origin) * QuantizationScale, FVector::ZeroVector, QuantizedBoxSize);
111 Возвращает FZoneGraphBVNode(uint16(LocalMin.X), uint16(LocalMin.Y), uint16(LocalMin.Z), uint16(LocalMax.X + 1), uint16(LocalMax.Y + 1), uint16(LocalMax.Z + 1))
```

<a id="sym-796717"></a>

## FZoneGraphBVTree::CalcWorldBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBVTree.h, строка 116 · function

```
FBox FZoneGraphBVTree::CalcWorldBounds(const FZoneGraphBVNode & Node) const
```

AST · строки 116–121

```
118 Объявляет — const float UnquantizedScale = QuantizationScale > KINDA_SMALL_NUMBER ? 1.0f / QuantizationScale : 0.0f;
119 Возвращает FBox(Origin + FVector(Node.MinX * UnquantizedScale, Node.MinY * UnquantizedScale, Node.MinZ* UnquantizedScale), Origin + FVector(Node.MaxX * UnquantizedScale, Node.MaxY * UnquantizedScale, Node.MaxZ* UnquantizedScale))
```

<a id="sym-796718"></a>

## FZoneGraphBuilderRegisteredComponent::FZoneGraphBuilderRegisteredComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 23 · prototype

```
FZoneGraphBuilderRegisteredComponent::FZoneGraphBuilderRegisteredComponent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796719"></a>

## FZoneGraphBuilderRegisteredComponent::FZoneGraphBuilderRegisteredComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 24 · function

```
FZoneGraphBuilderRegisteredComponent::FZoneGraphBuilderRegisteredComponent(UZoneShapeComponent * InComponent)
```

AST · строки 24–24

```
24 Инициализирует — : Component(InComponent)
24 Пустое тело функции.
```

<a id="sym-796720"></a>

## FZoneGraphBuildData::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 54 · function

```
void FZoneGraphBuildData::Reset()
```

Передаёт управление ZoneShapeComponentBuildData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ZoneShapeComponentBuildData.Reset()
```

<a id="sym-796721"></a>

## FZoneGraphBuilder::FZoneGraphBuilder

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 69 · prototype

```
UE_API FZoneGraphBuilder::FZoneGraphBuilder()
```

[Разбор связанной реализации](symbols-0797.md#sym-796447)

<a id="sym-796722"></a>

## FZoneGraphBuilder::~FZoneGraphBuilder

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 70 · prototype

```
UE_API FZoneGraphBuilder::~FZoneGraphBuilder()
```

[Разбор связанной реализации](symbols-0797.md#sym-796448)

<a id="sym-796723"></a>

## FZoneGraphBuilder::RegisterZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 72 · prototype

```
UE_API void FZoneGraphBuilder::RegisterZoneShapeComponent(UZoneShapeComponent & ShapeComp)
```

[Разбор связанной реализации](symbols-0797.md#sym-796451)

<a id="sym-796724"></a>

## FZoneGraphBuilder::UnregisterZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 73 · prototype

```
UE_API void FZoneGraphBuilder::UnregisterZoneShapeComponent(UZoneShapeComponent & ShapeComp)
```

[Разбор связанной реализации](symbols-0797.md#sym-796452)

<a id="sym-796725"></a>

## FZoneGraphBuilder::OnZoneShapeComponentChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 74 · prototype

```
UE_API void FZoneGraphBuilder::OnZoneShapeComponentChanged(UZoneShapeComponent & ShapeComp)
```

[Разбор связанной реализации](symbols-0797.md#sym-796453)

<a id="sym-796726"></a>

## FZoneGraphBuilder::GetRegisteredZoneShapeComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 75 · function

```
const TArray<FZoneGraphBuilderRegisteredComponent> & FZoneGraphBuilder::GetRegisteredZoneShapeComponents() const
```

Границы Ctags · строки 75–75

```
75 Возвращает ShapeComponents
```

<a id="sym-796727"></a>

## FZoneGraphBuilder::NeedsRebuild

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 77 · function

```
bool FZoneGraphBuilder::NeedsRebuild() const
```

AST · строки 77–77

```
77 Возвращает bIsDirty
```

<a id="sym-796728"></a>

## FZoneGraphBuilder::BuildAll

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 83 · prototype

```
UE_API void FZoneGraphBuilder::BuildAll(const TArray<AZoneGraphData * > & AllZoneGraphData,const bool bForceRebuild)
```

[Разбор связанной реализации](symbols-0797.md#sym-796455)

Комментарий исходника

```
Builds zone graph for each zone graph data based on registered shapes.
@param AllZoneGraphData All Zone Graph data to update.
@param bForceRebuild If set will build graph even if it inputs have not changed.
```

<a id="sym-796729"></a>

## FZoneGraphBuilder::FindShapeConnections

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 85 · prototype

```
UE_API void FZoneGraphBuilder::FindShapeConnections(const UZoneShapeComponent & SourceShapeComp,TArray<FZoneShapeConnection> & OutShapeConnections) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796456)

<a id="sym-796730"></a>

## FZoneGraphBuilder::BuildSingleShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 89 · prototype

```
UE_API void FZoneGraphBuilder::BuildSingleShape(const UZoneShapeComponent & ShapeComp,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage)
```

[Разбор связанной реализации](symbols-0797.md#sym-796457)

Комментарий исходника

```
Converts single zone shape into a zone storage, used in UI for editing and rendering.
```

<a id="sym-796731"></a>

## FZoneGraphBuilder::QueryHashGrid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 95 · prototype

```
UE_API void FZoneGraphBuilder::QueryHashGrid(const FBox & Bounds,TArray<FZoneGraphBuilderHashGrid2D::ItemIDType> & OutResults)
```

[Разбор связанной реализации](symbols-0797.md#sym-796463)

Комментарий исходника

```
Returns items that potentially touch the bounds in the HashGrid. Operates on grid level, can have false positives.
@param Bounds - Query bounding box.
@param OutResults - Result of the query, IDs of potentially overlapping items.
```

<a id="sym-796732"></a>

## FZoneGraphBuilder::Build

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 98 · prototype

```
UE_API void FZoneGraphBuilder::Build(AZoneGraphData & ZoneGraphData)
```

[Разбор связанной реализации](symbols-0797.md#sym-796459)

<a id="sym-796733"></a>

## FZoneGraphBuilder::RequestRebuild

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 99 · prototype

```
UE_API void FZoneGraphBuilder::RequestRebuild()
```

[Разбор связанной реализации](symbols-0797.md#sym-796450)

<a id="sym-796734"></a>

## FZoneGraphBuilder::OnLaneProfileChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 100 · prototype

```
UE_API void FZoneGraphBuilder::OnLaneProfileChanged(const FZoneLaneProfileRef & ChangedLaneProfileRef)
```

[Разбор связанной реализации](symbols-0797.md#sym-796449)

<a id="sym-796735"></a>

## FZoneGraphBuilder::CalculateCombinedShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 101 · prototype

```
UE_API uint32 FZoneGraphBuilder::CalculateCombinedShapeHash(const AZoneGraphData & ZoneGraphData) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796454)

<a id="sym-796736"></a>

## FZoneGraphBuilder::AppendShapeToZoneStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 102 · prototype

```
UE_API void FZoneGraphBuilder::AppendShapeToZoneStorage(const UZoneShapeComponent & ShapeComp,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks,FZoneGraphBuildData * InBuildData=nullptr)
```

[Разбор связанной реализации](symbols-0797.md#sym-796458)

<a id="sym-796737"></a>

## FZoneGraphBuilder::ConnectLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphBuilder.h, строка 103 · prototype

```
UE_API void FZoneGraphBuilder::ConnectLanes(TArray<FZoneShapeLaneInternalLink> & InternalLinks,FZoneGraphStorage & OutZoneStorage)
```

[Разбор связанной реализации](symbols-0797.md#sym-796460)

<a id="sym-796738"></a>

## AZoneGraphData::AZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 18 · prototype

```
UE_API AZoneGraphData::AZoneGraphData(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0797.md#sym-796464)

<a id="sym-796739"></a>

## AZoneGraphData::PostActorCreated

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 21 · prototype

```
UE_API void AZoneGraphData::PostActorCreated()
```

[Разбор связанной реализации](symbols-0797.md#sym-796468)

Комментарий исходника

```
~ Begin UObject/AActor Interface
```

<a id="sym-796740"></a>

## AZoneGraphData::PostLoad

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 22 · prototype

```
UE_API void AZoneGraphData::PostLoad()
```

[Разбор связанной реализации](symbols-0797.md#sym-796465)

<a id="sym-796741"></a>

## AZoneGraphData::Destroyed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 23 · prototype

```
UE_API void AZoneGraphData::Destroyed()
```

[Разбор связанной реализации](symbols-0797.md#sym-796466)

<a id="sym-796742"></a>

## AZoneGraphData::EndPlay

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 24 · prototype

```
UE_API void AZoneGraphData::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0797.md#sym-796467)

<a id="sym-796743"></a>

## AZoneGraphData::PreRegisterAllComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 25 · prototype

```
UE_API void AZoneGraphData::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0797.md#sym-796469)

<a id="sym-796744"></a>

## AZoneGraphData::PostUnregisterAllComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 26 · prototype

```
UE_API void AZoneGraphData::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0797.md#sym-796470)

<a id="sym-796745"></a>

## AZoneGraphData::PostEditUndo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 29 · prototype

```
UE_API void AZoneGraphData::PostEditUndo()
```

[Разбор связанной реализации](symbols-0797.md#sym-796471)

<a id="sym-796746"></a>

## AZoneGraphData::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 30 · prototype

```
UE_API void AZoneGraphData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0797.md#sym-796472)

<a id="sym-796747"></a>

## AZoneGraphData::CanChangeIsSpatiallyLoadedFlag

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 31 · function

```
bool AZoneGraphData::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-796748"></a>

## AZoneGraphData::IsDrawingEnabled

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 35 · function

```
bool AZoneGraphData::IsDrawingEnabled() const
```

AST · строки 35–35

```
35 Возвращает bEnableDrawing
```

<a id="sym-796749"></a>

## AZoneGraphData::UpdateDrawing

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 36 · prototype

```
UE_API void AZoneGraphData::UpdateDrawing() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796473)

<a id="sym-796750"></a>

## AZoneGraphData::IsRegistered

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 38 · function

```
bool AZoneGraphData::IsRegistered() const
```

AST · строки 38–38

```
38 Возвращает bRegistered
```

<a id="sym-796751"></a>

## AZoneGraphData::OnRegistered

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 39 · prototype

```
UE_API void AZoneGraphData::OnRegistered(const FZoneGraphDataHandle DataHandle)
```

[Разбор связанной реализации](symbols-0797.md#sym-796477)

<a id="sym-796752"></a>

## AZoneGraphData::OnUnregistered

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 40 · prototype

```
UE_API void AZoneGraphData::OnUnregistered()
```

[Разбор связанной реализации](symbols-0797.md#sym-796478)

<a id="sym-796753"></a>

## AZoneGraphData::GetStorageMutable

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 43 · function

```
FZoneGraphStorage & AZoneGraphData::GetStorageMutable()
```

Границы Ctags · строки 43–43

```
43 Возвращает ZoneStorage
```

<a id="sym-796754"></a>

## AZoneGraphData::GetStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 44 · function

```
const FZoneGraphStorage & AZoneGraphData::GetStorage() const
```

Границы Ctags · строки 44–44

```
44 Возвращает ZoneStorage
```

<a id="sym-796755"></a>

## AZoneGraphData::GetStorageLock

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 45 · function

```
FCriticalSection & AZoneGraphData::GetStorageLock() const
```

Границы Ctags · строки 45–45

```
45 Возвращает ZoneStorageLock
```

<a id="sym-796756"></a>

## AZoneGraphData::GetBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 47 · prototype

```
UE_API FBox AZoneGraphData::GetBounds() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796474)

<a id="sym-796757"></a>

## AZoneGraphData::GetCombinedShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 50 · function

```
uint32 AZoneGraphData::GetCombinedShapeHash() const
```

AST · строки 50–50

```
50 Возвращает CombinedShapeHash
```

<a id="sym-796758"></a>

## AZoneGraphData::SetCombinedShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 53 · function

```
void AZoneGraphData::SetCombinedShapeHash(const uint32 Hash)
```

Выполняет присваивание CombinedShapeHash из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в CombinedShapeHash значение Hash
```

<a id="sym-796759"></a>

## AZoneGraphData::RegisterWithSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 56 · prototype

```
UE_API bool AZoneGraphData::RegisterWithSubsystem()
```

[Разбор связанной реализации](symbols-0797.md#sym-796475)

<a id="sym-796760"></a>

## AZoneGraphData::UnregisterWithSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphData.h, строка 57 · prototype

```
UE_API bool AZoneGraphData::UnregisterWithSubsystem()
```

[Разбор связанной реализации](symbols-0797.md#sym-796476)

<a id="sym-796761"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 16 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnZoneGraphDataBuildDone,const FZoneGraphBuildData &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphDataBuildDone,const FZoneGraphBuildData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-796762"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 20 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE(FOnZoneGraphTagsChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphTagsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796763"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 24 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnZoneGraphLaneProfileChanged,const FZoneLaneProfileRef &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphLaneProfileChanged,const FZoneLaneProfileRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-796764"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 28 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE(FOnZoneGraphBuildSettingsChanged)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphBuildSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796765"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 32 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE(FOnZoneGraphRequestRebuild)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphRequestRebuild). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-796766"></a>

## UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphDelegates.h, строка 36 · prototype

```
UE::ZoneGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnZoneGraphData,const AZoneGraphData *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoneGraphData,const AZoneGraphData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-796767"></a>

## FZoneGraphObjectCRC32::HasMetaDataInChain

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphObjectCRC32.h, строка 22 · function

```
bool FZoneGraphObjectCRC32::HasMetaDataInChain(const FProperty * InProperty,FName Key) const
```

AST · строки 22–39

```
24 Объявляет — bool bHasMetaData = InProperty->HasMetaData(Key);
25 Если (!bHasMetaData)
27   Объявляет — TArray<FProperty*> PropertyChain;
28   Вызывает GetSerializedPropertyChain(PropertyChain)
29   Перебор — for (FProperty* Prop : PropertyChain)
31     Если (Prop->HasMetaData(Key))
33       Записывает в bHasMetaData значение true
34       Выходит из ближайшего цикла или switch — break;
38 Возвращает bHasMetaData
```

<a id="sym-796768"></a>

## FZoneGraphObjectCRC32::ShouldSkipProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphObjectCRC32.h, строка 41 · function

```
bool FZoneGraphObjectCRC32::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 41–46

```
43 Объявляет — static const FName IncludeInHashName(TEXT("IncludeInHash"));
44 Вызывает check(InProperty)
45 Возвращает FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient) || !HasMetaDataInChain(InProperty, IncludeInHashName)
```

<a id="sym-796769"></a>

## UE::ZoneGraph::Query::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 11 · prototype

```
bool UE::ZoneGraph::Query::GetLaneLength(const FZoneGraphStorage & Storage,const uint32 LaneIndex,float & OutLength)
```

[Разбор связанной реализации](symbols-0797.md#sym-796486)

Комментарий исходника

```
Returns the length of a specific lane.
```

<a id="sym-796770"></a>

## UE::ZoneGraph::Query::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 14 · prototype

```
bool UE::ZoneGraph::Query::GetLaneLength(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,float & OutLength)
```

[Разбор связанной реализации](symbols-0797.md#sym-796485)

Комментарий исходника

```
Returns the length of a specific lane.
```

<a id="sym-796771"></a>

## UE::ZoneGraph::Query::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 17 · prototype

```
bool UE::ZoneGraph::Query::GetLaneWidth(const FZoneGraphStorage & Storage,const uint32 LaneIndex,float & OutWidth)
```

[Разбор связанной реализации](symbols-0797.md#sym-796488)

Комментарий исходника

```
Returns the width of a specific lane.
```

<a id="sym-796772"></a>

## UE::ZoneGraph::Query::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 20 · prototype

```
bool UE::ZoneGraph::Query::GetLaneWidth(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,float & OutWidth)
```

[Разбор связанной реализации](symbols-0797.md#sym-796487)

Комментарий исходника

```
Returns the width of a specific lane.
```

<a id="sym-796773"></a>

## UE::ZoneGraph::Query::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 23 · prototype

```
bool UE::ZoneGraph::Query::GetLaneTags(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle & LaneHandle,FZoneGraphTagMask & OutTags)
```

[Разбор связанной реализации](symbols-0797.md#sym-796489)

Комментарий исходника

```
Returns the tags of a specific lane.
```

<a id="sym-796774"></a>

## UE::ZoneGraph::Query::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 26 · prototype

```
bool UE::ZoneGraph::Query::GetLaneTags(const FZoneGraphStorage & Storage,const uint32 LaneIndex,FZoneGraphTagMask & OutTags)
```

[Разбор связанной реализации](symbols-0797.md#sym-796490)

Комментарий исходника

```
Returns the tags of a specific lane.
```

<a id="sym-796775"></a>

## UE::ZoneGraph::Query::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 29 · prototype

```
bool UE::ZoneGraph::Query::GetLinkedLanes(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes)
```

[Разбор связанной реализации](symbols-0797.md#sym-796492)

Комментарий исходника

```
Returns links to connected lanes of a specific lane. Flags are only used for adjacent lanes.
```

<a id="sym-796776"></a>

## UE::ZoneGraph::Query::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 32 · prototype

```
bool UE::ZoneGraph::Query::GetLinkedLanes(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes)
```

[Разбор связанной реализации](symbols-0797.md#sym-796493)

Комментарий исходника

```
Returns links to connected lanes of a specific lane. Flags are only used for adjacent lanes.
```

<a id="sym-796777"></a>

## UE::ZoneGraph::Query::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 35 · prototype

```
bool UE::ZoneGraph::Query::GetFirstLinkedLane(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane)
```

[Разбор связанной реализации](symbols-0797.md#sym-796494)

Комментарий исходника

```
Returns first link matching the connection and flags. Flags are only used for adjacent lanes..
```

<a id="sym-796778"></a>

## UE::ZoneGraph::Query::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 38 · prototype

```
bool UE::ZoneGraph::Query::GetFirstLinkedLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane)
```

[Разбор связанной реализации](symbols-0797.md#sym-796495)

Комментарий исходника

```
Returns first link matching the connection and flags. Flags are only used for adjacent lanes.
```

<a id="sym-796779"></a>

## UE::ZoneGraph::Query::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 41 · prototype

```
bool UE::ZoneGraph::Query::AdvanceLaneLocation(const FZoneGraphStorage & Storage,const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,FZoneGraphLaneLocation & OutLaneLocation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796497)

Комментарий исходника

```
Moves LaneLocation along a lane.
```

<a id="sym-796780"></a>

## UE::ZoneGraph::Query::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 44 · prototype

```
bool UE::ZoneGraph::Query::AdvanceLaneLocation(const FZoneGraphStorage & Storage,const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,TArray<FZoneGraphLaneLocation> & OutLaneLocations)
```

[Разбор связанной реализации](symbols-0797.md#sym-796498)

Комментарий исходника

```
Moves LaneLocation along a lane and provides list of locations containing all segments start location along the way and final interpolated location.
```

<a id="sym-796781"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 47 · prototype

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLane(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Distance,FZoneGraphLaneLocation & OutLaneLocation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796504)

Комментарий исходника

```
Returns location at a distance along a specific lane.
```

<a id="sym-796782"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 50 · prototype

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Distance,FZoneGraphLaneLocation & OutLaneLocation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796503)

Комментарий исходника

```
Returns location at a distance along a specific lane.
```

<a id="sym-796783"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 53 · prototype

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Ratio,FZoneGraphLaneLocation & OutLaneLocation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796502)

Комментарий исходника

```
Returns location at a given lane lenght ratio [0..1] along a specific lane.
```

<a id="sym-796784"></a>

## UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 56 · prototype

```
bool UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Ratio,FZoneGraphLaneLocation & OutLaneLocation)
```

[Разбор связанной реализации](symbols-0797.md#sym-796501)

Комментарий исходника

```
Returns location at a given lane lenght ratio [0..1] along a specific lane.
```

<a id="sym-796785"></a>

## UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 59 · prototype

```
bool UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(const FZoneGraphStorage & Storage,const uint32 LaneIndex,const float Distance,int32 & OutSegmentIndex)
```

[Разбор связанной реализации](symbols-0797.md#sym-796500)

Комментарий исходника

```
Returns segment index at distance along a specific lane.
```

<a id="sym-796786"></a>

## UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 62 · prototype

```
bool UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const float Distance,int32 & OutSegmentIndex)
```

[Разбор связанной реализации](symbols-0797.md#sym-796499)

Комментарий исходника

```
Returns segment index at distance along a specific lane.
```

<a id="sym-796787"></a>

## UE::ZoneGraph::Query::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 65 · prototype

```
bool UE::ZoneGraph::Query::FindNearestLocationOnLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const FBox & Bounds,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

[Разбор связанной реализации](symbols-0797.md#sym-796506)

Комментарий исходника

```
Find nearest location on a specific lane.
```

<a id="sym-796788"></a>

## UE::ZoneGraph::Query::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 68 · prototype

```
bool UE::ZoneGraph::Query::FindNearestLocationOnLane(const FZoneGraphStorage & Storage,const FZoneGraphLaneHandle LaneHandle,const FVector & Center,const float Range,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

[Разбор связанной реализации](symbols-0797.md#sym-796507)

Комментарий исходника

```
Find nearest location on a specific lane.
```

<a id="sym-796789"></a>

## UE::ZoneGraph::Query::FindNearestLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 71 · prototype

```
bool UE::ZoneGraph::Query::FindNearestLane(const FZoneGraphStorage & Storage,const FBox & Bounds,const FZoneGraphTagFilter TagFilter,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr)
```

[Разбор связанной реализации](symbols-0797.md#sym-796508)

Комментарий исходника

```
Finds nearest lane in ZoneGraph Storage.
```

<a id="sym-796790"></a>

## UE::ZoneGraph::Query::FindOverlappingLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 74 · prototype

```
bool UE::ZoneGraph::Query::FindOverlappingLanes(const FZoneGraphStorage & Storage,const FBox & Bounds,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneHandle> & OutLanes)
```

[Разбор связанной реализации](symbols-0797.md#sym-796510)

Комментарий исходника

```
Finds overlapping lanes in ZoneGraph Storage.
```

<a id="sym-796791"></a>

## UE::ZoneGraph::Query::FindLaneOverlaps

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphQuery.h, строка 77 · prototype

```
bool UE::ZoneGraph::Query::FindLaneOverlaps(const FZoneGraphStorage & Storage,const FVector & Center,const float Radius,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneSection> & OutLaneSections)
```

[Разбор связанной реализации](symbols-0797.md#sym-796512)

Комментарий исходника

```
Find sections of lanes fully overlapping (including lane width) in ZoneGraph Storage.
```

<a id="sym-796792"></a>

## FZoneGraphSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 20 · prototype

```
UE_API SIZE_T FZoneGraphSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796514)

<a id="sym-796793"></a>

## FZoneGraphSceneProxy::FZoneGraphSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 22 · prototype

```
UE_API FZoneGraphSceneProxy::FZoneGraphSceneProxy(const UPrimitiveComponent & InComponent,const AZoneGraphData & ZoneGraph)
```

[Разбор связанной реализации](symbols-0797.md#sym-796515)

<a id="sym-796794"></a>

## FZoneGraphSceneProxy::~FZoneGraphSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 23 · prototype

```
UE_API FZoneGraphSceneProxy::~FZoneGraphSceneProxy()
```

[Разбор связанной реализации](symbols-0797.md#sym-796516)

<a id="sym-796795"></a>

## FZoneGraphSceneProxy::GetDynamicMeshElements

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 25 · prototype

```
UE_API void FZoneGraphSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796517)

<a id="sym-796796"></a>

## FZoneGraphSceneProxy::GetDrawDistances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 40 · prototype

```
UE_API FDrawDistances FZoneGraphSceneProxy::GetDrawDistances(const float MinDrawDistance,const float MaxDrawDistance)
```

[Разбор связанной реализации](symbols-0797.md#sym-796519)

<a id="sym-796797"></a>

## FZoneGraphSceneProxy::CalculateZoneVisibility

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 41 · prototype

```
UE_API FZoneVisibility FZoneGraphSceneProxy::CalculateZoneVisibility(const FDrawDistances & Distances,const FVector Origin,const FVector Position)
```

Реализация для этой записи пока не установлена.

<a id="sym-796798"></a>

## FZoneGraphSceneProxy::ShouldRenderZoneGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 42 · prototype

```
UE_API bool FZoneGraphSceneProxy::ShouldRenderZoneGraph(const FSceneView & View)
```

[Разбор связанной реализации](symbols-0797.md#sym-796521)

<a id="sym-796799"></a>

## FZoneGraphSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 46 · prototype

```
UE_API FPrimitiveViewRelevance FZoneGraphSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796518)

<a id="sym-796800"></a>

## FZoneGraphSceneProxy::GetMemoryFootprint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 48 · function

```
uint32 FZoneGraphSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 48–48

```
48 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-796801"></a>

## FZoneGraphSceneProxy::GetAllocatedSize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 50 · function

```
uint32 FZoneGraphSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FDebugRenderSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FDebugRenderSceneProxy::GetAllocatedSize()
```

<a id="sym-796802"></a>

## UZoneGraphRenderingComponent::UZoneGraphRenderingComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 67 · prototype

```
UE_API UZoneGraphRenderingComponent::UZoneGraphRenderingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0797.md#sym-796522)

<a id="sym-796803"></a>

## UZoneGraphRenderingComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 70 · prototype

```
UE_API FPrimitiveSceneProxy * UZoneGraphRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0797.md#sym-796523)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-796804"></a>

## UZoneGraphRenderingComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 71 · prototype

```
UE_API void UZoneGraphRenderingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796524)

<a id="sym-796805"></a>

## UZoneGraphRenderingComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 72 · prototype

```
UE_API void UZoneGraphRenderingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796526)

<a id="sym-796806"></a>

## UZoneGraphRenderingComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 76 · prototype

```
UE_API FBoxSphereBounds UZoneGraphRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796527)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-796807"></a>

## UZoneGraphRenderingComponent::ForceUpdate

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 79 · function

```
void UZoneGraphRenderingComponent::ForceUpdate()
```

Выполняет присваивание bForceUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bForceUpdate значение true
```

<a id="sym-796808"></a>

## UZoneGraphRenderingComponent::IsForcingUpdate

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 80 · function

```
bool UZoneGraphRenderingComponent::IsForcingUpdate() const
```

AST · строки 80–80

```
80 Возвращает bForceUpdate
```

<a id="sym-796809"></a>

## UZoneGraphRenderingComponent::IsNavigationShowFlagSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 82 · prototype

```
UE_API bool UZoneGraphRenderingComponent::IsNavigationShowFlagSet(const UWorld * World)
```

[Разбор связанной реализации](symbols-0797.md#sym-796528)

<a id="sym-796810"></a>

## UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingComponent.h, строка 86 · prototype

```
UE_API void UZoneGraphRenderingComponent::CheckDrawFlagTimerFunction()
```

[Разбор связанной реализации](symbols-0797.md#sym-796529)

<a id="sym-796811"></a>

## UE::ZoneGraph::RenderingUtilities::FLaneHighlight::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 16 · function

```
bool UE::ZoneGraph::RenderingUtilities::FLaneHighlight::IsValid() const
```

Результат определяет оператор > для левого операнда Width и правого операнда 0.0f.

AST · строки 16–16

```
16 Возвращает Width > 0.0f
```

<a id="sym-796812"></a>

## UE::ZoneGraph::RenderingUtilities::GetTagMaskColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 30 · prototype

```
FColor UE::ZoneGraph::RenderingUtilities::GetTagMaskColor(const FZoneGraphTagMask TagMask,TConstArrayView<FZoneGraphTagInfo> TagInfo)
```

[Разбор связанной реализации](symbols-0797.md#sym-796530)

<a id="sym-796813"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 31 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(const FZoneGraphStorage & ZoneStorage,int32 ZoneIndex,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float LineThickness,const float DepthBias,const float Alpha,const FZoneDrawAnnotator & Annotator={ })
```

[Разбор связанной реализации](symbols-0797.md#sym-796531)

<a id="sym-796814"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 32 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLane(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle & LaneHandle,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796532)

<a id="sym-796815"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 33 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLane(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneLocation & InStartLocation,const FZoneGraphLaneLocation & InEndLocation,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796533)

<a id="sym-796816"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 34 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLanes(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const TArray<FZoneGraphLaneHandle> & Lanes,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796534)

<a id="sym-796817"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 35 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle & SourceLaneHandle,const TArray<FZoneGraphLinkedLane> & LinkedLanes,const float LineThickness=5.f)
```

[Разбор связанной реализации](symbols-0797.md#sym-796536)

<a id="sym-796818"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLanePath

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 36 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLanePath(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLanePath & LanePath,const FColor Color,const float LineThickness=5.f)
```

[Разбор связанной реализации](symbols-0797.md#sym-796537)

<a id="sym-796819"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 37 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(const FZoneGraphStorage & ZoneStorage,int32 ZoneIndex,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float LineThickness,const float DepthBias,const float Alpha,const bool bDrawDetails=true,const FLaneHighlight & LaneHighlight=FLaneHighlight (),const FZoneDrawAnnotator & Annotator={ })
```

[Разбор связанной реализации](symbols-0797.md#sym-796538)

<a id="sym-796820"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnector

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 39 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnector(const FZoneShapeConnector & Connector,const FZoneShapeConnection * Connection,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float DepthBias)
```

[Разбор связанной реализации](symbols-0797.md#sym-796540)

<a id="sym-796821"></a>

## UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 40 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnectors(TConstArrayView<FZoneShapeConnector> Connectors,TConstArrayView<FZoneShapeConnection> Connections,FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const float DepthBias)
```

[Разбор связанной реализации](symbols-0797.md#sym-796539)

<a id="sym-796822"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLaneDirections

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 42 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLaneDirections(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle LaneHandle,const FColor Color)
```

[Разбор связанной реализации](symbols-0797.md#sym-796541)

<a id="sym-796823"></a>

## UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 43 · prototype

```
void UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing(const FZoneGraphStorage & ZoneStorage,FPrimitiveDrawInterface * PDI,const FZoneGraphLaneHandle LaneHandle,const FColor Color)
```

[Разбор связанной реализации](symbols-0797.md#sym-796542)

<a id="sym-796824"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 45 · prototype

```
void UE::ZoneGraph::RenderingUtilities::AppendLane(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneHandle & LaneHandle,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796543)

<a id="sym-796825"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 46 · prototype

```
void UE::ZoneGraph::RenderingUtilities::AppendLane(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneLocation & InStartLocation,const FZoneGraphLaneLocation & InEndLocation,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796544)

<a id="sym-796826"></a>

## UE::ZoneGraph::RenderingUtilities::AppendLaneSection

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphRenderingUtilities.h, строка 47 · prototype

```
void UE::ZoneGraph::RenderingUtilities::AppendLaneSection(FDebugRenderSceneProxy * DebugProxy,const FZoneGraphStorage & ZoneStorage,const FZoneGraphLaneSection & Section,const FColor Color,const float LineThickness=5.f,const FVector & Offset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0797.md#sym-796545)

<a id="sym-796827"></a>

## UE::ZoneGraph::Helpers::GetTagName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 11 · prototype

```
FName UE::ZoneGraph::Helpers::GetTagName(const FZoneGraphTag Tag)
```

[Разбор связанной реализации](symbols-0797.md#sym-796547)

<a id="sym-796828"></a>

## UE::ZoneGraph::Helpers::GetTagMaskString

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 12 · prototype

```
FString UE::ZoneGraph::Helpers::GetTagMaskString(const FZoneGraphTagMask TagMask,const TCHAR * Separator)
```

[Разбор связанной реализации](symbols-0797.md#sym-796548)

<a id="sym-796829"></a>

## UZoneGraphSettings::UZoneGraphSettings

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 23 · prototype

```
UE_API UZoneGraphSettings::UZoneGraphSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0797.md#sym-796549)

<a id="sym-796830"></a>

## UZoneGraphSettings::GetLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 25 · function

```
const TArray<FZoneLaneProfile> & UZoneGraphSettings::GetLaneProfiles() const
```

Границы Ctags · строки 25–25

```
25 Возвращает LaneProfiles
```

<a id="sym-796831"></a>

## UZoneGraphSettings::GetLaneProfileByRef

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 27 · prototype

```
UE_API const FZoneLaneProfile * UZoneGraphSettings::GetLaneProfileByRef(const FZoneLaneProfileRef & LaneProfileRef) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796550)

<a id="sym-796832"></a>

## UZoneGraphSettings::GetLaneProfileByID

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 28 · prototype

```
UE_API const FZoneLaneProfile * UZoneGraphSettings::GetLaneProfileByID(const FGuid & ID) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796552)

<a id="sym-796833"></a>

## UZoneGraphSettings::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 31 · prototype

```
UE_API void UZoneGraphSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0797.md#sym-796554)

<a id="sym-796834"></a>

## UZoneGraphSettings::GetDefaultLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 33 · prototype

```
UE_API const FZoneLaneProfile * UZoneGraphSettings::GetDefaultLaneProfile() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796555)

<a id="sym-796835"></a>

## UZoneGraphSettings::GetTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 36 · prototype

```
UE_API TConstArrayView<FZoneGraphTagInfo> UZoneGraphSettings::GetTagInfos() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796556)

<a id="sym-796836"></a>

## UZoneGraphSettings::GetValidTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 37 · prototype

```
UE_API void UZoneGraphSettings::GetValidTagInfos(TArray<FZoneGraphTagInfo> & OutInfos) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796557)

<a id="sym-796837"></a>

## UZoneGraphSettings::GetVisualizedTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 39 · function

```
FZoneGraphTagMask UZoneGraphSettings::GetVisualizedTags() const
```

AST · строки 39–39

```
39 Возвращает VisualizedTags
```

<a id="sym-796838"></a>

## UZoneGraphSettings::GetBuildSettings

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 41 · function

```
const FZoneGraphBuildSettings & UZoneGraphSettings::GetBuildSettings() const
```

Границы Ctags · строки 41–41

```
41 Возвращает BuildSettings
```

<a id="sym-796839"></a>

## UZoneGraphSettings::GetShapeMaxDrawDistance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 43 · function

```
float UZoneGraphSettings::GetShapeMaxDrawDistance() const
```

AST · строки 43–43

```
43 Возвращает ShapeMaxDrawDistance
```

<a id="sym-796840"></a>

## UZoneGraphSettings::ShouldBuildZoneGraphWhileEditing

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 45 · function

```
bool UZoneGraphSettings::ShouldBuildZoneGraphWhileEditing() const
```

AST · строки 45–45

```
45 Возвращает bBuildZoneGraphWhileEditing
```

<a id="sym-796841"></a>

## UZoneGraphSettings::GetBuildHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSettings.h, строка 51 · prototype

```
UE_API uint32 UZoneGraphSettings::GetBuildHash() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796558)

Комментарий исходника

```
Calculates hash values from all build settings Can be used to determine if the settings have changed between builds.
Use property meta tag "ExcludeFromHash" to exclude non build related properties.
@return Hash value of all build related settings.
```

<a id="sym-796842"></a>

## FRegisteredZoneGraphData::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 24 · function

```
void FRegisteredZoneGraphData::Reset(int32 InGeneration=1)
```

AST · строки 24–29

```
26 Записывает в ZoneGraphData значение nullptr
27 Записывает в bInUse значение false
28 Записывает в Generation значение InGeneration
```

<a id="sym-796843"></a>

## UZoneGraphSubsystem::UZoneGraphSubsystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 44 · prototype

```
UZoneGraphSubsystem::UZoneGraphSubsystem()
```

[Разбор связанной реализации](symbols-0797.md#sym-796559)

<a id="sym-796844"></a>

## UZoneGraphSubsystem::RegisterZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 46 · prototype

```
FZoneGraphDataHandle UZoneGraphSubsystem::RegisterZoneGraphData(AZoneGraphData & InZoneGraphData)
```

[Разбор связанной реализации](symbols-0797.md#sym-796565)

<a id="sym-796845"></a>

## UZoneGraphSubsystem::UnregisterZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 47 · prototype

```
void UZoneGraphSubsystem::UnregisterZoneGraphData(AZoneGraphData & InZoneGraphData)
```

[Разбор связанной реализации](symbols-0797.md#sym-796567)

<a id="sym-796846"></a>

## UZoneGraphSubsystem::GetRegisteredZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 48 · function

```
TConstArrayView<FRegisteredZoneGraphData> UZoneGraphSubsystem::GetRegisteredZoneGraphData() const
```

AST · строки 48–48

```
48 Возвращает RegisteredZoneGraphData
```

<a id="sym-796847"></a>

## UZoneGraphSubsystem::GetBuilder

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 51 · function

```
FZoneGraphBuilder & UZoneGraphSubsystem::GetBuilder()
```

Границы Ctags · строки 51–51

```
51 Возвращает Builder
```

<a id="sym-796848"></a>

## UZoneGraphSubsystem::GetZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 57 · prototype

```
const AZoneGraphData * UZoneGraphSubsystem::GetZoneGraphData(const FZoneGraphDataHandle DataHandle) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796576)

Комментарий исходника

```
Returns Zone Graph data associated with specified handle.
```

<a id="sym-796849"></a>

## UZoneGraphSubsystem::GetZoneGraphStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 60 · function

```
const FZoneGraphStorage * UZoneGraphSubsystem::GetZoneGraphStorage(const FZoneGraphDataHandle DataHandle) const
```

AST · строки 60–70

```
62 Если (int32(DataHandle.Index) < RegisteredZoneGraphData.Num() && int32(DataHandle.Generation) == RegisteredZoneGraphData[DataHandle.Index].Generation)
64   Если (const AZoneGraphData* Data = RegisteredZoneGraphData[DataHandle.Index].ZoneGraphData)
66     Возвращает &Data->GetStorage()
69 Возвращает nullptr
```

<a id="sym-796850"></a>

## UZoneGraphSubsystem::FindNearestLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 73 · prototype

```
bool UZoneGraphSubsystem::FindNearestLane(const FBox & QueryBounds,const FZoneGraphTagFilter TagFilter,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796577)

Комментарий исходника

```
Find nearest lane that touches the query bounds. Finds results from all registered ZoneGraph data.
```

<a id="sym-796851"></a>

## UZoneGraphSubsystem::FindOverlappingLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 76 · prototype

```
bool UZoneGraphSubsystem::FindOverlappingLanes(const FBox & QueryBounds,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneHandle> & OutLanes) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796578)

Комментарий исходника

```
Find overlapping lanes that touches the query bounds. Finds results from all registered ZoneGraph data.
```

<a id="sym-796852"></a>

## UZoneGraphSubsystem::FindLaneOverlaps

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 79 · prototype

```
bool UZoneGraphSubsystem::FindLaneOverlaps(const FVector & Center,const float Radius,const FZoneGraphTagFilter TagFilter,TArray<FZoneGraphLaneSection> & OutLaneSections) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796579)

Комментарий исходника

```
Find sections of lanes fully overlapping (including lane width). Finds results from all registered ZoneGraph data.
```

<a id="sym-796853"></a>

## UZoneGraphSubsystem::AdvanceLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 82 · prototype

```
bool UZoneGraphSubsystem::AdvanceLaneLocation(const FZoneGraphLaneLocation & InLaneLocation,const float AdvanceDistance,FZoneGraphLaneLocation & OutLaneLocation) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796580)

Комментарий исходника

```
Moves LaneLocation along a lane.
```

<a id="sym-796854"></a>

## UZoneGraphSubsystem::CalculateLocationAlongLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 85 · prototype

```
bool UZoneGraphSubsystem::CalculateLocationAlongLane(const FZoneGraphLaneHandle LaneHandle,const float Distance,FZoneGraphLaneLocation & OutLaneLocation) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796581)

Комментарий исходника

```
Returns point at a distance along a specific lane.
```

<a id="sym-796855"></a>

## UZoneGraphSubsystem::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 88 · prototype

```
bool UZoneGraphSubsystem::FindNearestLocationOnLane(const FZoneGraphLaneHandle LaneHandle,const FBox & Bounds,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796582)

Комментарий исходника

```
Find nearest location on a specific lane.
```

<a id="sym-796856"></a>

## UZoneGraphSubsystem::FindNearestLocationOnLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 91 · prototype

```
bool UZoneGraphSubsystem::FindNearestLocationOnLane(const FZoneGraphLaneHandle LaneHandle,const FVector & Center,const float Range,FZoneGraphLaneLocation & OutLaneLocation,float & OutDistanceSqr) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796583)

Комментарий исходника

```
Find nearest location on a specific lane.
```

<a id="sym-796857"></a>

## UZoneGraphSubsystem::IsLaneValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 94 · prototype

```
bool UZoneGraphSubsystem::IsLaneValid(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796584)

Комментарий исходника

```
returns true if lane handle is valid.
```

<a id="sym-796858"></a>

## UZoneGraphSubsystem::GetLaneLength

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 97 · prototype

```
bool UZoneGraphSubsystem::GetLaneLength(const FZoneGraphLaneHandle LaneHandle,float & OutLength) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796585)

Комментарий исходника

```
Returns the length of a specific lane.
```

<a id="sym-796859"></a>

## UZoneGraphSubsystem::GetLaneWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 100 · prototype

```
bool UZoneGraphSubsystem::GetLaneWidth(const FZoneGraphLaneHandle LaneHandle,float & OutWidth) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796586)

Комментарий исходника

```
Returns the width of a specific lane.
```

<a id="sym-796860"></a>

## UZoneGraphSubsystem::GetLaneTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 103 · prototype

```
bool UZoneGraphSubsystem::GetLaneTags(const FZoneGraphLaneHandle LaneHandle,FZoneGraphTagMask & OutTags) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796587)

Комментарий исходника

```
Returns the Tags of a specific lane.
```

<a id="sym-796861"></a>

## UZoneGraphSubsystem::GetLinkedLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 106 · prototype

```
bool UZoneGraphSubsystem::GetLinkedLanes(const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,TArray<FZoneGraphLinkedLane> & OutLinkedLanes) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796588)

Комментарий исходника

```
Returns all links to connected lanes of a specific lane.
```

<a id="sym-796862"></a>

## UZoneGraphSubsystem::GetFirstLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 109 · prototype

```
bool UZoneGraphSubsystem::GetFirstLinkedLane(const FZoneGraphLaneHandle LaneHandle,const EZoneLaneLinkType Types,const EZoneLaneLinkFlags IncludeFlags,const EZoneLaneLinkFlags ExcludeFlags,FZoneGraphLinkedLane & OutLinkedLane) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796589)

Комментарий исходника

```
Returns handle to first linked lane matching the connection type and flags.
```

<a id="sym-796863"></a>

## UZoneGraphSubsystem::GetCombinedBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 112 · prototype

```
FBox UZoneGraphSubsystem::GetCombinedBounds() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796591)

Комментарий исходника

```
Returns bounds of all ZoneGraph data.
```

<a id="sym-796864"></a>

## UZoneGraphSubsystem::GetTagByName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 117 · prototype

```
FZoneGraphTag UZoneGraphSubsystem::GetTagByName(FName TagName) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796590)

Комментарий исходника

```
Returns tag based on name.
```

<a id="sym-796865"></a>

## UZoneGraphSubsystem::GetTagName

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 120 · prototype

```
FName UZoneGraphSubsystem::GetTagName(FZoneGraphTag Tag) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796592)

Комментарий исходника

```
Returns the name of a specific tag.
```

<a id="sym-796866"></a>

## UZoneGraphSubsystem::GetTagInfo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 123 · prototype

```
const FZoneGraphTagInfo * UZoneGraphSubsystem::GetTagInfo(FZoneGraphTag Tag) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796593)

Комментарий исходника

```
Returns info about a specific tag.
```

<a id="sym-796867"></a>

## UZoneGraphSubsystem::GetTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 126 · prototype

```
TConstArrayView<FZoneGraphTagInfo> UZoneGraphSubsystem::GetTagInfos() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796594)

Комментарий исходника

```
Returns all tag infos
```

<a id="sym-796868"></a>

## UZoneGraphSubsystem::IsTickableInEditor

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 129 · function

```
bool UZoneGraphSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-796869"></a>

## UZoneGraphSubsystem::Initialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 133 · prototype

```
void UZoneGraphSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0797.md#sym-796560)

<a id="sym-796870"></a>

## UZoneGraphSubsystem::PostInitialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 134 · prototype

```
void UZoneGraphSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0797.md#sym-796561)

<a id="sym-796871"></a>

## UZoneGraphSubsystem::Deinitialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 135 · prototype

```
void UZoneGraphSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0797.md#sym-796562)

<a id="sym-796872"></a>

## UZoneGraphSubsystem::Tick

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 136 · prototype

```
void UZoneGraphSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0797.md#sym-796563)

<a id="sym-796873"></a>

## UZoneGraphSubsystem::GetStatId

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 137 · prototype

```
TStatId UZoneGraphSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796564)

<a id="sym-796874"></a>

## UZoneGraphSubsystem::RemoveRegisteredDataItem

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 139 · prototype

```
void UZoneGraphSubsystem::RemoveRegisteredDataItem(const int32 Index)
```

[Разбор связанной реализации](symbols-0797.md#sym-796569)

<a id="sym-796875"></a>

## UZoneGraphSubsystem::UnregisterStaleZoneGraphDataInstances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 140 · prototype

```
void UZoneGraphSubsystem::UnregisterStaleZoneGraphDataInstances()
```

[Разбор связанной реализации](symbols-0797.md#sym-796570)

<a id="sym-796876"></a>

## UZoneGraphSubsystem::RegisterZoneGraphDataInstances

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 141 · prototype

```
void UZoneGraphSubsystem::RegisterZoneGraphDataInstances()
```

[Разбор связанной реализации](symbols-0797.md#sym-796571)

<a id="sym-796877"></a>

## UZoneGraphSubsystem::OnActorMoved

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 143 · prototype

```
void UZoneGraphSubsystem::OnActorMoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0797.md#sym-796572)

<a id="sym-796878"></a>

## UZoneGraphSubsystem::OnRequestRebuild

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 144 · prototype

```
void UZoneGraphSubsystem::OnRequestRebuild()
```

[Разбор связанной реализации](symbols-0797.md#sym-796573)

<a id="sym-796879"></a>

## UZoneGraphSubsystem::SpawnMissingZoneGraphData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 145 · prototype

```
void UZoneGraphSubsystem::SpawnMissingZoneGraphData()
```

[Разбор связанной реализации](symbols-0797.md#sym-796574)

<a id="sym-796880"></a>

## UZoneGraphSubsystem::RebuildGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphSubsystem.h, строка 149 · prototype

```
void UZoneGraphSubsystem::RebuildGraph(const bool bForceRebuild=false)
```

[Разбор связанной реализации](symbols-0797.md#sym-796575)

Комментарий исходника

```
Rebuilds the graph.  
@param bForceRebuild Settings this flag will force rebuild even if the data may be up to date.
```

<a id="sym-796881"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogZoneGraph,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-796882"></a>

## FZoneHandle::FZoneHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 21 · prototype

```
FZoneHandle::FZoneHandle()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796883"></a>

## FZoneHandle::FZoneHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 22 · function

```
FZoneHandle::FZoneHandle(uint32 InIndex)
```

AST · строки 22–22

```
22 Инициализирует — : Index(InIndex)
22 Пустое тело функции.
```

<a id="sym-796884"></a>

## FZoneHandle::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 24 · function

```
bool FZoneHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

AST · строки 24–24

```
24 Возвращает Index != InvalidIndex
```

<a id="sym-796885"></a>

## FZoneHandle::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 26 · function

```
bool FZoneHandle::operator ==(const FZoneHandle & RHS) const
```

Результат определяет оператор == для левого операнда Index и правого операнда RHS.Index.

AST · строки 26–26

```
26 Возвращает Index == RHS.Index
```

<a id="sym-796886"></a>

## FZoneHandle::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 27 · function

```
bool FZoneHandle::operator !=(const FZoneHandle & RHS) const
```

Результат определяет оператор != для левого операнда Index и правого операнда RHS.Index.

AST · строки 27–27

```
27 Возвращает Index != RHS.Index
```

<a id="sym-796887"></a>

## FZoneHandle::GetIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 29 · function

```
uint32 FZoneHandle::GetIndex() const
```

AST · строки 29–29

```
29 Возвращает Index
```

<a id="sym-796888"></a>

## FZoneGraphTag::FZoneGraphTag

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 52 · prototype

```
FZoneGraphTag::FZoneGraphTag()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796889"></a>

## FZoneGraphTag::FZoneGraphTag

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 54 · function

```
FZoneGraphTag::FZoneGraphTag(const uint8 InBit)
```

AST · строки 54–58

```
55 Инициализирует — : Bit(InBit)
57 Вызывает check(InBit <= uint8(EZoneGraphTags::MaxTagIndex))
```

<a id="sym-796890"></a>

## FZoneGraphTag::Set

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 60 · function

```
void FZoneGraphTag::Set(const uint8 InBit)
```

AST · строки 60–64

```
62 Вызывает check(InBit <= uint8(EZoneGraphTags::MaxTagIndex))
63 Записывает в Bit значение InBit
```

<a id="sym-796891"></a>

## FZoneGraphTag::Get

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 66 · function

```
uint8 FZoneGraphTag::Get() const
```

AST · строки 66–69

```
68 Возвращает Bit
```

<a id="sym-796892"></a>

## FZoneGraphTag::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 71 · function

```
void FZoneGraphTag::Reset()
```

Выполняет присваивание Bit из NoneValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в Bit значение NoneValue
```

<a id="sym-796893"></a>

## FZoneGraphTag::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 76 · function

```
bool FZoneGraphTag::IsValid() const
```

Результат определяет оператор != для левого операнда Bit и правого операнда NoneValue.

AST · строки 76–79

```
78 Возвращает Bit != NoneValue
```

<a id="sym-796894"></a>

## FZoneGraphTag::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 81 · function

```
bool FZoneGraphTag::operator ==(const FZoneGraphTag & RHS) const
```

Результат определяет оператор == для левого операнда Bit и правого операнда RHS.Bit.

AST · строки 81–84

```
83 Возвращает Bit == RHS.Bit
```

<a id="sym-796895"></a>

## FZoneGraphTag::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 86 · function

```
bool FZoneGraphTag::operator !=(const FZoneGraphTag & RHS) const
```

Результат определяет оператор != для левого операнда Bit и правого операнда RHS.Bit.

AST · строки 86–89

```
88 Возвращает Bit != RHS.Bit
```

<a id="sym-796896"></a>

## GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 91 · function

```
uint32 GetTypeHash(const FZoneGraphTag & Tag)
```

Возвращает результат Tag.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Tag.Get()
```

<a id="sym-796897"></a>

## FZoneGraphTagMask::FZoneGraphTagMask

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 121 · prototype

```
FZoneGraphTagMask::FZoneGraphTagMask()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796898"></a>

## FZoneGraphTagMask::FZoneGraphTagMask

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 122 · function

```
FZoneGraphTagMask::FZoneGraphTagMask(const FZoneGraphTag InTag)
```

AST · строки 122–122

```
122 Инициализирует — : Mask(InTag.IsValid() ? uint32(1) << InTag.Bit : 0)
122 Пустое тело функции.
```

<a id="sym-796899"></a>

## FZoneGraphTagMask::FZoneGraphTagMask

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 123 · function

```
FZoneGraphTagMask::FZoneGraphTagMask(uint32 InMask)
```

AST · строки 123–123

```
123 Инициализирует — : Mask(InMask)
123 Пустое тело функции.
```

<a id="sym-796900"></a>

## FZoneGraphTagMask::Add

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 125 · function

```
void FZoneGraphTagMask::Add(const FZoneGraphTagMask InTags)
```

AST · строки 125–128

```
127 Обновляет Mask операцией |= с InTags.Mask
```

<a id="sym-796901"></a>

## FZoneGraphTagMask::Add

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 130 · function

```
void FZoneGraphTagMask::Add(const FZoneGraphTag InTag)
```

AST · строки 130–136

```
132 Если (InTag.IsValid())
134   Обновляет Mask операцией |= с (uint32(1) << InTag.Bit)
```

<a id="sym-796902"></a>

## FZoneGraphTagMask::Remove

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 138 · function

```
void FZoneGraphTagMask::Remove(const FZoneGraphTagMask InTags)
```

AST · строки 138–141

```
140 Обновляет Mask операцией &= с ~InTags.Mask
```

<a id="sym-796903"></a>

## FZoneGraphTagMask::Remove

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 143 · function

```
void FZoneGraphTagMask::Remove(const FZoneGraphTag InTag)
```

AST · строки 143–149

```
145 Если (InTag.IsValid())
147   Обновляет Mask операцией &= с ~(uint32(1) << InTag.Bit)
```

<a id="sym-796904"></a>

## FZoneGraphTagMask::ContainsAny

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 151 · function

```
bool FZoneGraphTagMask::ContainsAny(const FZoneGraphTagMask InTags) const
```

AST · строки 151–154

```
153 Возвращает (Mask & InTags.Mask) != 0
```

<a id="sym-796905"></a>

## FZoneGraphTagMask::ContainsAll

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 156 · function

```
bool FZoneGraphTagMask::ContainsAll(const FZoneGraphTagMask InTags) const
```

AST · строки 156–159

```
158 Возвращает (Mask & InTags.Mask) == InTags.Mask
```

<a id="sym-796906"></a>

## FZoneGraphTagMask::Contains

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 161 · function

```
bool FZoneGraphTagMask::Contains(const FZoneGraphTag InTag) const
```

AST · строки 161–164

```
163 Возвращает InTag.IsValid() && (Mask & (uint32(1) << InTag.Bit)) != 0
```

<a id="sym-796907"></a>

## FZoneGraphTagMask::CompareMasks

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 166 · function

```
bool FZoneGraphTagMask::CompareMasks(const FZoneGraphTagMask InTags,const EZoneLaneTagMaskComparison Operand) const
```

AST · строки 166–180

```
168 Выбор ветви — switch(Operand)
170   Ветка EZoneLaneTagMaskComparison::All
171     Возвращает ContainsAll(InTags)
172   Ветка EZoneLaneTagMaskComparison::Any
173     Возвращает ContainsAny(InTags)
174   Ветка EZoneLaneTagMaskComparison::Not
175     Возвращает !ContainsAny(InTags)
176   Ветка default
177     Вызывает ensureMsgf(false, TEXT("Unhandled operand %s."), *UEnum::GetValueAsString(Operand))
179 Возвращает false
```

<a id="sym-796908"></a>

## FZoneGraphTagMask::GetValue

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 182 · function

```
uint32 FZoneGraphTagMask::GetValue() const
```

AST · строки 182–182

```
182 Возвращает Mask
```

<a id="sym-796909"></a>

## FZoneGraphTagMask::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 184 · function

```
bool FZoneGraphTagMask::operator ==(const FZoneGraphTagMask & RHS) const
```

Результат определяет оператор == для левого операнда Mask и правого операнда RHS.Mask.

AST · строки 184–184

```
184 Возвращает Mask == RHS.Mask
```

<a id="sym-796910"></a>

## FZoneGraphTagMask::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 185 · function

```
bool FZoneGraphTagMask::operator !=(const FZoneGraphTagMask & RHS) const
```

Результат определяет оператор != для левого операнда Mask и правого операнда RHS.Mask.

AST · строки 185–185

```
185 Возвращает Mask != RHS.Mask
```

<a id="sym-796911"></a>

## GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 187 · function

```
uint32 GetTypeHash(const FZoneGraphTagMask & ZoneGraphTagMask)
```

Возвращает результат ZoneGraphTagMask.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает ZoneGraphTagMask.GetValue()
```

<a id="sym-796912"></a>

## operator &

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 192 · function

```
FZoneGraphTagMask operator &(const FZoneGraphTagMask & LHS,const FZoneGraphTagMask & RHS)
```

Возвращает результат FZoneGraphTagMask с аргументами LHS.Mask & RHS.Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает FZoneGraphTagMask(LHS.Mask & RHS.Mask)
```

<a id="sym-796913"></a>

## operator |

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 193 · function

```
FZoneGraphTagMask operator |(const FZoneGraphTagMask & LHS,const FZoneGraphTagMask & RHS)
```

Возвращает результат FZoneGraphTagMask с аргументами LHS.Mask | RHS.Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает FZoneGraphTagMask(LHS.Mask | RHS.Mask)
```

<a id="sym-796914"></a>

## operator ~

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 194 · function

```
FZoneGraphTagMask operator ~(const FZoneGraphTagMask & InMask)
```

Возвращает результат FZoneGraphTagMask с аргументами ~InMask.Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает FZoneGraphTagMask(~InMask.Mask)
```

<a id="sym-796915"></a>

## FZoneGraphTagFilter::Pass

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 210 · function

```
bool FZoneGraphTagFilter::Pass(const FZoneGraphTagMask Tags) const
```

AST · строки 210–215

```
212 Возвращает (AnyTags == FZoneGraphTagMask::None || Tags.ContainsAny(AnyTags)) && (AllTags == FZoneGraphTagMask::None || Tags.ContainsAll(AllTags)) && (NotTags == FZoneGraphTagMask::None || !Tags.ContainsAny(NotTags))
```

<a id="sym-796916"></a>

## FZoneGraphTagFilter::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 217 · function

```
bool FZoneGraphTagFilter::operator ==(const FZoneGraphTagFilter & RHS) const
```

AST · строки 217–217

```
217 Возвращает AnyTags == RHS.AnyTags && AllTags == RHS.AllTags && NotTags == RHS.NotTags
```

<a id="sym-796917"></a>

## FZoneGraphTagFilter::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 218 · function

```
bool FZoneGraphTagFilter::operator !=(const FZoneGraphTagFilter & RHS) const
```

AST · строки 218–218

```
218 Возвращает AnyTags != RHS.AnyTags || AllTags != RHS.AllTags || NotTags != RHS.NotTags
```

<a id="sym-796918"></a>

## FZoneGraphTagInfo::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 235 · function

```
bool FZoneGraphTagInfo::IsValid() const
```

AST · строки 235–235

```
235 Возвращает !Name.IsNone()
```

<a id="sym-796919"></a>

## FZoneLaneDesc::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 273 · prototype

```
UE_API bool FZoneLaneDesc::operator ==(const FZoneLaneDesc & Other) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796596)

<a id="sym-796920"></a>

## FZoneLaneProfile::FZoneLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 282 · function

```
FZoneLaneProfile::FZoneLaneProfile()
```

AST · строки 282–285

```
283 Инициализирует — : ID(FGuid::NewGuid())
284 Пустое тело функции.
```

<a id="sym-796921"></a>

## FZoneLaneProfile::GetLanesTotalWidth

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 288 · function

```
float FZoneLaneProfile::GetLanesTotalWidth() const
```

AST · строки 288–296

```
290 Объявляет — float TotalWidth = 0.0f;
291 Перебор — for (const FZoneLaneDesc& Lane : Lanes)
293   Обновляет TotalWidth операцией += с Lane.Width
295 Возвращает TotalWidth
```

<a id="sym-796922"></a>

## FZoneLaneProfile::IsSymmetrical

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 299 · prototype

```
UE_API bool FZoneLaneProfile::IsSymmetrical() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796607)

Комментарий исходника

```
Returns true of the profile is symmetrical.
```

<a id="sym-796923"></a>

## FZoneLaneProfile::ReverseLanes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 302 · prototype

```
UE_API void FZoneLaneProfile::ReverseLanes()
```

[Разбор связанной реализации](symbols-0797.md#sym-796608)

Комментарий исходника

```
Reverses the lane profile. The lanes array will be reversed, as well as the lane directions.
```

<a id="sym-796924"></a>

## FZoneLaneProfileRef::FZoneLaneProfileRef

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 320 · function

```
FZoneLaneProfileRef::FZoneLaneProfileRef()
```

AST · строки 320–322

```
321 Пустое тело функции.
```

<a id="sym-796925"></a>

## FZoneLaneProfileRef::FZoneLaneProfileRef

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 324 · function

```
FZoneLaneProfileRef::FZoneLaneProfileRef(const FZoneLaneProfile & LaneProfile)
```

AST · строки 324–328

```
326 Записывает в Name значение LaneProfile.Name
327 Записывает в ID значение LaneProfile.ID
```

<a id="sym-796926"></a>

## FZoneLaneProfileRef::Equals

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 330 · function

```
bool FZoneLaneProfileRef::Equals(const FZoneLaneProfile & LaneProfile) const
```

Результат определяет оператор == для левого операнда ID и правого операнда LaneProfile.ID.

AST · строки 330–333

```
332 Возвращает ID == LaneProfile.ID
```

<a id="sym-796927"></a>

## FZoneLaneProfileRef::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 335 · function

```
bool FZoneLaneProfileRef::operator ==(const FZoneLaneProfileRef & RHS) const
```

Результат определяет оператор == для левого операнда ID и правого операнда RHS.ID.

AST · строки 335–338

```
337 Возвращает ID == RHS.ID
```

<a id="sym-796928"></a>

## FZoneLaneLinkData::FZoneLaneLinkData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 380 · prototype

```
FZoneLaneLinkData::FZoneLaneLinkData()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796929"></a>

## FZoneLaneLinkData::FZoneLaneLinkData

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 381 · function

```
FZoneLaneLinkData::FZoneLaneLinkData(const int32 InDestLaneIndex,const EZoneLaneLinkType InType,const EZoneLaneLinkFlags InFlags)
```

AST · строки 381–381

```
381 Инициализирует — : DestLaneIndex(InDestLaneIndex), Type(InType), Flags((uint8)InFlags)
381 Пустое тело функции.
```

<a id="sym-796930"></a>

## FZoneLaneLinkData::HasFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 383 · function

```
bool FZoneLaneLinkData::HasFlags(const EZoneLaneLinkFlags InFlags) const
```

AST · строки 383–383

```
383 Возвращает (Flags & (uint8)InFlags) != 0
```

<a id="sym-796931"></a>

## FZoneLaneLinkData::GetFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 384 · function

```
EZoneLaneLinkFlags FZoneLaneLinkData::GetFlags() const
```

AST · строки 384–384

```
384 Возвращает (EZoneLaneLinkFlags)Flags
```

<a id="sym-796932"></a>

## FZoneLaneLinkData::SetFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 385 · function

```
void FZoneLaneLinkData::SetFlags(const EZoneLaneLinkFlags InFlags)
```

AST · строки 385–385

```
385 Записывает в Flags значение (uint8)InFlags
```

<a id="sym-796933"></a>

## FZoneLaneData::GetLinkCount

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 406 · function

```
int32 FZoneLaneData::GetLinkCount() const
```

AST · строки 406–406

```
406 Возвращает LinksEnd - LinksBegin
```

<a id="sym-796934"></a>

## FZoneLaneData::GetNumPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 407 · function

```
int32 FZoneLaneData::GetNumPoints() const
```

AST · строки 407–407

```
407 Возвращает PointsEnd - PointsBegin
```

<a id="sym-796935"></a>

## FZoneLaneData::GetLastPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 408 · function

```
int32 FZoneLaneData::GetLastPoint() const
```

AST · строки 408–408

```
408 Возвращает PointsEnd - 1
```

<a id="sym-796936"></a>

## FZoneData::GetLaneCount

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 452 · function

```
int32 FZoneData::GetLaneCount() const
```

AST · строки 452–452

```
452 Возвращает LanesEnd - LanesBegin
```

<a id="sym-796937"></a>

## FZoneGraphDataHandle::FZoneGraphDataHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 486 · prototype

```
FZoneGraphDataHandle::FZoneGraphDataHandle()
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796938"></a>

## FZoneGraphDataHandle::FZoneGraphDataHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 487 · function

```
FZoneGraphDataHandle::FZoneGraphDataHandle(const uint16 InIndex,const uint16 InGeneration)
```

AST · строки 487–487

```
487 Инициализирует — : Index(InIndex), Generation(InGeneration)
487 Пустое тело функции.
```

<a id="sym-796939"></a>

## FZoneGraphDataHandle::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 495 · function

```
bool FZoneGraphDataHandle::operator ==(const FZoneGraphDataHandle & Other) const
```

AST · строки 495–498

```
497 Возвращает Index == Other.Index && Generation == Other.Generation
```

<a id="sym-796940"></a>

## FZoneGraphDataHandle::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 500 · function

```
bool FZoneGraphDataHandle::operator !=(const FZoneGraphDataHandle & Other) const
```

AST · строки 500–503

```
502 Возвращает !operator==(Other)
```

<a id="sym-796941"></a>

## GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 505 · function

```
uint32 GetTypeHash(const FZoneGraphDataHandle & Handle)
```

AST · строки 505–508

```
507 Возвращает uint32(Handle.Index) | (uint32(Handle.Generation) << 16)
```

<a id="sym-796942"></a>

## FZoneGraphDataHandle::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 510 · function

```
void FZoneGraphDataHandle::Reset()
```

AST · строки 510–514

```
512 Записывает в Index значение 0
513 Записывает в Generation значение InvalidGeneration
```

<a id="sym-796943"></a>

## FZoneGraphDataHandle::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 516 · function

```
bool FZoneGraphDataHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Generation и правого операнда InvalidGeneration.

AST · строки 516–516

```
516 Возвращает Generation != InvalidGeneration
```

<a id="sym-796944"></a>

## FZoneGraphLaneHandle::FZoneGraphLaneHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 524 · prototype

```
FZoneGraphLaneHandle::FZoneGraphLaneHandle()
```

Явное объявление · строки 524–524

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796945"></a>

## FZoneGraphLaneHandle::FZoneGraphLaneHandle

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 525 · function

```
FZoneGraphLaneHandle::FZoneGraphLaneHandle(const int32 InLaneIndex,const FZoneGraphDataHandle InDataHandle)
```

AST · строки 525–525

```
525 Инициализирует — : Index(InLaneIndex), DataHandle(InDataHandle)
525 Пустое тело функции.
```

<a id="sym-796946"></a>

## FZoneGraphLaneHandle::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 533 · function

```
bool FZoneGraphLaneHandle::operator ==(const FZoneGraphLaneHandle & Other) const
```

AST · строки 533–536

```
535 Возвращает Index == Other.Index && DataHandle == Other.DataHandle
```

<a id="sym-796947"></a>

## FZoneGraphLaneHandle::operator !=

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 538 · function

```
bool FZoneGraphLaneHandle::operator !=(const FZoneGraphLaneHandle & Other) const
```

AST · строки 538–541

```
540 Возвращает !operator==(Other)
```

<a id="sym-796948"></a>

## GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 543 · function

```
uint32 GetTypeHash(const FZoneGraphLaneHandle & Handle)
```

AST · строки 543–546

```
545 Возвращает HashCombine(Handle.Index, GetTypeHash(Handle.DataHandle))
```

<a id="sym-796949"></a>

## FZoneGraphLaneHandle::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 548 · function

```
void FZoneGraphLaneHandle::Reset()
```

AST · строки 548–552

```
550 Записывает в Index значение INDEX_NONE
551 Вызывает DataHandle.Reset()
```

<a id="sym-796950"></a>

## FZoneGraphLaneHandle::ToString

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 554 · function

```
FString FZoneGraphLaneHandle::ToString() const
```

AST · строки 554–554

```
554 Возвращает FString::Printf(TEXT("[%d/%d]"), DataHandle.Index, Index)
```

<a id="sym-796951"></a>

## FZoneGraphLaneHandle::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 556 · function

```
bool FZoneGraphLaneHandle::IsValid() const
```

AST · строки 556–556

```
556 Возвращает (Index != INDEX_NONE) && DataHandle.IsValid()
```

<a id="sym-796952"></a>

## FZoneGraphLaneLocation::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 585 · function

```
void FZoneGraphLaneLocation::Reset()
```

AST · строки 585–594

```
587 Записывает в Position значение FVector::ZeroVector
588 Записывает в Direction значение FVector::ForwardVector
589 Записывает в Tangent значение FVector::ForwardVector
590 Записывает в Up значение FVector::UpVector
591 Вызывает LaneHandle.Reset()
592 Записывает в LaneSegment значение 0
593 Записывает в DistanceAlongLane значение 0.0f
```

<a id="sym-796953"></a>

## FZoneGraphLaneLocation::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 596 · function

```
bool FZoneGraphLaneLocation::IsValid() const
```

Возвращает результат LaneHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–596

```
596 Возвращает LaneHandle.IsValid()
```

<a id="sym-796954"></a>

## FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 605 · prototype

```
FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation()
```

Явное объявление · строки 605–605

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796955"></a>

## FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 606 · function

```
FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation(const FZoneGraphLaneLocation & Location)
```

AST · строки 606–606

```
606 Инициализирует — : LaneHandle(Location.LaneHandle), DistanceAlongLane(Location.DistanceAlongLane)
606 Пустое тело функции.
```

<a id="sym-796956"></a>

## FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 607 · function

```
FZoneGraphCompactLaneLocation::FZoneGraphCompactLaneLocation(const FZoneGraphLaneHandle Handle,const float Distance)
```

AST · строки 607–607

```
607 Инициализирует — : LaneHandle(Handle), DistanceAlongLane(Distance)
607 Пустое тело функции.
```

<a id="sym-796957"></a>

## FZoneGraphLaneSection::operator ==

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 622 · function

```
bool FZoneGraphLaneSection::operator ==(const FZoneGraphLaneSection & Other) const
```

AST · строки 622–625

```
624 Возвращает LaneHandle == Other.LaneHandle && StartDistanceAlongLane == Other.StartDistanceAlongLane && EndDistanceAlongLane == Other.EndDistanceAlongLane
```

<a id="sym-796958"></a>

## FZoneGraphLinkedLane::FZoneGraphLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 643 · prototype

```
FZoneGraphLinkedLane::FZoneGraphLinkedLane()
```

Явное объявление · строки 643–643

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-796959"></a>

## FZoneGraphLinkedLane::FZoneGraphLinkedLane

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 644 · function

```
FZoneGraphLinkedLane::FZoneGraphLinkedLane(const FZoneGraphLaneHandle InDestLane,const EZoneLaneLinkType InType,const EZoneLaneLinkFlags InFlags)
```

AST · строки 644–644

```
644 Инициализирует — : DestLane(InDestLane), Type(InType), Flags((uint8)InFlags)
644 Пустое тело функции.
```

<a id="sym-796960"></a>

## FZoneGraphLinkedLane::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 646 · function

```
void FZoneGraphLinkedLane::Reset()
```

AST · строки 646–651

```
648 Вызывает DestLane.Reset()
649 Записывает в Type значение EZoneLaneLinkType::None
650 Записывает в Flags значение 0
```

<a id="sym-796961"></a>

## FZoneGraphLinkedLane::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 653 · function

```
bool FZoneGraphLinkedLane::IsValid() const
```

Возвращает результат DestLane.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает DestLane.IsValid()
```

<a id="sym-796962"></a>

## FZoneGraphLinkedLane::HasFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 655 · function

```
bool FZoneGraphLinkedLane::HasFlags(const EZoneLaneLinkFlags InFlags) const
```

AST · строки 655–655

```
655 Возвращает (Flags & (uint8)InFlags) != 0
```

<a id="sym-796963"></a>

## FZoneGraphLinkedLane::GetFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 656 · function

```
EZoneLaneLinkFlags FZoneGraphLinkedLane::GetFlags() const
```

AST · строки 656–656

```
656 Возвращает (EZoneLaneLinkFlags)Flags
```

<a id="sym-796964"></a>

## FZoneGraphLinkedLane::SetFlags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 657 · function

```
void FZoneGraphLinkedLane::SetFlags(const EZoneLaneLinkFlags InFlags)
```

AST · строки 657–657

```
657 Записывает в Flags значение (uint8)InFlags
```

<a id="sym-796965"></a>

## FZoneGraphLanePath::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 678 · function

```
void FZoneGraphLanePath::Reset(const TArray<FZoneGraphLaneHandle>::SizeType NewSize=0)
```

AST · строки 678–683

```
680 Вызывает StartLaneLocation.Reset()
681 Вызывает EndLaneLocation.Reset()
682 Вызывает Lanes.Reset(NewSize)
```

<a id="sym-796966"></a>

## FZoneGraphLanePath::Add

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 685 · function

```
void FZoneGraphLanePath::Add(const FZoneGraphLaneHandle & LaneHandle)
```

Передаёт управление Lanes.Add с аргументами LaneHandle. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает Lanes.Add(LaneHandle)
```

<a id="sym-796967"></a>

## FZoneGraphStorage::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 696 · prototype

```
UE_API void FZoneGraphStorage::Reset()
```

[Разбор связанной реализации](symbols-0797.md#sym-796606)

<a id="sym-796968"></a>

## FZoneGraphStorage::GetZoneDataFromLaneIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 697 · function

```
const FZoneData & FZoneGraphStorage::GetZoneDataFromLaneIndex(int32 LaneIndex) const
```

Границы Ctags · строки 697–697

```
697 Возвращает Zones[Lanes[LaneIndex].ZoneIndex]
```

<a id="sym-796969"></a>

## FZoneShapePoint::FZoneShapePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 785 · function

```
FZoneShapePoint::FZoneShapePoint()
```

AST · строки 785–785

```
785 Инициализирует — : Type(FZoneShapePointType::Sharp), LaneProfile(InheritLaneProfile)
785 Пустое тело функции.
```

<a id="sym-796970"></a>

## FZoneShapePoint::FZoneShapePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 786 · function

```
FZoneShapePoint::FZoneShapePoint(const FVector & InPosition)
```

AST · строки 786–786

```
786 Инициализирует — : Position(InPosition), Type(FZoneShapePointType::Sharp), LaneProfile(InheritLaneProfile)
786 Пустое тело функции.
```

<a id="sym-796971"></a>

## FZoneShapePoint::GetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 789 · prototype

```
UE_API FVector FZoneShapePoint::GetInControlPoint() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796597)

Комментарий исходника

```
Returns incoming Bezier control point. Adjust rotation.
```

<a id="sym-796972"></a>

## FZoneShapePoint::GetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 792 · prototype

```
UE_API FVector FZoneShapePoint::GetOutControlPoint() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796598)

Комментарий исходника

```
Returns outgoing Bezier control point. Adjust rotation.
```

<a id="sym-796973"></a>

## FZoneShapePoint::SetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 795 · prototype

```
UE_API void FZoneShapePoint::SetInControlPoint(const FVector & InPoint)
```

[Разбор связанной реализации](symbols-0797.md#sym-796599)

Комментарий исходника

```
Sets incoming Bezier control point. Adjust rotation.
```

<a id="sym-796974"></a>

## FZoneShapePoint::SetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 798 · prototype

```
UE_API void FZoneShapePoint::SetOutControlPoint(const FVector & InPoint)
```

[Разбор связанной реализации](symbols-0797.md#sym-796600)

Комментарий исходника

```
Sets outgoing Bezier control point. Adjust rotation.
```

<a id="sym-796975"></a>

## FZoneShapePoint::GetLaneProfileLeft

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 801 · prototype

```
UE_API FVector FZoneShapePoint::GetLaneProfileLeft() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796601)

Комментарий исходника

```
Returns left edge of lane profile control point (similar relation as outgoing control point). Adjust rotation.
```

<a id="sym-796976"></a>

## FZoneShapePoint::GetLaneProfileRight

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 804 · prototype

```
UE_API FVector FZoneShapePoint::GetLaneProfileRight() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796602)

Комментарий исходника

```
Returns right edge of lane profile control point (similar relation as incoming control point). Adjust rotation.
```

<a id="sym-796977"></a>

## FZoneShapePoint::SetLaneProfileLeft

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 807 · prototype

```
UE_API void FZoneShapePoint::SetLaneProfileLeft(const FVector & InPoint)
```

[Разбор связанной реализации](symbols-0797.md#sym-796603)

Комментарий исходника

```
Sets left edge of lane profile control point.
```

<a id="sym-796978"></a>

## FZoneShapePoint::SetLaneProfileRight

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 810 · prototype

```
UE_API void FZoneShapePoint::SetLaneProfileRight(const FVector & InPoint)
```

[Разбор связанной реализации](symbols-0797.md#sym-796604)

Комментарий исходника

```
Returns right edge of lane profile control point. Adjust rotation.
```

<a id="sym-796979"></a>

## FZoneShapePoint::SetRotationFromForwardAndUp

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 813 · prototype

```
UE_API void FZoneShapePoint::SetRotationFromForwardAndUp(const FVector & Forward,const FVector & Up)
```

[Разбор связанной реализации](symbols-0797.md#sym-796605)

Комментарий исходника

```
Sets rotation pitch/yaw to match Forward direction, and then uses Up direction to find roll angle.
```

<a id="sym-796980"></a>

## FZoneShapePoint::SetLaneConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 815 · function

```
void FZoneShapePoint::SetLaneConnectionRestrictions(const EZoneShapeLaneConnectionRestrictions Restrictions)
```

AST · строки 815–815

```
815 Записывает в LaneConnectionRestrictions значение int32(Restrictions)
```

<a id="sym-796981"></a>

## FZoneShapePoint::GetLaneConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 816 · function

```
EZoneShapeLaneConnectionRestrictions FZoneShapePoint::GetLaneConnectionRestrictions() const
```

Возвращает результат EZoneShapeLaneConnectionRestrictions с аргументами LaneConnectionRestrictions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает EZoneShapeLaneConnectionRestrictions(LaneConnectionRestrictions)
```

<a id="sym-796982"></a>

## FZoneGraphBuildSettings::GetLaneTessellationTolerance

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 970 · prototype

```
UE_API float FZoneGraphBuildSettings::GetLaneTessellationTolerance(const FZoneGraphTagMask LaneTags) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796609)

Комментарий исходника

```
@return tessellation tolerance for specific case, or common tolerance if no match.
```

<a id="sym-796983"></a>

## FZoneGraphBuildSettings::GetConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneGraphTypes.h, строка 973 · prototype

```
UE_API EZoneShapeLaneConnectionRestrictions FZoneGraphBuildSettings::GetConnectionRestrictions(const FZoneGraphTagMask ZoneTags,const FZoneLaneProfileRef & SourceLaneProfile,const int32 SourceConnectionCount,const FZoneLaneProfileRef & DestinationLaneProfile,const int32 DestinationConnectionCount) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796610)

Комментарий исходника

```
@return Connection restrictions for specified lane based on PolygonRoutingRules
```

<a id="sym-796984"></a>

## AZoneShape::AZoneShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeActor.h, строка 18 · prototype

```
UE_API AZoneShape::AZoneShape(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0797.md#sym-796612)

<a id="sym-796985"></a>

## AZoneShape::IsEditorOnly

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeActor.h, строка 20 · function

```
bool AZoneShape::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-796986"></a>

## AZoneShape::GetShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeActor.h, строка 22 · function

```
const UZoneShapeComponent * AZoneShape::GetShape() const
```

AST · строки 22–22

```
22 Возвращает ShapeComponent
```

<a id="sym-796987"></a>

## AZoneShape::CanChangeIsSpatiallyLoadedFlag

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeActor.h, строка 25 · function

```
bool AZoneShape::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-796988"></a>

## FZoneShapeCustomVersion::FZoneShapeCustomVersion

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 34 · function

```
FZoneShapeCustomVersion::FZoneShapeCustomVersion()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-796989"></a>

## UZoneShapeComponent::UZoneShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 43 · prototype

```
UE_API UZoneShapeComponent::UZoneShapeComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0797.md#sym-796613)

<a id="sym-796990"></a>

## UZoneShapeComponent::IsEditorOnly

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 45 · function

```
bool UZoneShapeComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-796991"></a>

## UZoneShapeComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 47 · prototype

```
UE_API void UZoneShapeComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796614)

<a id="sym-796992"></a>

## UZoneShapeComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 48 · prototype

```
UE_API void UZoneShapeComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0797.md#sym-796615)

<a id="sym-796993"></a>

## UZoneShapeComponent::Serialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 50 · prototype

```
UE_API void UZoneShapeComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0797.md#sym-796616)

<a id="sym-796994"></a>

## UZoneShapeComponent::PostLoad

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 51 · prototype

```
UE_API void UZoneShapeComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0797.md#sym-796617)

<a id="sym-796995"></a>

## UZoneShapeComponent::DECLARE_EVENT

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 53 · prototype

```
UZoneShapeComponent::DECLARE_EVENT(UZoneShapeComponent,FOnShapeDataChanged)
```

Явное объявление · строки 53–53

```
Объявляет событие. Аргументы объявления — (UZoneShapeComponent,FOnShapeDataChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-796996"></a>

## UZoneShapeComponent::OnShapeDataChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 54 · function

```
FOnShapeDataChanged & UZoneShapeComponent::OnShapeDataChanged()
```

Границы Ctags · строки 54–54

```
54 Возвращает ShapeDataChangedEvent
```

<a id="sym-796997"></a>

## UZoneShapeComponent::PostEditImport

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 56 · prototype

```
UE_API void UZoneShapeComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0797.md#sym-796633)

<a id="sym-796998"></a>

## UZoneShapeComponent::PostEditUndo

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 57 · prototype

```
UE_API void UZoneShapeComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0797.md#sym-796634)

<a id="sym-796999"></a>

## UZoneShapeComponent::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 58 · prototype

```
UE_API void UZoneShapeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0797.md#sym-796635)

<a id="sym-797000"></a>

## UZoneShapeComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 60 · prototype

```
UE_API FBoxSphereBounds UZoneShapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796618)

